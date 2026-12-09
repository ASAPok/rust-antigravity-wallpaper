use crate::config::{staged_asar_path, work_dir, Reporter};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{ErrorKind, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const BLOCK_SIZE: u64 = 4 * 1024 * 1024;
pub const BG_GIF_ENTRY: &str = "dist/bg.gif";
pub const MODULE_CJS_ENTRY: &str = "dist/local-wallpaper.cjs";
pub const HOOK_TARGET_ENTRY: &str = "dist/utils.js";
pub const HOOK_MARKER: &str = "local-wallpaper.cjs";
pub const HOOK_ANCHOR: &str = "registerWindowWebContents(win, hubContents);";
pub const HOOK_INJECTION: &str = "require(\"./local-wallpaper.cjs\").attach(hubContents);";
pub const MIN_PRODUCTION_ENTRIES: usize = 50;

#[derive(Debug, Clone)]
pub struct AsarInspection {
    pub exists: bool,
    pub valid: bool,
    pub hook_installed: bool,
    pub can_auto_hook: bool,
    pub needs_elevation: bool,
    pub missing_entries: Vec<String>,
    pub error: Option<String>,
}

pub fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let result = hasher.finalize();
    result.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn integrity_object(data: &[u8]) -> Value {
    let mut blocks = Vec::new();
    let mut start = 0usize;
    while start < data.len() {
        let end = usize::min(start + BLOCK_SIZE as usize, data.len());
        blocks.push(Value::String(sha256_hex(&data[start..end])));
        start = end;
    }
    let mut integrity = Map::new();
    integrity.insert("algorithm".into(), Value::String("SHA256".into()));
    integrity.insert("hash".into(), Value::String(sha256_hex(data)));
    integrity.insert("blockSize".into(), Value::from(BLOCK_SIZE));
    integrity.insert("blocks".into(), Value::Array(blocks));
    Value::Object(integrity)
}

fn read_u32_le(bytes: &[u8], pos: usize) -> Result<u64, String> {
    if pos + 4 > bytes.len() {
        return Err("Unexpected end of ASAR header".into());
    }
    Ok(u32::from_le_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]]) as u64)
}

fn parse_header_sizes(prefix: &[u8]) -> Result<(u64, u64), String> {
    if prefix.len() < 16 {
        return Err("app.asar is too small".into());
    }
    let a = read_u32_le(prefix, 0)?;
    let b = read_u32_le(prefix, 4)?;
    let c = read_u32_le(prefix, 8)?;
    let d = read_u32_le(prefix, 12)?;
    if a != 4 || c + 4 != b || d + 4 > c {
        return Err("Unexpected app.asar header format".into());
    }
    Ok((b, d))
}

fn is_dir_writable(dir: &Path) -> bool {
    let probe = dir.join(".agy-wallpaper-write-probe");
    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
    {
        Ok(_) => {
            let _ = fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

/// Checks whether a JS source contains the wallpaper hook or an anchor where it can be injected.
fn detect_hook_anchor(source: &str) -> Option<(usize, String)> {
    if let Some(idx) = source.find(HOOK_ANCHOR) {
        let end = idx + HOOK_ANCHOR.len();
        let line_start = source[..idx].rfind('\n').map(|p| p + 1).unwrap_or(0);
        let indent: String = source[line_start..idx]
            .chars()
            .take_while(|c| *c == ' ' || *c == '\t')
            .collect();
        return Some((end, indent));
    }

    // Fallback: match minor whitespace/formatting differences around registerWindowWebContents(win, hubContents);
    let mut offset = 0usize;
    for line in source.split_inclusive('\n') {
        let trimmed = line.trim();
        if trimmed.starts_with("registerWindowWebContents(")
            && trimmed.contains("hubContents")
            && trimmed.ends_with(';')
        {
            let semi = line.rfind(';').unwrap_or(line.len());
            let indent: String = line
                .chars()
                .take_while(|c| *c == ' ' || *c == '\t')
                .collect();
            return Some((offset + semi + 1, indent));
        }
        offset += line.len();
    }
    None
}

/// Injects `require("./local-wallpaper.cjs").attach(hubContents);` right after the registration call.
/// Returns `Ok(None)` if already hooked, `Ok(Some(patched))` if newly injected.
pub fn inject_hook_into_js(source: &str) -> Result<Option<String>, String> {
    if source.contains(HOOK_MARKER) {
        return Ok(None);
    }
    let Some((insert_pos, indent)) = detect_hook_anchor(source) else {
        return Err("Hook anchor registerWindowWebContents(win, hubContents) not found".into());
    };
    let nl = if source.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let mut patched = String::with_capacity(source.len() + HOOK_INJECTION.len() + 16);
    patched.push_str(&source[..insert_pos]);
    patched.push_str(nl);
    patched.push_str(&indent);
    patched.push_str(HOOK_INJECTION);
    patched.push_str(&source[insert_pos..]);
    Ok(Some(patched))
}

fn read_entry_from_file(
    file: &mut File,
    data_start: u64,
    header: &mut Value,
    entry_path: &str,
) -> Option<Vec<u8>> {
    let entry = lookup_entry(header, entry_path)?;
    let offset = entry
        .get("offset")
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse::<u64>().ok())?;
    let size = entry.get("size").and_then(|v| v.as_u64())? as usize;
    if size > 16 * 1024 * 1024 {
        return None;
    }
    let mut buf = vec![0u8; size];
    file.seek(SeekFrom::Start(data_start + offset)).ok()?;
    file.read_exact(&mut buf).ok()?;
    Some(buf)
}

/// Fast non-destructive inspection reading only the ASAR header JSON and `dist/utils.js`.
pub fn inspect_asar(asar: &Path) -> AsarInspection {
    if !asar.is_file() {
        return AsarInspection {
            exists: false,
            valid: false,
            hook_installed: false,
            can_auto_hook: false,
            needs_elevation: false,
            missing_entries: vec![BG_GIF_ENTRY.into(), MODULE_CJS_ENTRY.into()],
            error: Some(format!("File not found: {}", asar.display())),
        };
    }

    let needs_elevation = asar
        .parent()
        .map(|parent| !is_dir_writable(parent))
        .unwrap_or(false);

    let mut file = match File::open(asar) {
        Ok(file) => file,
        Err(err) => {
            return AsarInspection {
                exists: true,
                valid: false,
                hook_installed: false,
                can_auto_hook: false,
                needs_elevation,
                missing_entries: vec![],
                error: Some(format!("Unable to open app.asar: {err}")),
            }
        }
    };

    let mut prefix = [0u8; 16];
    if let Err(err) = file.read_exact(&mut prefix) {
        return AsarInspection {
            exists: true,
            valid: false,
            hook_installed: false,
            can_auto_hook: false,
            needs_elevation,
            missing_entries: vec![],
            error: Some(format!("Unable to read ASAR prefix: {err}")),
        };
    }

    let (b, header_json_len) = match parse_header_sizes(&prefix) {
        Ok(sizes) => sizes,
        Err(err) => {
            return AsarInspection {
                exists: true,
                valid: false,
                hook_installed: false,
                can_auto_hook: false,
                needs_elevation,
                missing_entries: vec![],
                error: Some(err),
            }
        }
    };

    if header_json_len > 64 * 1024 * 1024 {
        return AsarInspection {
            exists: true,
            valid: false,
            hook_installed: false,
            can_auto_hook: false,
            needs_elevation,
            missing_entries: vec![],
            error: Some("ASAR header exceeds maximum safe size".into()),
        };
    }

    let mut json_buf = vec![0u8; header_json_len as usize];
    if let Err(err) = file.read_exact(&mut json_buf) {
        return AsarInspection {
            exists: true,
            valid: false,
            hook_installed: false,
            can_auto_hook: false,
            needs_elevation,
            missing_entries: vec![],
            error: Some(format!("Unable to read ASAR header JSON: {err}")),
        };
    }

    let mut header: Value = match serde_json::from_slice(&json_buf) {
        Ok(value) => value,
        Err(err) => {
            return AsarInspection {
                exists: true,
                valid: false,
                hook_installed: false,
                can_auto_hook: false,
                needs_elevation,
                missing_entries: vec![],
                error: Some(format!("Invalid ASAR header JSON: {err}")),
            }
        }
    };

    let mut missing_entries = Vec::new();
    for required in [BG_GIF_ENTRY, MODULE_CJS_ENTRY] {
        if lookup_entry(&mut header, required).is_none() {
            missing_entries.push(required.to_string());
        }
    }

    let data_start = 8 + b;
    let utils_bytes = read_entry_from_file(&mut file, data_start, &mut header, HOOK_TARGET_ENTRY);
    let (utils_hooked, utils_has_anchor) = match utils_bytes {
        Some(bytes) => {
            let text = String::from_utf8_lossy(&bytes);
            (
                text.contains(HOOK_MARKER),
                detect_hook_anchor(&text).is_some(),
            )
        }
        None => (false, false),
    };

    let hook_installed = missing_entries.is_empty() && utils_hooked;
    let has_dist_dir = header
        .get("files")
        .and_then(|v| v.as_object())
        .and_then(|m| m.get("dist"))
        .and_then(|v| v.as_object())
        .and_then(|m| m.get("files"))
        .is_some();
    let can_auto_hook = hook_installed || (has_dist_dir && (utils_hooked || utils_has_anchor));

    AsarInspection {
        exists: true,
        valid: true,
        hook_installed,
        can_auto_hook,
        needs_elevation,
        missing_entries,
        error: None,
    }
}

fn collect_entries(node: &Map<String, Value>, prefix: &str, entries: &mut Vec<String>) {
    for (key, value) in node {
        let path = if prefix.is_empty() {
            key.clone()
        } else {
            format!("{prefix}/{key}")
        };
        if let Some(map) = value.as_object() {
            if map.contains_key("files") {
                if let Some(child) = map.get("files").and_then(|v| v.as_object()) {
                    collect_entries(child, &path, entries);
                }
            } else if map.contains_key("offset") {
                entries.push(path);
            }
        }
    }
}

pub fn lookup_entry<'a>(header: &'a mut Value, path: &str) -> Option<&'a mut Map<String, Value>> {
    let mut parts = path.split('/');
    let mut node = header
        .get_mut("files")?
        .as_object_mut()?
        .get_mut(parts.next()?)?;
    for part in parts {
        node = node
            .as_object_mut()?
            .get_mut("files")?
            .as_object_mut()?
            .get_mut(part)?;
    }
    node.as_object_mut()
}

fn ensure_entry(header: &mut Value, path: &str) -> Result<(), String> {
    if lookup_entry(header, path).is_some() {
        return Ok(());
    }
    let parts: Vec<&str> = path.split('/').collect();
    if parts.is_empty() {
        return Err("Empty ASAR entry path".into());
    }
    let mut cursor = header
        .get_mut("files")
        .and_then(|v| v.as_object_mut())
        .ok_or("Invalid ASAR root files map")?;

    for dir in &parts[..parts.len() - 1] {
        let dir_val = cursor.entry((*dir).to_string()).or_insert_with(|| {
            let mut obj = Map::new();
            obj.insert("files".into(), Value::Object(Map::new()));
            Value::Object(obj)
        });
        cursor = dir_val
            .as_object_mut()
            .and_then(|m| m.get_mut("files"))
            .and_then(|v| v.as_object_mut())
            .ok_or_else(|| format!("Invalid ASAR directory node: {dir}"))?;
    }

    let mut file_obj = Map::new();
    file_obj.insert("size".into(), Value::from(0u64));
    file_obj.insert("offset".into(), Value::String("0".into()));
    cursor.insert(parts[parts.len() - 1].to_string(), Value::Object(file_obj));
    Ok(())
}

/// Patches an ASAR archive in memory.
/// Automatically inserts `dist/bg.gif` and `dist/local-wallpaper.cjs` if absent and
/// idempotently hooks `dist/utils.js` (or any `dist/*.js` containing the registration anchor).
pub fn patch_asar_bytes(
    blob: &[u8],
    new_gif: &[u8],
    module_cjs: &[u8],
    min_entries: usize,
) -> Result<Vec<u8>, String> {
    if blob.len() < 20 {
        return Err("app.asar is too small".into());
    }
    let (b, d) = parse_header_sizes(&blob[..16])?;
    let header_end = 16usize + d as usize;
    let data_start = (8 + b) as usize;
    if header_end > blob.len() || data_start > blob.len() {
        return Err("ASAR header points past end of file".into());
    }

    let mut header: Value = serde_json::from_slice(&blob[16..header_end])
        .map_err(|e| format!("Failed to parse ASAR header JSON: {e}"))?;

    // Collect original entries sorted by archive offset BEFORE inserting new ones.
    let mut existing_paths = Vec::new();
    if let Some(files) = header.get("files").and_then(|v| v.as_object()) {
        collect_entries(files, "", &mut existing_paths);
    }

    let mut indexed: Vec<(String, Option<u64>)> = Vec::with_capacity(existing_paths.len() + 2);
    for path in existing_paths {
        if let Some(entry) = lookup_entry(&mut header, &path) {
            let offset = entry
                .get("offset")
                .and_then(|v| v.as_str())
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0);
            indexed.push((path, Some(offset)));
        }
    }
    indexed.sort_by_key(|item| item.1.unwrap_or(u64::MAX));

    // Auto-insert dist/bg.gif and dist/local-wallpaper.cjs on fresh/stock app.asar archives.
    for synthetic in [BG_GIF_ENTRY, MODULE_CJS_ENTRY] {
        if !indexed.iter().any(|(p, _)| p == synthetic) {
            ensure_entry(&mut header, synthetic)?;
            indexed.push((synthetic.to_string(), None));
        }
    }

    // Read original payloads first so we can locate and hook dist/utils.js (or fallback dist/*.js).
    let mut raw_entries: Vec<(String, Vec<u8>, bool)> = Vec::with_capacity(indexed.len());
    for (path, old_offset) in &indexed {
        if path == BG_GIF_ENTRY {
            raw_entries.push((path.clone(), new_gif.to_vec(), true));
        } else if path == MODULE_CJS_ENTRY {
            raw_entries.push((path.clone(), module_cjs.to_vec(), true));
        } else {
            let entry = lookup_entry(&mut header, path)
                .ok_or_else(|| format!("Entry disappeared from ASAR header: {path}"))?;
            let start = data_start + old_offset.unwrap_or(0) as usize;
            let size = entry.get("size").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            if start + size > blob.len() {
                return Err(format!("Entry out of archive bounds: {path}"));
            }
            raw_entries.push((path.clone(), blob[start..start + size].to_vec(), false));
        }
    }

    // Ensure Electron main process calls require("./local-wallpaper.cjs").attach(hubContents).
    let mut hook_ready = false;
    if let Some((_, bytes, modified)) = raw_entries
        .iter_mut()
        .find(|(p, _, _)| p == HOOK_TARGET_ENTRY)
    {
        let text = String::from_utf8_lossy(bytes).into_owned();
        if let Ok(result) = inject_hook_into_js(&text) {
            if let Some(patched) = result {
                *bytes = patched.into_bytes();
                *modified = true;
            }
            hook_ready = true;
        }
    }

    // Fallback scan of top-level dist/*.js in case a future Antigravity release moves utils.js.
    if !hook_ready {
        for (path, bytes, modified) in &mut raw_entries {
            if !path.starts_with("dist/")
                || !path.ends_with(".js")
                || path.matches('/').count() != 1
            {
                continue;
            }
            let text = String::from_utf8_lossy(bytes).into_owned();
            if let Ok(result) = inject_hook_into_js(&text) {
                if let Some(patched) = result {
                    *bytes = patched.into_bytes();
                    *modified = true;
                }
                hook_ready = true;
                break;
            }
        }
    }

    if !hook_ready {
        return Err(
            "Could not locate Antigravity hub window registration anchor in app.asar (dist/utils.js). \
             This Antigravity version may require an updated hook."
                .into(),
        );
    }

    let mut chunks: Vec<Vec<u8>> = Vec::with_capacity(raw_entries.len());
    let mut offset: u64 = 0;

    for (path, data, modified) in raw_entries {
        let entry = lookup_entry(&mut header, &path)
            .ok_or_else(|| format!("Entry disappeared from ASAR header: {path}"))?;

        if modified {
            entry.insert("size".into(), Value::from(data.len() as u64));
            entry.insert("integrity".into(), integrity_object(&data));
        }

        entry.insert("offset".into(), Value::String(offset.to_string()));
        offset += data.len() as u64;
        chunks.push(data);
    }

    let json_bytes = serde_json::to_vec(&header).map_err(|e| e.to_string())?;
    let pad = (4 - json_bytes.len() % 4) % 4;
    let inner = (4 + json_bytes.len() + pad) as u64;

    let mut out: Vec<u8> = Vec::with_capacity((8 + inner + offset) as usize);
    out.extend_from_slice(&4u32.to_le_bytes());
    out.extend_from_slice(&((inner + 4) as u32).to_le_bytes());
    out.extend_from_slice(&(inner as u32).to_le_bytes());
    out.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(&json_bytes);
    out.extend(std::iter::repeat_n(0u8, pad));
    for chunk in chunks {
        out.extend_from_slice(&chunk);
    }

    let required_entries = min_entries.max(indexed.len());
    verify_asar_bytes(&out, new_gif, required_entries)?;
    Ok(out)
}

pub fn verify_asar_bytes(
    blob: &[u8],
    expected_gif: &[u8],
    min_entries: usize,
) -> Result<(), String> {
    if blob.len() < 20 {
        return Err("Verification failed: archive too small".into());
    }
    let (b, d) = parse_header_sizes(&blob[..16])?;
    let header_end = 16usize + d as usize;
    let data_start = (8 + b) as usize;
    if header_end > blob.len() || data_start > blob.len() {
        return Err("Verification failed: header out of bounds".into());
    }

    let header: Value = serde_json::from_slice(&blob[16..header_end])
        .map_err(|e| format!("Verification failed: invalid JSON header: {e}"))?;
    let mut header_copy = header.clone();

    let gif_entry = lookup_entry(&mut header_copy, BG_GIF_ENTRY)
        .ok_or("Verification failed: dist/bg.gif missing")?;
    let gif_offset = gif_entry
        .get("offset")
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse::<usize>().ok())
        .ok_or("Verification failed: invalid dist/bg.gif offset")?;
    let gif_size = gif_entry.get("size").and_then(|v| v.as_u64()).unwrap_or(0) as usize;

    if data_start + gif_offset + gif_size > blob.len()
        || &blob[data_start + gif_offset..data_start + gif_offset + gif_size] != expected_gif
    {
        return Err("Verification failed: dist/bg.gif payload mismatch".into());
    }

    if lookup_entry(&mut header_copy, MODULE_CJS_ENTRY).is_none() {
        return Err("Verification failed: dist/local-wallpaper.cjs missing".into());
    }

    let mut paths = Vec::new();
    if let Some(files) = header.get("files").and_then(|v| v.as_object()) {
        collect_entries(files, "", &mut paths);
    }

    let mut count = 0usize;
    for path in paths {
        let entry = lookup_entry(&mut header_copy, &path)
            .ok_or_else(|| format!("Verification failed: unresolved path {path}"))?;
        let offset = entry
            .get("offset")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<usize>().ok())
            .ok_or_else(|| format!("Verification failed: invalid offset for {path}"))?;
        let size = entry.get("size").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        if data_start + offset + size > blob.len() {
            return Err(format!("Verification failed: entry out of bounds: {path}"));
        }
        let integrity = entry
            .get("integrity")
            .and_then(|v| v.as_object())
            .ok_or_else(|| format!("Verification failed: missing integrity for {path}"))?;
        let expected = integrity
            .get("hash")
            .and_then(|v| v.as_str())
            .ok_or("Verification failed: missing integrity hash")?;
        let actual = sha256_hex(&blob[data_start + offset..data_start + offset + size]);
        if expected != actual {
            return Err(format!("Verification failed: SHA-256 mismatch for {path}"));
        }
        count += 1;
    }

    if count < min_entries {
        return Err(format!(
            "Verification failed: unexpectedly few entries ({count} < {min_entries})"
        ));
    }

    Ok(())
}

#[cfg(target_os = "linux")]
fn run_elevated_replace(asar: &Path, backup: &Path, staged: &Path) -> Result<(), String> {
    let status = std::process::Command::new("pkexec")
        .args([
            "sh",
            "-c",
            r#"set -e; cp -p "$1" "$2"; cp "$3" "$1.wallpaper.tmp"; chmod 644 "$1.wallpaper.tmp"; mv -f "$1.wallpaper.tmp" "$1""#,
            "_",
        ])
        .arg(asar)
        .arg(backup)
        .arg(staged)
        .status()
        .map_err(|e| {
            format!(
                "Failed to invoke pkexec for elevated app.asar write ({e}). \
                 Try running with sudo or check directory permissions."
            )
        })?;
    if !status.success() {
        return Err("Elevated app.asar update was cancelled or failed.".into());
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn escape_applescript_shell_arg(path: &Path) -> String {
    let raw = path.to_string_lossy();
    format!("'{}'", raw.replace('\'', "'\\''"))
}

#[cfg(target_os = "macos")]
fn run_elevated_replace(asar: &Path, backup: &Path, staged: &Path) -> Result<(), String> {
    let a = escape_applescript_shell_arg(asar);
    let b = escape_applescript_shell_arg(backup);
    let s = escape_applescript_shell_arg(staged);
    let cmd = format!(
        "cp -p {a} {b} && cp {s} {a}.wallpaper.tmp && chmod 644 {a}.wallpaper.tmp && mv -f {a}.wallpaper.tmp {a}"
    );
    let apple = format!(
        "do shell script \"{}\" with administrator privileges",
        cmd.replace('\\', "\\\\").replace('"', "\\\"")
    );
    let status = std::process::Command::new("osascript")
        .args(["-e", &apple])
        .status()
        .map_err(|e| format!("Failed to request macOS administrator privileges: {e}"))?;
    if !status.success() {
        return Err("Administrator authorization was cancelled or failed.".into());
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn resign_macos_bundle_if_needed(asar: &Path, reporter: &Reporter) {
    let Some(bundle) = crate::config::macos_app_bundle(asar) else {
        return;
    };
    reporter.info("Refreshing ad-hoc macOS code signature on Antigravity.app...");
    let ok = std::process::Command::new("codesign")
        .args(["--force", "--deep", "--sign", "-"])
        .arg(&bundle)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !ok {
        let escaped = escape_applescript_shell_arg(&bundle);
        let apple = format!(
            "do shell script \"codesign --force --deep --sign - {}\" with administrator privileges",
            escaped.replace('\\', "\\\\").replace('"', "\\\"")
        );
        let _ = std::process::Command::new("osascript")
            .args(["-e", &apple])
            .status();
    }
}

pub fn patch_asar_file(
    asar: &Path,
    new_gif: &[u8],
    module_cjs: &[u8],
    reporter: &Reporter,
) -> Result<PathBuf, String> {
    let blob = fs::read(asar).map_err(|e| format!("Failed to read app.asar: {e}"))?;
    let out = patch_asar_bytes(&blob, new_gif, module_cjs, MIN_PRODUCTION_ENTRIES)?;

    let parent = asar
        .parent()
        .ok_or("Invalid app.asar path (missing parent directory)")?;
    let existing_backups = list_backups(asar);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let backup_name = if existing_backups.is_empty() {
        format!("app.asar.original.{stamp}.bak")
    } else {
        format!("app.asar.user-wallpaper.{stamp}.bak")
    };
    let backup = parent.join(&backup_name);

    // Stage in user-writable work_dir first (safe even if parent requires elevation).
    fs::create_dir_all(work_dir()).map_err(|e| e.to_string())?;
    let user_staged = staged_asar_path();
    fs::write(&user_staged, &out).map_err(|e| format!("Failed to stage patched archive: {e}"))?;

    let direct_staged = parent.join("app.asar.wallpaper.pending");
    match fs::write(&direct_staged, &out) {
        Ok(()) => {
            fs::copy(asar, &backup).map_err(|e| format!("Failed to create backup: {e}"))?;
            reporter.info(format!("Backup saved: {backup_name}"));

            let mut replaced = false;
            for _ in 0..5 {
                match fs::rename(&direct_staged, asar) {
                    Ok(()) => {
                        replaced = true;
                        break;
                    }
                    Err(_) => thread::sleep(Duration::from_millis(700)),
                }
            }
            let _ = fs::remove_file(&user_staged);
            if !replaced {
                let _ = fs::remove_file(&direct_staged);
                let _ = fs::copy(&backup, asar);
                return Err(
                    "Could not replace app.asar (file is locked by another process).".into(),
                );
            }
        }
        Err(err) if err.kind() == ErrorKind::PermissionDenied => {
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            {
                reporter.info("Requesting administrator permission to update system app.asar...");
                let res = run_elevated_replace(asar, &backup, &user_staged);
                let _ = fs::remove_file(&user_staged);
                res?;
                reporter.info(format!("Backup saved: {backup_name}"));
            }
            #[cfg(target_os = "windows")]
            {
                let _ = fs::remove_file(&user_staged);
                return Err(format!(
                    "Permission denied writing to {}: {err}. Run as Administrator if installed under Program Files.",
                    asar.display()
                ));
            }
        }
        Err(err) => {
            let _ = fs::remove_file(&user_staged);
            return Err(format!("Failed to write staged archive: {err}"));
        }
    }

    #[cfg(target_os = "macos")]
    resign_macos_bundle_if_needed(asar, reporter);

    reporter.info("app.asar updated and verified.");
    Ok(backup)
}

pub fn restore_asar_from_backup(
    asar: &Path,
    backup: &Path,
    reporter: &Reporter,
) -> Result<(), String> {
    let _ = reporter;
    match fs::copy(backup, asar) {
        Ok(_) => {}
        Err(err) if err.kind() == ErrorKind::PermissionDenied => {
            #[cfg(target_os = "linux")]
            {
                reporter.info("Requesting administrator permission to restore system app.asar...");
                let status = std::process::Command::new("pkexec")
                    .args([
                        "sh",
                        "-c",
                        r#"set -e; cp -p "$1" "$2.restore.tmp"; mv -f "$2.restore.tmp" "$2""#,
                        "_",
                    ])
                    .arg(backup)
                    .arg(asar)
                    .status()
                    .map_err(|e| format!("Failed to invoke pkexec for restore: {e}"))?;
                if !status.success() {
                    return Err("Elevated restore was cancelled or failed.".into());
                }
            }
            #[cfg(target_os = "macos")]
            {
                reporter.info("Requesting administrator permission to restore app.asar...");
                let b = escape_applescript_shell_arg(backup);
                let a = escape_applescript_shell_arg(asar);
                let apple =
                    format!("do shell script \"cp -p {b} {a}\" with administrator privileges");
                let status = std::process::Command::new("osascript")
                    .args(["-e", &apple])
                    .status()
                    .map_err(|e| format!("Failed to request administrator privileges: {e}"))?;
                if !status.success() {
                    return Err("Administrator restore was cancelled or failed.".into());
                }
            }
            #[cfg(target_os = "windows")]
            {
                return Err(format!("Permission denied restoring app.asar: {err}"));
            }
        }
        Err(err) => return Err(format!("Failed to restore backup: {err}")),
    }

    #[cfg(target_os = "macos")]
    resign_macos_bundle_if_needed(asar, reporter);

    Ok(())
}

pub fn list_backups(asar: &Path) -> Vec<PathBuf> {
    let Some(parent) = asar.parent() else {
        return Vec::new();
    };
    let Ok(entries) = fs::read_dir(parent) else {
        return Vec::new();
    };
    let mut backups: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .map(|name| name.starts_with("app.asar.") && name.ends_with(".bak"))
                .unwrap_or(false)
        })
        .collect();
    backups.sort();
    backups
}

pub fn select_original_backup(asar: &Path) -> Option<PathBuf> {
    let backups = list_backups(asar);
    if let Some(exact) = backups
        .iter()
        .find(|p| p.file_name().and_then(|n| n.to_str()) == Some("app.asar.bak"))
    {
        return Some(exact.clone());
    }
    if let Some(orig) = backups.iter().find(|p| {
        p.file_name()
            .and_then(|n| n.to_str())
            .map(|n| n.starts_with("app.asar.original."))
            .unwrap_or(false)
    }) {
        return Some(orig.clone());
    }
    backups.into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_synthetic_asar(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut root_files = Map::new();
        let mut payloads = Vec::new();
        let mut offset = 0u64;

        for (rel_path, content) in files {
            let parts: Vec<&str> = rel_path.split('/').collect();
            let mut cursor = &mut root_files;
            for dir in &parts[..parts.len() - 1] {
                let next = cursor
                    .entry((*dir).to_string())
                    .or_insert_with(|| {
                        let mut dir_obj = Map::new();
                        dir_obj.insert("files".into(), Value::Object(Map::new()));
                        Value::Object(dir_obj)
                    })
                    .as_object_mut()
                    .unwrap()
                    .get_mut("files")
                    .unwrap()
                    .as_object_mut()
                    .unwrap();
                cursor = next;
            }

            let mut file_obj = Map::new();
            file_obj.insert("size".into(), Value::from(content.len() as u64));
            file_obj.insert("offset".into(), Value::String(offset.to_string()));
            file_obj.insert("integrity".into(), integrity_object(content));
            cursor.insert(parts[parts.len() - 1].to_string(), Value::Object(file_obj));

            offset += content.len() as u64;
            payloads.extend_from_slice(content);
        }

        let mut root = Map::new();
        root.insert("files".into(), Value::Object(root_files));
        let json_bytes = serde_json::to_vec(&Value::Object(root)).unwrap();
        let pad = (4 - json_bytes.len() % 4) % 4;
        let inner = (4 + json_bytes.len() + pad) as u64;

        let mut out = Vec::new();
        out.extend_from_slice(&4u32.to_le_bytes());
        out.extend_from_slice(&((inner + 4) as u32).to_le_bytes());
        out.extend_from_slice(&(inner as u32).to_le_bytes());
        out.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
        out.extend_from_slice(&json_bytes);
        out.extend(std::iter::repeat_n(0u8, pad));
        out.extend_from_slice(&payloads);
        out
    }

    const STOCK_UTILS_JS: &[u8] = b"function setup(win, hubContents) {\n    registerWindowWebContents(win, hubContents);\n    win.on('focus', notify);\n}\n";

    #[test]
    fn auto_installs_hook_and_files_into_fresh_stock_asar() {
        let untouched = b"console.log('keep me byte-for-byte');";
        let stock = build_synthetic_asar(&[
            ("dist/main.js", untouched),
            (HOOK_TARGET_ENTRY, STOCK_UTILS_JS),
        ]);

        let new_gif = b"GIF89aFRESH_INSTALL_WALLPAPER_DATA";
        let new_mod = b"\"use strict\"; module.exports = { attach() {} };";
        let patched = patch_asar_bytes(&stock, new_gif, new_mod, 4).expect("fresh patch succeeds");
        verify_asar_bytes(&patched, new_gif, 4).expect("verify succeeds");

        // Verify dist/utils.js received the hook exactly once.
        let (b, d) = parse_header_sizes(&patched[..16]).unwrap();
        let data_start = (8 + b) as usize;
        let mut header: Value = serde_json::from_slice(&patched[16..16 + d as usize]).unwrap();
        let utils_entry = lookup_entry(&mut header, HOOK_TARGET_ENTRY).unwrap();
        let off = utils_entry["offset"]
            .as_str()
            .unwrap()
            .parse::<usize>()
            .unwrap();
        let size = utils_entry["size"].as_u64().unwrap() as usize;
        let utils_text =
            std::str::from_utf8(&patched[data_start + off..data_start + off + size]).unwrap();
        assert_eq!(utils_text.matches(HOOK_INJECTION).count(), 1);

        // Re-patching a second time must be idempotent and keep hook count == 1.
        let second_gif = b"GIF89aSECOND_WALLPAPER";
        let repatched =
            patch_asar_bytes(&patched, second_gif, new_mod, 4).expect("repatch succeeds");
        verify_asar_bytes(&repatched, second_gif, 4).expect("second verify succeeds");
        let (b2, d2) = parse_header_sizes(&repatched[..16]).unwrap();
        let ds2 = (8 + b2) as usize;
        let mut h2: Value = serde_json::from_slice(&repatched[16..16 + d2 as usize]).unwrap();
        let u2 = lookup_entry(&mut h2, HOOK_TARGET_ENTRY).unwrap();
        let off2 = u2["offset"].as_str().unwrap().parse::<usize>().unwrap();
        let sz2 = u2["size"].as_u64().unwrap() as usize;
        let t2 = std::str::from_utf8(&repatched[ds2 + off2..ds2 + off2 + sz2]).unwrap();
        assert_eq!(t2.matches(HOOK_INJECTION).count(), 1);
    }

    #[test]
    fn patch_rejects_archive_without_hook_anchor() {
        let archive = build_synthetic_asar(&[("dist/main.js", b"hello")]);
        let err = patch_asar_bytes(&archive, b"GIF89a", b"cjs", 1).unwrap_err();
        assert!(err.contains("anchor"));
    }

    #[test]
    fn verify_detects_corrupted_payload() {
        let archive = build_synthetic_asar(&[
            ("dist/main.js", b"hello"),
            (HOOK_TARGET_ENTRY, STOCK_UTILS_JS),
        ]);
        let mut tampered = patch_asar_bytes(&archive, b"GIF89a9999", b"cjs2", 4).unwrap();
        let (b, _) = parse_header_sizes(&tampered[..16]).unwrap();
        let data_start = (8 + b) as usize;
        tampered[data_start] ^= 0xFF;

        let err = verify_asar_bytes(&tampered, b"GIF89a9999", 4).unwrap_err();
        assert!(err.contains("SHA-256 mismatch"));
    }

    #[test]
    fn inspect_asar_distinguishes_stock_and_hooked_archives() {
        let stock = build_synthetic_asar(&[
            ("dist/main.js", b"hello"),
            (HOOK_TARGET_ENTRY, STOCK_UTILS_JS),
        ]);
        let tmp = std::env::temp_dir().join("agy-wallpaper-inspect-stock.asar");
        fs::write(&tmp, &stock).unwrap();

        let stock_info = inspect_asar(&tmp);
        assert!(stock_info.exists);
        assert!(stock_info.valid);
        assert!(!stock_info.hook_installed);
        assert!(stock_info.can_auto_hook);

        let patched = patch_asar_bytes(&stock, b"GIF89a", b"cjs", 4).unwrap();
        fs::write(&tmp, &patched).unwrap();
        let hooked_info = inspect_asar(&tmp);
        let _ = fs::remove_file(&tmp);

        assert!(hooked_info.hook_installed);
        assert!(hooked_info.can_auto_hook);
        assert!(hooked_info.missing_entries.is_empty());
    }
}
