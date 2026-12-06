use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_DIM: f64 = 0.92;
pub const DEFAULT_DIM: f64 = 0.6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ScaleMode {
    #[default]
    Stretch,
    Contain,
    Center,
}

impl ScaleMode {
    pub fn as_str(self) -> &'static str {
        match self {
            ScaleMode::Stretch => "stretch",
            ScaleMode::Contain => "contain",
            ScaleMode::Center => "center",
        }
    }

    pub fn from_str_lossy(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "contain" => ScaleMode::Contain,
            "center" => ScaleMode::Center,
            _ => ScaleMode::Stretch,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WallpaperConfig {
    #[serde(default = "default_dim")]
    pub dim: f64,
    #[serde(default)]
    pub mode: ScaleMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_asar_path: Option<String>,
}

fn default_dim() -> f64 {
    DEFAULT_DIM
}

impl Default for WallpaperConfig {
    fn default() -> Self {
        Self {
            dim: DEFAULT_DIM,
            mode: ScaleMode::Stretch,
            custom_asar_path: None,
        }
    }
}

impl WallpaperConfig {
    pub fn clamped(mut self) -> Self {
        if !self.dim.is_finite() {
            self.dim = DEFAULT_DIM;
        }
        self.dim = self.dim.clamp(0.0, MAX_DIM);
        self.custom_asar_path = self
            .custom_asar_path
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty());
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Idle,
    InstallingDeps,
    Preparing,
    Converting,
    Patching,
    Restarting,
    Done,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Info,
    Success,
    Warn,
    Error,
}

#[derive(Debug, Clone, Serialize)]
pub struct LogEntry {
    pub timestamp_ms: u64,
    pub level: LogLevel,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AppStatus {
    pub app_version: String,
    pub platform: String,
    pub asar_path: String,
    pub asar_exists: bool,
    pub asar_valid: bool,
    pub hook_installed: bool,
    pub can_auto_hook: bool,
    pub needs_elevation: bool,
    pub missing_entries: Vec<String>,
    pub asar_error: Option<String>,
    pub ffmpeg_path: Option<String>,
    pub ffmpeg_install_hint: String,
    pub antigravity_running: bool,
    pub backup_count: usize,
    pub oldest_backup: Option<String>,
    pub has_installed_wallpaper: bool,
    pub installed_wallpaper_path: Option<String>,
    pub work_dir: String,
    pub log_path: String,
    pub config: WallpaperConfig,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
pub enum UiEvent {
    Log(LogEntry),
    Phase { phase: Phase, detail: String },
    Busy(bool),
    Status(Box<AppStatus>),
}

type EventListener = Arc<dyn Fn(UiEvent) + Send + Sync>;

#[derive(Clone)]
pub struct Reporter {
    log_file: PathBuf,
    listener: Option<EventListener>,
    echo_stdout: bool,
}

impl Reporter {
    pub fn cli() -> Self {
        Self {
            log_file: log_path(),
            listener: None,
            echo_stdout: true,
        }
    }

    pub fn with_listener(listener: EventListener) -> Self {
        Self {
            log_file: log_path(),
            listener: Some(listener),
            echo_stdout: false,
        }
    }

    pub fn info(&self, message: impl AsRef<str>) {
        self.record(LogLevel::Info, message.as_ref());
    }

    pub fn success(&self, message: impl AsRef<str>) {
        self.record(LogLevel::Success, message.as_ref());
    }

    pub fn warn(&self, message: impl AsRef<str>) {
        self.record(LogLevel::Warn, message.as_ref());
    }

    pub fn error(&self, message: impl AsRef<str>) {
        self.record(LogLevel::Error, message.as_ref());
    }

    pub fn phase(&self, phase: Phase, detail: impl Into<String>) {
        if let Some(listener) = &self.listener {
            listener(UiEvent::Phase {
                phase,
                detail: detail.into(),
            });
        }
    }

    pub fn set_busy(&self, busy: bool) {
        if let Some(listener) = &self.listener {
            listener(UiEvent::Busy(busy));
        }
    }

    pub fn emit_status(&self, status: AppStatus) {
        if let Some(listener) = &self.listener {
            listener(UiEvent::Status(Box::new(status)));
        }
    }

    fn record(&self, level: LogLevel, message: &str) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let iso = format_utc_iso(now.as_secs());
        let tag = match level {
            LogLevel::Info => "INFO",
            LogLevel::Success => "OK",
            LogLevel::Warn => "WARN",
            LogLevel::Error => "ERROR",
        };
        let line = format!("[{iso}] [{tag}] {message}\n");
        if let Some(parent) = self.log_file.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_file)
            .and_then(|mut file| file.write_all(line.as_bytes()));

        if self.echo_stdout {
            if matches!(level, LogLevel::Error) {
                eprintln!("[{tag}] {message}");
            } else {
                println!("[{tag}] {message}");
            }
        }

        if let Some(listener) = &self.listener {
            listener(UiEvent::Log(LogEntry {
                timestamp_ms: now.as_millis() as u64,
                level,
                message: message.to_string(),
            }));
        }
    }
}

pub fn platform_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    }
}

pub fn home_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        std::env::var("USERPROFILE")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("C:\\"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("/"))
    }
}

#[cfg(target_os = "windows")]
pub fn local_app_data() -> PathBuf {
    PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_else(|_| {
        home_dir()
            .join("AppData")
            .join("Local")
            .to_string_lossy()
            .into_owned()
    }))
}

pub fn work_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        local_app_data().join("antigravity-wallpaper")
    }
    #[cfg(target_os = "macos")]
    {
        home_dir()
            .join("Library")
            .join("Application Support")
            .join("antigravity-wallpaper")
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        let base = std::env::var("XDG_CONFIG_HOME")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home_dir().join(".config"));
        base.join("antigravity-wallpaper")
    }
}

pub fn webview_data_dir() -> PathBuf {
    work_dir().join("webview-data")
}

pub fn config_path() -> PathBuf {
    work_dir().join("config.json")
}

pub fn log_path() -> PathBuf {
    work_dir().join("wallpaper.log")
}

pub fn cached_wallpaper_path() -> PathBuf {
    work_dir().join("wallpaper.gif")
}

pub fn preview_fallback_path() -> PathBuf {
    work_dir().join("preview-fallback.gif")
}

pub fn staged_asar_path() -> PathBuf {
    work_dir().join("app.asar.wallpaper.pending")
}

#[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
fn find_in_path(binary_name: &str) -> Option<PathBuf> {
    let path_env = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_env) {
        let candidate = dir.join(binary_name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

pub fn asar_path() -> PathBuf {
    if let Ok(override_path) = std::env::var("AGY_ASAR_OVERRIDE") {
        if !override_path.trim().is_empty() {
            return PathBuf::from(override_path);
        }
    }

    let cfg = load_config();
    if let Some(custom) = cfg.custom_asar_path {
        return PathBuf::from(custom);
    }

    if let Ok(override_exe) = std::env::var("AGY_EXE_OVERRIDE") {
        if !override_exe.trim().is_empty() {
            if let Some(derived) = derive_asar_from_exe(Path::new(&override_exe)) {
                return derived;
            }
        }
    }

    let candidates = default_asar_candidates();
    for candidate in &candidates {
        if candidate.is_file() {
            return candidate.clone();
        }
    }

    candidates
        .into_iter()
        .next()
        .unwrap_or_else(|| PathBuf::from("app.asar"))
}

fn derive_asar_from_exe(exe: &Path) -> Option<PathBuf> {
    let canonical = fs::canonicalize(exe).unwrap_or_else(|_| exe.to_path_buf());
    #[cfg(target_os = "macos")]
    {
        // Antigravity.app/Contents/MacOS/Antigravity -> Antigravity.app/Contents/Resources/app.asar
        if let Some(contents) = canonical.parent().and_then(Path::parent) {
            let mac_asar = contents.join("Resources").join("app.asar");
            if mac_asar.is_file() {
                return Some(mac_asar);
            }
        }
    }
    let parent = canonical.parent()?;
    Some(parent.join("resources").join("app.asar"))
}

fn default_asar_candidates() -> Vec<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        let local = local_app_data();
        let mut out = vec![
            local
                .join("Programs")
                .join("antigravity")
                .join("resources")
                .join("app.asar"),
            local
                .join("Programs")
                .join("Antigravity")
                .join("resources")
                .join("app.asar"),
        ];
        if let Ok(pf) = std::env::var("ProgramFiles") {
            out.push(
                PathBuf::from(pf)
                    .join("Antigravity")
                    .join("resources")
                    .join("app.asar"),
            );
        }
        out
    }

    #[cfg(target_os = "macos")]
    {
        vec![
            PathBuf::from("/Applications/Antigravity.app/Contents/Resources/app.asar"),
            home_dir().join("Applications/Antigravity.app/Contents/Resources/app.asar"),
        ]
    }

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        let mut out = Vec::new();
        for bin_name in ["antigravity", "Antigravity"] {
            if let Some(found) = find_in_path(bin_name) {
                if let Some(derived) = derive_asar_from_exe(&found) {
                    out.push(derived);
                }
            }
        }
        out.extend([
            PathBuf::from("/usr/share/antigravity/resources/app.asar"),
            PathBuf::from("/opt/Antigravity/resources/app.asar"),
            PathBuf::from("/opt/antigravity/resources/app.asar"),
            PathBuf::from("/usr/lib/antigravity/resources/app.asar"),
            home_dir().join(".local/share/antigravity/resources/app.asar"),
            home_dir().join(".local/opt/antigravity/resources/app.asar"),
        ]);
        out
    }
}

pub fn app_exe() -> PathBuf {
    if let Ok(override_exe) = std::env::var("AGY_EXE_OVERRIDE") {
        if !override_exe.trim().is_empty() {
            return PathBuf::from(override_exe);
        }
    }

    // Derive executable from active asar_path() first so custom installs launch properly.
    let asar = asar_path();
    if let Some(resources_dir) = asar.parent() {
        if let Some(app_root) = resources_dir.parent() {
            #[cfg(target_os = "windows")]
            {
                let exe = app_root.join("Antigravity.exe");
                if exe.is_file() {
                    return exe;
                }
            }
            #[cfg(target_os = "macos")]
            {
                let exe = app_root.join("MacOS").join("Antigravity");
                if exe.is_file() {
                    return exe;
                }
            }
            #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
            {
                for name in ["antigravity", "Antigravity"] {
                    let exe = app_root.join(name);
                    if exe.is_file() {
                        return exe;
                    }
                }
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        local_app_data()
            .join("Programs")
            .join("antigravity")
            .join("Antigravity.exe")
    }
    #[cfg(target_os = "macos")]
    {
        PathBuf::from("/Applications/Antigravity.app/Contents/MacOS/Antigravity")
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        find_in_path("antigravity")
            .or_else(|| find_in_path("Antigravity"))
            .unwrap_or_else(|| PathBuf::from("/usr/share/antigravity/antigravity"))
    }
}

#[cfg(target_os = "macos")]
pub fn macos_app_bundle(asar: &Path) -> Option<PathBuf> {
    // .../Antigravity.app/Contents/Resources/app.asar
    let contents = asar.parent()?.parent()?;
    let bundle = contents.parent()?;
    if bundle.extension().and_then(|e| e.to_str()) == Some("app") {
        Some(bundle.to_path_buf())
    } else {
        None
    }
}

pub fn load_config() -> WallpaperConfig {
    load_config_from(&config_path())
}

pub fn load_config_from(path: &Path) -> WallpaperConfig {
    fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str::<WallpaperConfig>(&raw).ok())
        .map(WallpaperConfig::clamped)
        .unwrap_or_default()
}

pub fn write_config(config: &WallpaperConfig) -> Result<(), String> {
    write_config_to(&config_path(), config)
}

pub fn write_config_to(path: &Path, config: &WallpaperConfig) -> Result<(), String> {
    let clean = config.clone().clamped();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create config directory: {e}"))?;
    }
    let body = serde_json::to_string_pretty(&clean)
        .map_err(|e| format!("Failed to serialize config.json: {e}"))?;
    fs::write(path, body).map_err(|e| format!("Failed to write config.json: {e}"))
}

fn format_utc_iso(unix_secs: u64) -> String {
    let days = (unix_secs / 86_400) as i64;
    let rem = unix_secs % 86_400;
    let hour = rem / 3600;
    let minute = (rem % 3600) / 60;
    let second = rem % 60;

    // Howard Hinnant's civil_from_days algorithm (days since 1970-01-01).
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };

    format!("{year:04}-{m:02}-{d:02}T{hour:02}:{minute:02}:{second:02}Z")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_clamps_dim_and_parses_modes() {
        let cfg = WallpaperConfig {
            dim: 1.5,
            mode: ScaleMode::from_str_lossy("CONTAIN"),
            custom_asar_path: Some("   ".into()),
        }
        .clamped();
        assert!((cfg.dim - MAX_DIM).abs() < 1e-9);
        assert_eq!(cfg.mode, ScaleMode::Contain);
        assert_eq!(cfg.custom_asar_path, None);

        let negative = WallpaperConfig {
            dim: -0.4,
            mode: ScaleMode::from_str_lossy("unknown"),
            custom_asar_path: Some("/opt/Antigravity/resources/app.asar".into()),
        }
        .clamped();
        assert_eq!(negative.dim, 0.0);
        assert_eq!(negative.mode, ScaleMode::Stretch);
        assert_eq!(
            negative.custom_asar_path.as_deref(),
            Some("/opt/Antigravity/resources/app.asar")
        );
    }

    #[test]
    fn config_roundtrip_on_disk() {
        let tmp = std::env::temp_dir().join("agy-wallpaper-cfg-test.json");
        let cfg = WallpaperConfig {
            dim: 0.725,
            mode: ScaleMode::Center,
            custom_asar_path: None,
        };
        write_config_to(&tmp, &cfg).unwrap();
        let loaded = load_config_from(&tmp);
        let _ = fs::remove_file(&tmp);

        assert!((loaded.dim - 0.725).abs() < 1e-6);
        assert_eq!(loaded.mode, ScaleMode::Center);
    }

    #[test]
    fn utc_iso_formats_epoch_correctly() {
        assert_eq!(format_utc_iso(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_utc_iso(1_700_000_000), "2023-11-14T22:13:20Z");
    }
}
