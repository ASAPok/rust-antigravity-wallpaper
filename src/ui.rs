use crate::config::{
    cached_wallpaper_path, load_config, log_path, webview_data_dir, work_dir, write_config, Phase,
    Reporter, ScaleMode, UiEvent, WallpaperConfig,
};
use crate::wallpaper::{
    apply_settings, collect_status, generate_preview_fallback, install_ffmpeg_auto,
    install_wallpaper, is_supported_extension, open_in_file_manager, restart_only,
    restore_original, PICKER_EXTENSIONS,
};
use crate::wallpaper_engine;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
#[cfg(target_os = "linux")]
use tao::platform::unix::WindowExtUnix;
use tao::window::{Icon, Theme, WindowBuilder};
use wry::http::{header, Request, Response, StatusCode};
#[cfg(target_os = "linux")]
use wry::WebViewBuilderExtUnix;
use wry::{DragDropEvent, WebContext, WebViewBuilder};

const INDEX_HTML: &str = include_str!("../ui/index.html");
const STYLES_CSS: &str = include_str!("../ui/styles.css");
const APP_JS: &str = include_str!("../ui/app.js");

const MAX_RANGE_CHUNK: u64 = 2 * 1024 * 1024;

#[cfg(target_os = "windows")]
const APP_URL: &str = "http://app.localhost/";
#[cfg(not(target_os = "windows"))]
const APP_URL: &str = "app://localhost/";

#[derive(Debug, Clone)]
enum UserEvent {
    PushToWebView(String),
}

#[derive(Debug, Clone, Serialize)]
struct SelectedMedia {
    path: String,
    name: String,
    ext: String,
    size_bytes: u64,
    media_url: String,
    kind: String,
    is_installed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    source_note: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
enum IpcCommand {
    Init,
    PickFile,
    PickWallpaperEngine,
    PickAsar,
    InstallFfmpeg,
    Install {
        file: Option<String>,
        dim: f64,
        mode: String,
        restart: bool,
    },
    ApplySettings {
        dim: f64,
        mode: String,
        restart: bool,
    },
    RestartAntigravity,
    RestoreOriginal,
    RefreshStatus,
    PreviewFallback {
        file: String,
    },
    OpenWorkDir,
    OpenLogFile,
}

struct MediaRegistry {
    next_id: AtomicU64,
    entries: Mutex<HashMap<String, PathBuf>>,
}

impl MediaRegistry {
    fn new() -> Self {
        Self {
            next_id: AtomicU64::new(1),
            entries: Mutex::new(HashMap::new()),
        }
    }

    fn register(&self, path: PathBuf, is_installed: bool) -> Option<SelectedMedia> {
        let meta = fs::metadata(&path).ok()?;
        if !meta.is_file() {
            return None;
        }
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let mime = content_type_for_path(&path);
        let raw_ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        let ext = match mime {
            "video/mp4" => "mp4".to_string(),
            "video/webm" => "webm".to_string(),
            "image/png" => "png".to_string(),
            "image/jpeg" => "jpg".to_string(),
            "image/webp" => "webp".to_string(),
            "image/bmp" => "bmp".to_string(),
            "image/gif" => "gif".to_string(),
            _ => raw_ext,
        };
        let token = format!("m{id}.{ext}");
        if let Ok(mut map) = self.entries.lock() {
            if map.len() > 32 {
                map.clear();
            }
            map.insert(token.clone(), path.clone());
        }
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string_lossy().into_owned());
        let kind = if mime == "image/gif" {
            "gif"
        } else if mime.starts_with("image/") {
            "image"
        } else {
            "video"
        }
        .to_string();

        Some(SelectedMedia {
            path: path.to_string_lossy().into_owned(),
            name,
            ext,
            size_bytes: meta.len(),
            // Relative path works across http://app.localhost (Windows) and app://localhost (macOS/Linux).
            media_url: format!("/media/{token}"),
            kind,
            is_installed,
            source_note: None,
        })
    }

    fn resolve(&self, token: &str) -> Option<PathBuf> {
        self.entries
            .lock()
            .ok()
            .and_then(|map| map.get(token).cloned())
    }
}

fn push_json(proxy: &EventLoopProxy<UserEvent>, value: serde_json::Value) {
    if let Ok(serialized) = serde_json::to_string(&value) {
        let _ = proxy.send_event(UserEvent::PushToWebView(serialized));
    }
}

fn push_ui_event(proxy: &EventLoopProxy<UserEvent>, event: UiEvent) {
    if let Ok(serialized) = serde_json::to_string(&event) {
        let _ = proxy.send_event(UserEvent::PushToWebView(serialized));
    }
}

fn content_type_for_path(path: &Path) -> &'static str {
    // Cached wallpaper.gif may hold PNG/JPEG/WebP/BMP when a static wallpaper was installed.
    if let Ok(mut f) = File::open(path) {
        let mut head = [0u8; 12];
        if let Ok(n) = f.read(&mut head) {
            if n >= 8 && &head[..8] == b"\x89PNG\r\n\x1a\n" {
                return "image/png";
            }
            if n >= 3 && &head[..3] == b"\xff\xd8\xff" {
                return "image/jpeg";
            }
            if n >= 12 && &head[..4] == b"RIFF" && &head[8..12] == b"WEBP" {
                return "image/webp";
            }
            if n >= 2 && &head[..2] == b"BM" {
                return "image/bmp";
            }
            if n >= 6 && (&head[..6] == b"GIF89a" || &head[..6] == b"GIF87a") {
                return "image/gif";
            }
            if n >= 12 && &head[4..8] == b"ftyp" {
                return "video/mp4";
            }
            if n >= 4 && &head[..4] == b"\x1a\x45\xdf\xa3" {
                return "video/webm";
            }
        }
    }
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .as_deref()
    {
        Some("gif") => "image/gif",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("bmp") => "image/bmp",
        Some("mp4") => "video/mp4",
        Some("webm") => "video/webm",
        Some("mov") => "video/quicktime",
        Some("mkv") => "video/x-matroska",
        Some("avi") => "video/x-msvideo",
        _ => "application/octet-stream",
    }
}

fn parse_byte_range(header_val: &str, total_len: u64) -> Option<(u64, u64)> {
    let spec = header_val.strip_prefix("bytes=")?;
    let first_range = spec.split(',').next()?.trim();
    let (start_str, end_str) = first_range.split_once('-')?;
    if total_len == 0 {
        return None;
    }
    if start_str.is_empty() {
        let suffix: u64 = end_str.parse().ok()?;
        let start = total_len.saturating_sub(suffix);
        return Some((start, total_len - 1));
    }
    let start: u64 = start_str.parse().ok()?;
    if start >= total_len {
        return None;
    }
    let requested_end = if end_str.is_empty() {
        (start + MAX_RANGE_CHUNK - 1).min(total_len - 1)
    } else {
        end_str
            .parse::<u64>()
            .ok()?
            .min(total_len - 1)
            .min(start + MAX_RANGE_CHUNK - 1)
    };
    if requested_end < start {
        return None;
    }
    Some((start, requested_end))
}

fn serve_media_request(
    request: &Request<Vec<u8>>,
    registry: &MediaRegistry,
    token: &str,
) -> Response<Cow<'static, [u8]>> {
    let Some(path) = registry.resolve(token) else {
        return Response::builder()
            .status(StatusCode::NOT_FOUND)
            .header(header::CONTENT_TYPE, "text/plain")
            .body(Cow::Borrowed(b"Media token not found".as_slice()))
            .unwrap();
    };

    let Ok(mut file) = File::open(&path) else {
        return Response::builder()
            .status(StatusCode::NOT_FOUND)
            .header(header::CONTENT_TYPE, "text/plain")
            .body(Cow::Borrowed(b"Unable to open media file".as_slice()))
            .unwrap();
    };

    let Ok(meta) = file.metadata() else {
        return Response::builder()
            .status(StatusCode::INTERNAL_SERVER_ERROR)
            .body(Cow::Borrowed(b"Unable to read metadata".as_slice()))
            .unwrap();
    };

    let total_len = meta.len();
    let mime = content_type_for_path(&path);

    if request.method() == wry::http::Method::HEAD {
        return Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, mime)
            .header(header::ACCEPT_RANGES, "bytes")
            .header(header::CONTENT_LENGTH, total_len.to_string())
            .header(header::CACHE_CONTROL, "no-store")
            .body(Cow::Borrowed(b"".as_slice()))
            .unwrap();
    }

    if let Some(range_header) = request
        .headers()
        .get(header::RANGE)
        .and_then(|v| v.to_str().ok())
    {
        if let Some((start, end)) = parse_byte_range(range_header, total_len) {
            let chunk_len = (end - start + 1) as usize;
            let mut buf = vec![0u8; chunk_len];
            if file.seek(SeekFrom::Start(start)).is_ok() && file.read_exact(&mut buf).is_ok() {
                return Response::builder()
                    .status(StatusCode::PARTIAL_CONTENT)
                    .header(header::CONTENT_TYPE, mime)
                    .header(header::ACCEPT_RANGES, "bytes")
                    .header(
                        header::CONTENT_RANGE,
                        format!("bytes {start}-{end}/{total_len}"),
                    )
                    .header(header::CONTENT_LENGTH, chunk_len.to_string())
                    .header(header::CACHE_CONTROL, "no-store")
                    .body(Cow::Owned(buf))
                    .unwrap();
            }
        }
        return Response::builder()
            .status(StatusCode::RANGE_NOT_SATISFIABLE)
            .header(header::CONTENT_RANGE, format!("bytes */{total_len}"))
            .body(Cow::Borrowed(b"".as_slice()))
            .unwrap();
    }

    let mut data = Vec::with_capacity(total_len.min(32 * 1024 * 1024) as usize);
    if file.read_to_end(&mut data).is_err() {
        return Response::builder()
            .status(StatusCode::INTERNAL_SERVER_ERROR)
            .body(Cow::Borrowed(b"Read error".as_slice()))
            .unwrap();
    }

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_LENGTH, data.len().to_string())
        .header(header::CACHE_CONTROL, "no-store")
        .body(Cow::Owned(data))
        .unwrap()
}

fn serve_app_request(
    request: &Request<Vec<u8>>,
    registry: &MediaRegistry,
) -> Response<Cow<'static, [u8]>> {
    let path = request.uri().path();
    if let Some(token) = path.strip_prefix("/media/") {
        return serve_media_request(request, registry, token);
    }

    match path {
        "" | "/" | "/index.html" => Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
            .body(Cow::Borrowed(INDEX_HTML.as_bytes()))
            .unwrap(),
        "/styles.css" => Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "text/css; charset=utf-8")
            .body(Cow::Borrowed(STYLES_CSS.as_bytes()))
            .unwrap(),
        "/app.js" => Response::builder()
            .status(StatusCode::OK)
            .header(
                header::CONTENT_TYPE,
                "application/javascript; charset=utf-8",
            )
            .body(Cow::Borrowed(APP_JS.as_bytes()))
            .unwrap(),
        _ => Response::builder()
            .status(StatusCode::NOT_FOUND)
            .header(header::CONTENT_TYPE, "text/plain")
            .body(Cow::Borrowed(b"Not found".as_slice()))
            .unwrap(),
    }
}

fn spawn_job<F>(
    busy: Arc<AtomicBool>,
    proxy: EventLoopProxy<UserEvent>,
    registry: Arc<MediaRegistry>,
    job: F,
) where
    F: FnOnce(&Reporter) -> Result<(), String> + Send + 'static,
{
    if busy.swap(true, Ordering::SeqCst) {
        return;
    }

    let listener_proxy = proxy.clone();
    let reporter = Reporter::with_listener(Arc::new(move |ev| push_ui_event(&listener_proxy, ev)));
    reporter.set_busy(true);

    thread::spawn(move || {
        if let Err(err) = job(&reporter) {
            reporter.error(&err);
            reporter.phase(Phase::Error, err);
        }

        let status = collect_status();
        let current_media = status
            .installed_wallpaper_path
            .as_deref()
            .and_then(|p| registry.register(PathBuf::from(p), true));
        reporter.emit_status(status);
        if let Some(media) = current_media {
            push_json(
                &proxy,
                serde_json::json!({
                    "type": "installed_media_updated",
                    "payload": media
                }),
            );
        }
        reporter.set_busy(false);
        busy.store(false, Ordering::SeqCst);
    });
}

fn build_window_icon() -> Option<Icon> {
    let size = 32usize;
    let mut rgba = vec![0u8; size * size * 4];

    let set_px = |buf: &mut [u8], x: usize, y: usize, color: [u8; 4]| {
        if x < size && y < size {
            let idx = (y * size + x) * 4;
            buf[idx..idx + 4].copy_from_slice(&color);
        }
    };

    for y in 0..size {
        for x in 0..size {
            let dx = if x < 6 {
                6 - x
            } else {
                x.saturating_sub(size - 7)
            };
            let dy = if y < 6 {
                6 - y
            } else {
                y.saturating_sub(size - 7)
            };
            let dist_sq = dx * dx + dy * dy;
            if dist_sq <= 36 {
                let border = x == 0 || y == 0 || x == size - 1 || y == size - 1 || dist_sq >= 28;
                let color = if border {
                    [58, 58, 64, 255]
                } else {
                    [22, 22, 24, 255]
                };
                set_px(&mut rgba, x, y, color);
            }
        }
    }

    for y in 7..=20 {
        for x in 7..=21 {
            let on_edge = x == 7 || x == 21 || y == 7 || y == 20 || y == 8;
            if on_edge {
                set_px(&mut rgba, x, y, [91, 156, 246, 255]);
            } else {
                set_px(&mut rgba, x, y, [30, 44, 66, 255]);
            }
        }
    }

    for y in 12..=24 {
        for x in 11..=24 {
            let on_edge = x == 11 || x == 24 || y == 12 || y == 24;
            if on_edge {
                set_px(&mut rgba, x, y, [237, 237, 237, 255]);
            } else {
                set_px(&mut rgba, x, y, [25, 25, 27, 230]);
            }
        }
    }
    for y in 13..24 {
        set_px(&mut rgba, 15, y, [110, 110, 118, 255]);
    }

    Icon::from_rgba(rgba, size as u32, size as u32).ok()
}

fn handle_selected_path(
    path: PathBuf,
    busy: Arc<AtomicBool>,
    proxy: EventLoopProxy<UserEvent>,
    registry: Arc<MediaRegistry>,
) {
    if let Some(we_project) = wallpaper_engine::detect_project(&path) {
        let reg_for_job = Arc::clone(&registry);
        let proxy_for_job = proxy.clone();
        spawn_job(busy, proxy, registry, move |reporter| {
            let outcome = wallpaper_engine::import_project(&we_project, reporter)?;
            if let Some(mut media) = reg_for_job.register(outcome.media_path, false) {
                media.name = outcome.display_name;
                media.source_note = Some(outcome.source_note);
                push_json(
                    &proxy_for_job,
                    serde_json::json!({
                        "type": "file_selected",
                        "payload": media
                    }),
                );
            }
            reporter.phase(Phase::Done, "Wallpaper Engine media ready");
            Ok(())
        });
        return;
    }

    if path.is_file() && is_supported_extension(&path) {
        if let Some(media) = registry.register(path, false) {
            push_json(
                &proxy,
                serde_json::json!({
                    "type": "file_selected",
                    "payload": media
                }),
            );
        }
    } else {
        push_json(
            &proxy,
            serde_json::json!({
                "type": "file_rejected",
                "payload": {
                    "message": "Unsupported input. Drop GIF, MP4, WebM, MKV, MOV, AVI, PNG, JPG, WebP, or a Wallpaper Engine folder."
                }
            }),
        );
    }
}

pub fn run_gui() {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let mut builder = WindowBuilder::new()
        .with_title("Antigravity Wallpaper")
        .with_inner_size(LogicalSize::new(1120.0, 720.0))
        .with_min_inner_size(LogicalSize::new(900.0, 600.0))
        .with_theme(Some(Theme::Dark));

    if let Some(icon) = build_window_icon() {
        builder = builder.with_window_icon(Some(icon));
    }

    let window = builder
        .build(&event_loop)
        .expect("Failed to create application window");

    let _ = fs::create_dir_all(webview_data_dir());
    let mut web_context = WebContext::new(Some(webview_data_dir()));

    let registry = Arc::new(MediaRegistry::new());
    let busy = Arc::new(AtomicBool::new(false));
    let picking = Arc::new(AtomicBool::new(false));

    let proto_registry = Arc::clone(&registry);
    let ipc_proxy = proxy.clone();
    let ipc_registry = Arc::clone(&registry);
    let ipc_busy = Arc::clone(&busy);
    let ipc_picking = Arc::clone(&picking);

    let dnd_proxy = proxy.clone();
    let dnd_registry = Arc::clone(&registry);
    let dnd_busy = Arc::clone(&busy);

    let wv_builder = WebViewBuilder::new_with_web_context(&mut web_context)
        .with_background_color((20, 20, 21, 255))
        .with_custom_protocol("app".into(), move |_webview_id, request| {
            serve_app_request(&request, &proto_registry)
        })
        .with_url(APP_URL)
        .with_drag_drop_handler(move |event| match event {
            DragDropEvent::Enter { .. } => {
                push_json(
                    &dnd_proxy,
                    serde_json::json!({
                        "type": "drag_state",
                        "payload": { "active": true }
                    }),
                );
                true
            }
            DragDropEvent::Leave => {
                push_json(
                    &dnd_proxy,
                    serde_json::json!({
                        "type": "drag_state",
                        "payload": { "active": false }
                    }),
                );
                true
            }
            DragDropEvent::Drop { paths, .. } => {
                push_json(
                    &dnd_proxy,
                    serde_json::json!({
                        "type": "drag_state",
                        "payload": { "active": false }
                    }),
                );
                if let Some(path) = paths.into_iter().next() {
                    handle_selected_path(
                        path,
                        Arc::clone(&dnd_busy),
                        dnd_proxy.clone(),
                        Arc::clone(&dnd_registry),
                    );
                }
                true
            }
            _ => false,
        })
        .with_ipc_handler(move |request| {
            let Ok(cmd) = serde_json::from_str::<IpcCommand>(request.body()) else {
                return;
            };
            match cmd {
                IpcCommand::Init => {
                    let proxy = ipc_proxy.clone();
                    let registry = Arc::clone(&ipc_registry);
                    thread::spawn(move || {
                        let status = collect_status();
                        let current_media = cached_wallpaper_path()
                            .is_file()
                            .then(cached_wallpaper_path)
                            .and_then(|p| registry.register(p, true));
                        push_json(
                            &proxy,
                            serde_json::json!({
                                "type": "init",
                                "payload": {
                                    "status": status,
                                    "current_media": current_media
                                }
                            }),
                        );
                    });
                }
                IpcCommand::RefreshStatus => {
                    let proxy = ipc_proxy.clone();
                    thread::spawn(move || {
                        let status = collect_status();
                        push_ui_event(&proxy, UiEvent::Status(Box::new(status)));
                    });
                }
                IpcCommand::PickFile => {
                    if ipc_picking.swap(true, Ordering::SeqCst) {
                        return;
                    }
                    let proxy = ipc_proxy.clone();
                    let registry = Arc::clone(&ipc_registry);
                    let busy = Arc::clone(&ipc_busy);
                    let picking = Arc::clone(&ipc_picking);
                    thread::spawn(move || {
                        let picked = rfd::FileDialog::new()
                            .set_title("Choose wallpaper media or Wallpaper Engine project.json")
                            .add_filter("Wallpaper media", PICKER_EXTENSIONS)
                            .pick_file();
                        picking.store(false, Ordering::SeqCst);
                        if let Some(path) = picked {
                            handle_selected_path(path, busy, proxy, registry);
                        }
                    });
                }
                IpcCommand::PickWallpaperEngine => {
                    if ipc_picking.swap(true, Ordering::SeqCst) {
                        return;
                    }
                    let proxy = ipc_proxy.clone();
                    let registry = Arc::clone(&ipc_registry);
                    let busy = Arc::clone(&ipc_busy);
                    let picking = Arc::clone(&ipc_picking);
                    thread::spawn(move || {
                        let mut dialog = rfd::FileDialog::new()
                            .set_title("Select Wallpaper Engine workshop folder");
                        if let Some(workshop) = wallpaper_engine::find_workshop_dir() {
                            dialog = dialog.set_directory(workshop);
                        }
                        let picked = dialog.pick_folder();
                        picking.store(false, Ordering::SeqCst);
                        if let Some(path) = picked {
                            handle_selected_path(path, busy, proxy, registry);
                        }
                    });
                }
                IpcCommand::PickAsar => {
                    if ipc_picking.swap(true, Ordering::SeqCst) {
                        return;
                    }
                    let proxy = ipc_proxy.clone();
                    let picking = Arc::clone(&ipc_picking);
                    thread::spawn(move || {
                        let picked = rfd::FileDialog::new()
                            .set_title("Locate Antigravity app.asar")
                            .add_filter("Electron ASAR", &["asar"])
                            .pick_file();
                        picking.store(false, Ordering::SeqCst);
                        if let Some(path) = picked {
                            let mut cfg = load_config();
                            cfg.custom_asar_path = Some(path.to_string_lossy().into_owned());
                            let _ = write_config(&cfg);
                            let status = collect_status();
                            push_ui_event(&proxy, UiEvent::Status(Box::new(status)));
                        }
                    });
                }
                IpcCommand::InstallFfmpeg => {
                    spawn_job(
                        Arc::clone(&ipc_busy),
                        ipc_proxy.clone(),
                        Arc::clone(&ipc_registry),
                        move |reporter| {
                            install_ffmpeg_auto(reporter)?;
                            reporter.phase(Phase::Done, "FFmpeg ready");
                            Ok(())
                        },
                    );
                }
                IpcCommand::Install {
                    file,
                    dim,
                    mode,
                    restart,
                } => {
                    let cfg = WallpaperConfig {
                        dim,
                        mode: ScaleMode::from_str_lossy(&mode),
                        custom_asar_path: None,
                    }
                    .clamped();
                    spawn_job(
                        Arc::clone(&ipc_busy),
                        ipc_proxy.clone(),
                        Arc::clone(&ipc_registry),
                        move |reporter| install_wallpaper(file.as_deref(), &cfg, restart, reporter),
                    );
                }
                IpcCommand::ApplySettings { dim, mode, restart } => {
                    let cfg = WallpaperConfig {
                        dim,
                        mode: ScaleMode::from_str_lossy(&mode),
                        custom_asar_path: None,
                    }
                    .clamped();
                    spawn_job(
                        Arc::clone(&ipc_busy),
                        ipc_proxy.clone(),
                        Arc::clone(&ipc_registry),
                        move |reporter| apply_settings(&cfg, restart, reporter),
                    );
                }
                IpcCommand::RestartAntigravity => {
                    spawn_job(
                        Arc::clone(&ipc_busy),
                        ipc_proxy.clone(),
                        Arc::clone(&ipc_registry),
                        restart_only,
                    );
                }
                IpcCommand::RestoreOriginal => {
                    spawn_job(
                        Arc::clone(&ipc_busy),
                        ipc_proxy.clone(),
                        Arc::clone(&ipc_registry),
                        restore_original,
                    );
                }
                IpcCommand::PreviewFallback { file } => {
                    let proxy = ipc_proxy.clone();
                    let registry = Arc::clone(&ipc_registry);
                    thread::spawn(move || match generate_preview_fallback(Path::new(&file)) {
                        Ok(gif_path) => {
                            if let Some(media) = registry.register(gif_path, false) {
                                push_json(
                                    &proxy,
                                    serde_json::json!({
                                        "type": "preview_fallback_ready",
                                        "payload": { "media_url": media.media_url }
                                    }),
                                );
                            }
                        }
                        Err(err) => {
                            push_json(
                                &proxy,
                                serde_json::json!({
                                    "type": "preview_fallback_error",
                                    "payload": { "message": err }
                                }),
                            );
                        }
                    });
                }
                IpcCommand::OpenWorkDir => {
                    let _ = open_in_file_manager(&work_dir());
                }
                IpcCommand::OpenLogFile => {
                    let path = log_path();
                    if path.is_file() {
                        let _ = open_in_file_manager(&path);
                    } else {
                        let _ = open_in_file_manager(&work_dir());
                    }
                }
            }
        });

    #[cfg(not(target_os = "linux"))]
    let webview = wv_builder
        .build(&window)
        .expect("Failed to initialize WebView");

    #[cfg(target_os = "linux")]
    let webview = {
        let vbox = window.default_vbox().expect("GTK default vbox unavailable");
        wv_builder
            .build_gtk(vbox)
            .expect("Failed to initialize WebKitGTK WebView")
    };

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(UserEvent::PushToWebView(json_payload)) => {
                let script =
                    format!("window.__AGY_RECEIVE__ && window.__AGY_RECEIVE__({json_payload});");
                let _ = webview.evaluate_script(&script);
            }
            _ => {}
        }
    });
}
