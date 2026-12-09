use crate::asar::{
    inspect_asar, list_backups, patch_asar_file, restore_asar_from_backup, select_original_backup,
};
use crate::config::{
    app_exe, asar_path, cached_wallpaper_path, load_config, log_path, platform_name,
    preview_fallback_path, work_dir, write_config, AppStatus, Phase, Reporter, WallpaperConfig,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

pub const MODULE_CJS: &str = include_str!("../assets/antigravity-wallpaper.cjs");
pub const SUPPORTED_EXTENSIONS: &[&str] = &[
    "gif", "mp4", "webm", "mkv", "mov", "avi", "png", "jpg", "jpeg", "webp", "bmp",
];
pub const PICKER_EXTENSIONS: &[&str] = &[
    "gif", "mp4", "webm", "mkv", "mov", "avi", "png", "jpg", "jpeg", "webp", "bmp", "json", "pkg",
];

const FFMPEG_MP4_FILTER: &str = "scale='min(1920,iw)':-2:flags=lanczos";
const FFMPEG_WEBP_FILTER: &str = "fps=20,scale='min(1280,iw)':-2:flags=lanczos";
const FFMPEG_WEBP_COMPACT_FILTER: &str = "fps=15,scale='min(960,iw)':-2:flags=lanczos";
const FFMPEG_GIF_FILTER: &str =
    "fps=15,scale=640:-2:flags=lanczos,split[a][b];[a]palettegen=max_colors=128[p];[b][p]paletteuse";
const FFMPEG_GIF_COMPACT_FILTER: &str =
    "fps=10,scale=480:-2:flags=lanczos,split[a][b];[a]palettegen=max_colors=96[p];[b][p]paletteuse";
const FFMPEG_PREVIEW_FILTER: &str =
    "fps=12,scale=560:-2:flags=lanczos,split[a][b];[a]palettegen=max_colors=96[p];[b][p]paletteuse";
const MAX_ANIMATED_BYTES: u64 = 14 * 1024 * 1024;
const MAX_DIRECT_VIDEO_BYTES: u64 = 64 * 1024 * 1024;

pub fn is_supported_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|ext| {
            let lower = ext.to_ascii_lowercase();
            SUPPORTED_EXTENSIONS.contains(&lower.as_str())
        })
        .unwrap_or(false)
}

pub fn is_gif(data: &[u8]) -> bool {
    data.len() > 6 && (&data[..6] == b"GIF87a" || &data[..6] == b"GIF89a")
}

pub fn is_supported_image(data: &[u8]) -> bool {
    if is_gif(data) {
        return true;
    }
    if data.len() >= 8 && &data[..8] == b"\x89PNG\r\n\x1a\n" {
        return true;
    }
    if data.len() >= 3 && &data[..3] == b"\xff\xd8\xff" {
        return true;
    }
    if data.len() >= 12 && &data[..4] == b"RIFF" && &data[8..12] == b"WEBP" {
        return true;
    }
    if data.len() >= 2 && &data[..2] == b"BM" {
        return true;
    }
    false
}

pub fn is_supported_video(data: &[u8]) -> bool {
    if data.len() >= 12 && &data[4..8] == b"ftyp" {
        return true;
    }
    if data.len() >= 4 && &data[..4] == b"\x1a\x45\xdf\xa3" {
        return true;
    }
    false
}

pub fn is_supported_media(data: &[u8]) -> bool {
    is_supported_image(data) || is_supported_video(data)
}

fn file_has_direct_video_header(path: &Path) -> bool {
    let Ok(mut f) = fs::File::open(path) else {
        return false;
    };
    let mut head = [0u8; 12];
    let Ok(n) = std::io::Read::read(&mut f, &mut head) else {
        return false;
    };
    is_supported_video(&head[..n])
}

pub fn ffmpeg_install_hint() -> &'static str {
    if cfg!(target_os = "windows") {
        "winget install Gyan.FFmpeg"
    } else if cfg!(target_os = "macos") {
        "brew install ffmpeg"
    } else {
        "sudo apt install ffmpeg"
    }
}

fn find_bin_in_path(name: &str) -> Option<PathBuf> {
    let path_env = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_env) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

#[cfg(target_os = "windows")]
fn find_file_recursive(root: &Path, filename: &str, max_depth: usize) -> Option<PathBuf> {
    if max_depth == 0 {
        return None;
    }
    let entries = fs::read_dir(root).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() {
            if path
                .file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.eq_ignore_ascii_case(filename))
                .unwrap_or(false)
            {
                return Some(path);
            }
        } else if path.is_dir() {
            if let Some(found) = find_file_recursive(&path, filename, max_depth - 1) {
                return Some(found);
            }
        }
    }
    None
}

pub fn find_ffmpeg() -> Option<PathBuf> {
    let bin_name = if cfg!(target_os = "windows") {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    };

    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            let beside_exe = parent.join(bin_name);
            if beside_exe.is_file() {
                return Some(beside_exe);
            }
        }
    }

    let managed = work_dir().join("bin").join(bin_name);
    if managed.is_file() {
        return Some(managed);
    }

    #[cfg(target_os = "windows")]
    {
        let local = crate::config::local_app_data();
        let winget_link = local
            .join("Microsoft")
            .join("WinGet")
            .join("Links")
            .join("ffmpeg.exe");
        if winget_link.is_file() {
            return Some(winget_link);
        }
        let winget_pkgs = local.join("Microsoft").join("WinGet").join("Packages");
        if let Ok(entries) = fs::read_dir(&winget_pkgs) {
            for entry in entries.flatten() {
                let p = entry.path();
                let is_ffmpeg_pkg = p
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n.to_ascii_lowercase().contains("ffmpeg"))
                    .unwrap_or(false);
                if is_ffmpeg_pkg && p.is_dir() {
                    if let Some(found) = find_file_recursive(&p, "ffmpeg.exe", 4) {
                        return Some(found);
                    }
                }
            }
        }
        for extra in [
            PathBuf::from(r"C:\ProgramData\chocolatey\bin\ffmpeg.exe"),
            crate::config::home_dir()
                .join("scoop")
                .join("shims")
                .join("ffmpeg.exe"),
        ] {
            if extra.is_file() {
                return Some(extra);
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        for extra in [
            PathBuf::from("/opt/homebrew/bin/ffmpeg"),
            PathBuf::from("/usr/local/bin/ffmpeg"),
            PathBuf::from("/opt/local/bin/ffmpeg"),
        ] {
            if extra.is_file() {
                return Some(extra);
            }
        }
    }

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        for extra in [
            PathBuf::from("/usr/bin/ffmpeg"),
            PathBuf::from("/usr/local/bin/ffmpeg"),
            PathBuf::from("/snap/bin/ffmpeg"),
        ] {
            if extra.is_file() {
                return Some(extra);
            }
        }
    }

    find_bin_in_path(bin_name)
}

/// Automatically installs FFmpeg using the native OS package manager.
pub fn install_ffmpeg_auto(reporter: &Reporter) -> Result<PathBuf, String> {
    if let Some(existing) = find_ffmpeg() {
        reporter.info(format!(
            "FFmpeg already available at {}",
            existing.display()
        ));
        return Ok(existing);
    }

    reporter.phase(Phase::InstallingDeps, "Installing FFmpeg");

    #[cfg(target_os = "windows")]
    {
        if let Some(winget) = find_bin_in_path("winget.exe") {
            reporter.info("Installing FFmpeg via WinGet (Gyan.FFmpeg)...");
            let output = Command::new(&winget)
                .args([
                    "install",
                    "--id",
                    "Gyan.FFmpeg",
                    "-e",
                    "--accept-source-agreements",
                    "--accept-package-agreements",
                    "--disable-interactivity",
                ])
                .no_window()
                .output()
                .map_err(|e| format!("Failed to run winget: {e}"))?;
            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                let stdout = String::from_utf8_lossy(&output.stdout);
                let detail = if !stderr.trim().is_empty() {
                    stderr.trim()
                } else {
                    stdout.trim()
                };
                reporter.warn(format!("WinGet returned non-zero status: {detail}"));
            }
        } else if let Some(choco) = find_bin_in_path("choco.exe") {
            reporter.info("Installing FFmpeg via Chocolatey...");
            let output = Command::new(&choco)
                .args(["install", "ffmpeg", "-y"])
                .no_window()
                .output()
                .map_err(|e| format!("Failed to run choco: {e}"))?;
            if !output.status.success() {
                return Err(format!(
                    "Chocolatey failed to install FFmpeg: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                ));
            }
        } else if let Some(scoop) =
            find_bin_in_path("scoop.cmd").or_else(|| find_bin_in_path("scoop"))
        {
            reporter.info("Installing FFmpeg via Scoop...");
            let output = Command::new(&scoop)
                .args(["install", "ffmpeg"])
                .no_window()
                .output()
                .map_err(|e| format!("Failed to run scoop: {e}"))?;
            if !output.status.success() {
                return Err(format!(
                    "Scoop failed to install FFmpeg: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                ));
            }
        } else {
            return Err(
                "No supported Windows package manager (winget/choco/scoop) found. Install FFmpeg manually and retry."
                    .into(),
            );
        }
    }

    #[cfg(target_os = "macos")]
    {
        let brew = [
            PathBuf::from("/opt/homebrew/bin/brew"),
            PathBuf::from("/usr/local/bin/brew"),
        ]
        .into_iter()
        .find(|p| p.is_file())
        .or_else(|| find_bin_in_path("brew"));

        let Some(brew_bin) = brew else {
            return Err(
                "Homebrew not found. Install Homebrew from https://brew.sh or install FFmpeg manually."
                    .into(),
            );
        };
        reporter.info("Installing FFmpeg via Homebrew (brew install ffmpeg)...");
        let output = Command::new(&brew_bin)
            .args(["install", "ffmpeg"])
            .output()
            .map_err(|e| format!("Failed to run brew: {e}"))?;
        if !output.status.success() {
            return Err(format!(
                "Homebrew failed to install FFmpeg: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
    }

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        let is_root = Command::new("id")
            .arg("-u")
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "0")
            .unwrap_or(false);

        let (pm_name, shell_cmd) = if find_bin_in_path("apt-get").is_some() {
            (
                "apt (Debian/Ubuntu)",
                "apt-get update && DEBIAN_FRONTEND=noninteractive apt-get install -y ffmpeg",
            )
        } else if find_bin_in_path("dnf").is_some() {
            ("dnf (Fedora/RHEL)", "dnf install -y ffmpeg")
        } else if find_bin_in_path("pacman").is_some() {
            ("pacman (Arch)", "pacman -Sy --noconfirm ffmpeg")
        } else if find_bin_in_path("zypper").is_some() {
            (
                "zypper (openSUSE)",
                "zypper --non-interactive install ffmpeg",
            )
        } else {
            return Err(
                "Unsupported Linux package manager. Install ffmpeg with your distro package manager and retry."
                    .into(),
            );
        };

        reporter.info(format!("Installing FFmpeg via {pm_name}..."));
        let output = if is_root {
            Command::new("sh").args(["-c", shell_cmd]).output()
        } else if let Some(pkexec) = find_bin_in_path("pkexec") {
            Command::new(pkexec).args(["sh", "-c", shell_cmd]).output()
        } else {
            return Err(format!(
                "pkexec is not available for graphical elevation. Run manually: sudo {shell_cmd}"
            ));
        }
        .map_err(|e| format!("Failed to run Linux package manager: {e}"))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!(
                "FFmpeg installation was cancelled or failed: {}",
                stderr.trim()
            ));
        }
    }

    if let Some(found) = find_ffmpeg() {
        reporter.success(format!("FFmpeg installed: {}", found.display()));
        return Ok(found);
    }

    Err(format!(
        "FFmpeg installation finished, but the binary was not found. Try restarting the app or run: {}",
        ffmpeg_install_hint()
    ))
}

pub fn collect_status() -> AppStatus {
    let asar = asar_path();
    let inspection = inspect_asar(&asar);
    let backups = list_backups(&asar);
    let installed = cached_wallpaper_path();
    let has_installed = installed.is_file();

    AppStatus {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        platform: platform_name().to_string(),
        asar_path: asar.to_string_lossy().into_owned(),
        asar_exists: inspection.exists,
        asar_valid: inspection.valid,
        hook_installed: inspection.hook_installed,
        can_auto_hook: inspection.can_auto_hook,
        needs_elevation: inspection.needs_elevation,
        missing_entries: inspection.missing_entries,
        asar_error: inspection.error,
        ffmpeg_path: find_ffmpeg().map(|p| p.to_string_lossy().into_owned()),
        ffmpeg_install_hint: ffmpeg_install_hint().to_string(),
        antigravity_running: antigravity_running(),
        backup_count: backups.len(),
        oldest_backup: select_original_backup(&asar)
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned())),
        has_installed_wallpaper: has_installed,
        installed_wallpaper_path: has_installed.then(|| installed.to_string_lossy().into_owned()),
        work_dir: work_dir().to_string_lossy().into_owned(),
        log_path: log_path().to_string_lossy().into_owned(),
        config: load_config(),
    }
}

fn encode_video_to_mp4(
    ffmpeg: &Path,
    source: &Path,
    out_path: &Path,
    reporter: &Reporter,
) -> Result<(), String> {
    let tmp_mp4 = work_dir().join("wallpaper-encode.mp4");
    let output = Command::new(ffmpeg)
        .args(["-y", "-v", "error", "-i"])
        .arg(source)
        .args([
            "-vf",
            FFMPEG_MP4_FILTER,
            "-c:v",
            "libx264",
            "-preset",
            "fast",
            "-crf",
            "20",
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
            "-an",
        ])
        .arg(&tmp_mp4)
        .no_window()
        .output()
        .map_err(|e| format!("Failed to launch ffmpeg: {e}"))?;

    if !output.status.success() || !tmp_mp4.is_file() {
        let _ = fs::remove_file(&tmp_mp4);
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("MP4 encode failed: {}", stderr.trim()));
    }

    let size = fs::metadata(&tmp_mp4).map(|m| m.len()).unwrap_or(0);
    reporter.info(format!(
        "HD MP4 video ready ({:.2} MiB).",
        size as f64 / (1024.0 * 1024.0)
    ));
    fs::copy(&tmp_mp4, out_path).map_err(|e| format!("Failed to store MP4: {e}"))?;
    let _ = fs::remove_file(&tmp_mp4);
    Ok(())
}

fn encode_video_to_animated_webp(
    ffmpeg: &Path,
    source: &Path,
    out_path: &Path,
    reporter: &Reporter,
) -> Result<(), String> {
    let tmp_webp = work_dir().join("wallpaper-encode.webp");
    let output = Command::new(ffmpeg)
        .args(["-y", "-v", "error", "-i"])
        .arg(source)
        .args([
            "-vf",
            FFMPEG_WEBP_FILTER,
            "-vcodec",
            "libwebp",
            "-lossless",
            "0",
            "-compression_level",
            "4",
            "-q:v",
            "78",
            "-loop",
            "0",
            "-an",
        ])
        .arg(&tmp_webp)
        .no_window()
        .output()
        .map_err(|e| format!("Failed to launch ffmpeg: {e}"))?;

    if !output.status.success() || !tmp_webp.is_file() {
        let _ = fs::remove_file(&tmp_webp);
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("WebP encode failed: {}", stderr.trim()));
    }

    let size = fs::metadata(&tmp_webp).map(|m| m.len()).unwrap_or(0);
    reporter.info(format!(
        "Animated WebP ready ({:.2} MiB, 24-bit HD).",
        size as f64 / (1024.0 * 1024.0)
    ));

    if size > MAX_ANIMATED_BYTES {
        reporter.info("WebP exceeds 14 MiB — optimizing to 960 px / 15 fps...");
        let retry = Command::new(ffmpeg)
            .args(["-y", "-v", "error", "-i"])
            .arg(source)
            .args([
                "-vf",
                FFMPEG_WEBP_COMPACT_FILTER,
                "-vcodec",
                "libwebp",
                "-lossless",
                "0",
                "-compression_level",
                "4",
                "-q:v",
                "68",
                "-loop",
                "0",
                "-an",
            ])
            .arg(&tmp_webp)
            .no_window()
            .output()
            .map_err(|e| format!("Failed to launch ffmpeg: {e}"))?;
        if !retry.status.success() {
            let _ = fs::remove_file(&tmp_webp);
            return Err(format!(
                "WebP optimization failed: {}",
                String::from_utf8_lossy(&retry.stderr).trim()
            ));
        }
        let compact_size = fs::metadata(&tmp_webp).map(|m| m.len()).unwrap_or(0);
        reporter.info(format!(
            "Compact Animated WebP ready ({:.2} MiB).",
            compact_size as f64 / (1024.0 * 1024.0)
        ));
    }

    fs::copy(&tmp_webp, out_path).map_err(|e| format!("Failed to store WebP: {e}"))?;
    let _ = fs::remove_file(&tmp_webp);
    Ok(())
}

fn run_ffmpeg_gif(
    ffmpeg: &Path,
    source: &Path,
    gif_path: &Path,
    reporter: &Reporter,
) -> Result<(), String> {
    let output = Command::new(ffmpeg)
        .args(["-y", "-v", "error", "-i"])
        .arg(source)
        .args(["-vf", FFMPEG_GIF_FILTER, "-loop", "0"])
        .arg(gif_path)
        .no_window()
        .output()
        .map_err(|e| format!("Failed to launch ffmpeg: {e}"))?;

    if !output.status.success() || !gif_path.is_file() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("ffmpeg failed: {}", stderr.trim()));
    }

    let size = fs::metadata(gif_path).map(|m| m.len()).unwrap_or(0);
    reporter.info(format!(
        "GIF ready ({:.2} MiB).",
        size as f64 / (1024.0 * 1024.0)
    ));

    if size > MAX_ANIMATED_BYTES {
        reporter.info("GIF exceeds 14 MiB — re-encoding at 10 fps / 480 px...");
        let retry = Command::new(ffmpeg)
            .args(["-y", "-v", "error", "-i"])
            .arg(source)
            .args(["-vf", FFMPEG_GIF_COMPACT_FILTER, "-loop", "0"])
            .arg(gif_path)
            .no_window()
            .output()
            .map_err(|e| format!("Failed to launch ffmpeg: {e}"))?;
        if !retry.status.success() {
            let stderr = String::from_utf8_lossy(&retry.stderr);
            return Err(format!("ffmpeg downscale failed: {}", stderr.trim()));
        }
    }

    Ok(())
}

/// Generates a short playable GIF preview for containers/codecs the WebView cannot decode natively.
pub fn generate_preview_fallback(source: &Path) -> Result<PathBuf, String> {
    let ffmpeg = find_ffmpeg().ok_or_else(|| {
        format!(
            "FFmpeg not found. Click Install FFmpeg or run: {}",
            ffmpeg_install_hint()
        )
    })?;
    fs::create_dir_all(work_dir()).map_err(|e| e.to_string())?;
    let out = preview_fallback_path();
    let output = Command::new(&ffmpeg)
        .args(["-y", "-v", "error", "-t", "5", "-i"])
        .arg(source)
        .args(["-vf", FFMPEG_PREVIEW_FILTER, "-loop", "0"])
        .arg(&out)
        .no_window()
        .output()
        .map_err(|e| format!("Failed to launch ffmpeg for preview: {e}"))?;

    if !output.status.success() || !out.is_file() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Preview transcode failed: {}", stderr.trim()));
    }
    Ok(out)
}

pub fn antigravity_running() -> bool {
    #[cfg(target_os = "windows")]
    {
        Command::new("tasklist")
            .args(["/FI", "IMAGENAME eq Antigravity.exe", "/NH"])
            .no_window()
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).contains("Antigravity.exe"))
            .unwrap_or(false)
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("pgrep")
            .args(["-x", "Antigravity"])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        Command::new("pgrep")
            .args(["-x", "antigravity"])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
            || Command::new("pgrep")
                .args(["-x", "Antigravity"])
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
    }
}

fn wait_until_closed(timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if !antigravity_running() {
            return true;
        }
        thread::sleep(Duration::from_millis(300));
    }
    !antigravity_running()
}

pub fn close_antigravity(reporter: &Reporter) -> Result<bool, String> {
    if std::env::var("AGY_NO_CLOSE").is_ok() {
        reporter.info("[test] Skipping Antigravity close/restart (AGY_NO_CLOSE set).");
        return Ok(false);
    }
    if !antigravity_running() {
        return Ok(false);
    }
    reporter.info("Closing Antigravity...");

    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("taskkill")
            .args(["/IM", "Antigravity.exe"])
            .no_window()
            .output();
        if wait_until_closed(Duration::from_secs(4)) {
            reporter.info("Antigravity closed.");
            return Ok(true);
        }
        reporter.warn("Graceful exit timed out — terminating Antigravity forcefully...");
        let _ = Command::new("taskkill")
            .args(["/IM", "Antigravity.exe", "/T", "/F"])
            .no_window()
            .output();
        if wait_until_closed(Duration::from_secs(2)) {
            reporter.info("Antigravity closed.");
            return Ok(true);
        }

        // Antigravity's language_server.exe automatically respawns sidecar Antigravity.exe
        // processes (ELECTRON_RUN_AS_NODE) even after the GUI is closed. Stop only the
        // language_server.exe living inside this Antigravity install's resources\bin folder.
        if let Some(res_dir) = asar_path().parent() {
            let bin_dir = res_dir.join("bin");
            let bin_str = bin_dir.to_string_lossy().replace('\'', "''");
            let ps_script = format!(
                "$d = '{bin_str}'; Get-CimInstance Win32_Process -Filter \"Name='language_server.exe'\" -ErrorAction SilentlyContinue | Where-Object {{ $_.ExecutablePath -and $_.ExecutablePath.StartsWith($d, [System.StringComparison]::OrdinalIgnoreCase) }} | ForEach-Object {{ Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }}"
            );
            reporter.info("Stopping lingering Antigravity background sidecars...");
            let _ = Command::new("powershell")
                .args(["-NoProfile", "-NonInteractive", "-Command", &ps_script])
                .no_window()
                .output();
            let _ = Command::new("taskkill")
                .args(["/IM", "Antigravity.exe", "/T", "/F"])
                .no_window()
                .output();
        }
        if wait_until_closed(Duration::from_secs(3)) {
            reporter.info("Antigravity closed.");
            return Ok(true);
        }
        reporter.warn(
            "Background Antigravity helper is still present — attempting app.asar patch anyway...",
        );
        Ok(true)
    }

    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("osascript")
            .args(["-e", "tell application \"Antigravity\" to quit"])
            .output();
        if wait_until_closed(Duration::from_secs(6)) {
            return Ok(true);
        }
        reporter.warn("Graceful exit timed out — terminating Antigravity forcefully...");
        let _ = Command::new("pkill")
            .args(["-9", "-x", "Antigravity"])
            .output();
    }

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        let _ = Command::new("pkill")
            .args(["-TERM", "-x", "antigravity"])
            .output();
        let _ = Command::new("pkill")
            .args(["-TERM", "-x", "Antigravity"])
            .output();
        if wait_until_closed(Duration::from_secs(6)) {
            return Ok(true);
        }
        reporter.warn("Graceful exit timed out — terminating Antigravity forcefully...");
        let _ = Command::new("pkill")
            .args(["-KILL", "-x", "antigravity"])
            .output();
        let _ = Command::new("pkill")
            .args(["-KILL", "-x", "Antigravity"])
            .output();
    }

    #[cfg(not(target_os = "windows"))]
    {
        if wait_until_closed(Duration::from_secs(6)) {
            reporter.info("Antigravity closed.");
            return Ok(true);
        }
        Err("Antigravity did not close in time. Close it manually and retry.".into())
    }
}

pub fn restart_antigravity() -> Result<(), String> {
    if std::env::var("AGY_NO_CLOSE").is_ok() {
        return Ok(());
    }

    #[cfg(target_os = "macos")]
    {
        let asar = asar_path();
        if let Some(bundle) = crate::config::macos_app_bundle(&asar) {
            Command::new("open")
                .arg(&bundle)
                .spawn()
                .map_err(|e| format!("Failed to launch Antigravity.app: {e}"))?;
            return Ok(());
        }
    }

    let exe = app_exe();
    if !exe.is_file() {
        return Err(format!(
            "Antigravity executable not found: {}",
            exe.display()
        ));
    }
    Command::new(&exe)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .no_window()
        .spawn()
        .map_err(|e| format!("Failed to start Antigravity: {e}"))?;
    Ok(())
}

pub fn install_wallpaper(
    source: Option<&str>,
    config: &WallpaperConfig,
    restart: bool,
    reporter: &Reporter,
) -> Result<(), String> {
    reporter.phase(Phase::Preparing, "Validating wallpaper source");
    fs::create_dir_all(work_dir()).map_err(|e| e.to_string())?;

    let source_str = source
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or("No wallpaper file selected.")?;
    let raw_source = PathBuf::from(source_str);
    let source_path = if let Some(we_project) = crate::wallpaper_engine::detect_project(&raw_source)
    {
        let imported = crate::wallpaper_engine::import_project(&we_project, reporter)?;
        imported.media_path
    } else {
        raw_source
    };

    if !source_path.is_file() {
        return Err(format!("File does not exist: {}", source_path.display()));
    }

    let gif_path = cached_wallpaper_path();
    let staged_media = work_dir().join("wallpaper.staging");
    let _ = fs::remove_file(&staged_media);
    let extension = source_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();

    let prepare_result: Result<(), String> = match extension.as_str() {
        "gif" | "png" | "jpg" | "jpeg" | "webp" | "bmp" => {
            reporter.phase(Phase::Preparing, "Copying wallpaper media");
            reporter.info(format!(
                "Preparing {} wallpaper...",
                extension.to_ascii_uppercase()
            ));
            fs::copy(&source_path, &staged_media)
                .map(|_| ())
                .map_err(|e| format!("Failed to copy media: {e}"))
        }
        "mp4" | "webm" => {
            let file_size = fs::metadata(&source_path).map(|m| m.len()).unwrap_or(0);
            if file_size > 0
                && file_size <= MAX_DIRECT_VIDEO_BYTES
                && file_has_direct_video_header(&source_path)
            {
                reporter.phase(Phase::Preparing, "Embedding original HD video");
                reporter.info(format!(
                    "Using original {} video without re-encoding ({:.2} MiB)...",
                    extension.to_ascii_uppercase(),
                    file_size as f64 / (1024.0 * 1024.0)
                ));
                fs::copy(&source_path, &staged_media)
                    .map(|_| ())
                    .map_err(|e| format!("Failed to copy video: {e}"))
            } else {
                let ffmpeg = match find_ffmpeg() {
                    Some(path) => Ok(path),
                    None => {
                        reporter.info("FFmpeg not found — installing it automatically...");
                        install_ffmpeg_auto(reporter)
                    }
                };
                match ffmpeg {
                    Ok(ffmpeg) => {
                        reporter.phase(Phase::Converting, "Optimizing video to HD MP4");
                        reporter.info("Optimizing large video to HD MP4 via FFmpeg...");
                        if let Err(mp4_err) =
                            encode_video_to_mp4(&ffmpeg, &source_path, &staged_media, reporter)
                        {
                            reporter.warn(format!(
                                "MP4 encoder unavailable ({mp4_err}) — falling back to Animated WebP..."
                            ));
                            if let Err(webp_err) = encode_video_to_animated_webp(
                                &ffmpeg,
                                &source_path,
                                &staged_media,
                                reporter,
                            ) {
                                reporter.warn(format!(
                                    "Animated WebP unavailable ({webp_err}) — falling back to GIF..."
                                ));
                                run_ffmpeg_gif(&ffmpeg, &source_path, &staged_media, reporter)
                            } else {
                                Ok(())
                            }
                        } else {
                            Ok(())
                        }
                    }
                    Err(e) => Err(e),
                }
            }
        }
        "mkv" | "mov" | "avi" => {
            let ffmpeg = match find_ffmpeg() {
                Some(path) => Ok(path),
                None => {
                    reporter.info("FFmpeg not found — installing it automatically...");
                    install_ffmpeg_auto(reporter)
                }
            };
            match ffmpeg {
                Ok(ffmpeg) => {
                    reporter.phase(Phase::Converting, "Converting video to HD MP4");
                    reporter.info("Converting video to hardware-accelerated HD MP4 via FFmpeg...");
                    if let Err(mp4_err) =
                        encode_video_to_mp4(&ffmpeg, &source_path, &staged_media, reporter)
                    {
                        reporter.warn(format!(
                            "MP4 encoder unavailable ({mp4_err}) — falling back to Animated WebP..."
                        ));
                        if let Err(webp_err) = encode_video_to_animated_webp(
                            &ffmpeg,
                            &source_path,
                            &staged_media,
                            reporter,
                        ) {
                            reporter.warn(format!(
                                "Animated WebP unavailable ({webp_err}) — falling back to GIF..."
                            ));
                            run_ffmpeg_gif(&ffmpeg, &source_path, &staged_media, reporter)
                        } else {
                            Ok(())
                        }
                    } else {
                        Ok(())
                    }
                }
                Err(e) => Err(e),
            }
        }
        other => Err(format!("Unsupported format: .{other}")),
    };
    if let Err(err) = prepare_result {
        let _ = fs::remove_file(&staged_media);
        return Err(err);
    }

    // Preserve any saved custom_asar_path when saving appearance config.
    let mut merged_cfg = load_config();
    merged_cfg.dim = config.dim;
    merged_cfg.mode = config.mode;
    if config.custom_asar_path.is_some() {
        merged_cfg.custom_asar_path = config.custom_asar_path.clone();
    }
    write_config(&merged_cfg)?;

    let bg_bytes = fs::read(&staged_media).map_err(|e| {
        let _ = fs::remove_file(&staged_media);
        format!("Failed to read wallpaper: {e}")
    })?;
    if !is_supported_media(&bg_bytes) {
        let _ = fs::remove_file(&staged_media);
        return Err(
            "Selected file is not a valid MP4, WebM, GIF, PNG, JPEG, WebP, or BMP wallpaper."
                .into(),
        );
    }

    reporter.phase(Phase::Patching, "Patching app.asar");
    reporter.info("Patching app.asar (installing wallpaper hook automatically if needed)...");
    let closed = close_antigravity(reporter)?;
    let patch_result = patch_asar_file(&asar_path(), &bg_bytes, MODULE_CJS.as_bytes(), reporter);
    if let Err(err) = patch_result {
        let _ = fs::remove_file(&staged_media);
        if closed {
            let _ = restart_antigravity();
        }
        return Err(err);
    }

    // Commit staged wallpaper into cache only after app.asar patching succeeds.
    if fs::rename(&staged_media, &gif_path).is_err() {
        let _ = fs::copy(&staged_media, &gif_path);
        let _ = fs::remove_file(&staged_media);
    }

    if restart {
        reporter.phase(Phase::Restarting, "Restarting Antigravity");
        restart_antigravity()?;
        reporter.success("Wallpaper installed and Antigravity restarted.");
    } else {
        reporter.success("Wallpaper installed (restart skipped).");
    }

    reporter.phase(Phase::Done, "Complete");
    Ok(())
}

pub fn apply_settings(
    config: &WallpaperConfig,
    restart: bool,
    reporter: &Reporter,
) -> Result<(), String> {
    reporter.phase(Phase::Preparing, "Saving configuration");
    let mut merged = load_config();
    merged.dim = config.dim;
    merged.mode = config.mode;
    if config.custom_asar_path.is_some() {
        merged.custom_asar_path = config.custom_asar_path.clone();
    }
    write_config(&merged)?;
    reporter.info(format!(
        "Saved config: dim {}%, mode {}.",
        (merged.clone().clamped().dim * 100.0).round() as i32,
        merged.mode.as_str()
    ));

    if restart {
        reporter.phase(Phase::Restarting, "Restarting Antigravity");
        close_antigravity(reporter)?;
        restart_antigravity()?;
        reporter.success("Settings applied and Antigravity restarted.");
    } else {
        reporter.success("Settings saved (restart Antigravity to see changes).");
    }

    reporter.phase(Phase::Done, "Settings applied");
    Ok(())
}

pub fn restart_only(reporter: &Reporter) -> Result<(), String> {
    reporter.phase(Phase::Restarting, "Restarting Antigravity");
    close_antigravity(reporter)?;
    restart_antigravity()?;
    reporter.success("Antigravity restarted.");
    reporter.phase(Phase::Done, "Restarted");
    Ok(())
}

pub fn restore_original(reporter: &Reporter) -> Result<(), String> {
    reporter.phase(Phase::Patching, "Restoring original app.asar");
    let asar = asar_path();
    let original = select_original_backup(&asar).ok_or("No app.asar backups found.")?;

    let closed = close_antigravity(reporter)?;
    if let Err(err) = restore_asar_from_backup(&asar, &original, reporter) {
        if closed {
            let _ = restart_antigravity();
        }
        return Err(err);
    }

    reporter.success(format!(
        "Restored original archive from {}",
        original
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    ));

    reporter.phase(Phase::Restarting, "Restarting Antigravity");
    restart_antigravity()?;
    reporter.phase(Phase::Done, "Original restored");
    Ok(())
}

pub fn open_in_file_manager(target: &Path) -> Result<(), String> {
    fs::create_dir_all(work_dir()).map_err(|e| e.to_string())?;
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer.exe")
            .arg(target)
            .spawn()
            .map_err(|e| format!("Failed to open Explorer: {e}"))?;
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(target)
            .spawn()
            .map_err(|e| format!("Failed to open Finder: {e}"))?;
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        Command::new("xdg-open")
            .arg(target)
            .spawn()
            .map_err(|e| format!("Failed to open file manager: {e}"))?;
    }
    Ok(())
}

trait CommandNoWindow {
    fn no_window(&mut self) -> &mut Self;
}

impl CommandNoWindow for Command {
    #[cfg(windows)]
    fn no_window(&mut self) -> &mut Self {
        use std::os::windows::process::CommandExt;
        self.creation_flags(0x0800_0000)
    }

    #[cfg(not(windows))]
    fn no_window(&mut self) -> &mut Self {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_gif_magic_headers() {
        assert!(is_gif(b"GIF89a\x01\x00"));
        assert!(is_gif(b"GIF87a\x01\x00"));
        assert!(!is_gif(b"PNG\x89\x50\x4e\x47"));
        assert!(!is_gif(b"GIF"));
    }

    #[test]
    fn recognizes_supported_extensions() {
        assert!(is_supported_extension(Path::new("loop.MP4")));
        assert!(is_supported_extension(Path::new("scene.webm")));
        assert!(is_supported_extension(Path::new("bg.gif")));
        assert!(is_supported_extension(Path::new("photo.png")));
        assert!(is_supported_extension(Path::new("art.webp")));
        assert!(!is_supported_extension(Path::new("readme.txt")));
    }
}
