use crate::config::{work_dir, Phase, Reporter};
use crate::wallpaper::find_ffmpeg;
use serde::Deserialize;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Debug, Clone)]
pub struct WeProject {
    pub dir: PathBuf,
    pub title: String,
    pub kind: String,
    pub file: Option<String>,
    pub preview: Option<String>,
    pub workshop_id: Option<String>,
}

#[derive(Debug, Clone)]
pub struct WeImportOutcome {
    pub media_path: PathBuf,
    pub display_name: String,
    pub source_note: String,
}

#[derive(Debug, Deserialize)]
struct RawProjectJson {
    #[serde(default)]
    title: Option<String>,
    #[serde(rename = "type", default)]
    kind: Option<String>,
    #[serde(default)]
    file: Option<String>,
    #[serde(default)]
    preview: Option<String>,
    #[serde(default)]
    workshopid: Option<serde_json::Value>,
}

/// Returns `Some(WeProject)` if `path` is a Wallpaper Engine folder, `project.json`, or `scene.pkg`.
pub fn detect_project(path: &Path) -> Option<WeProject> {
    let dir = if path.is_dir() {
        path.to_path_buf()
    } else if path.is_file() {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        if name == "project.json" || name == "scene.pkg" {
            path.parent()?.to_path_buf()
        } else {
            return None;
        }
    } else {
        return None;
    };

    let proj_json = dir.join("project.json");
    let scene_pkg = dir.join("scene.pkg");
    if !proj_json.is_file() && !scene_pkg.is_file() {
        return None;
    }

    let raw: Option<RawProjectJson> = proj_json
        .is_file()
        .then(|| fs::read_to_string(&proj_json).ok())
        .flatten()
        .and_then(|txt| serde_json::from_str(&txt).ok());

    let folder_name = dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("wallpaper-engine")
        .to_string();

    let (title, kind, file, preview, workshop_id) = match raw {
        Some(r) => {
            let wid = r.workshopid.map(|v| match v {
                serde_json::Value::String(s) => s,
                serde_json::Value::Number(n) => n.to_string(),
                _ => folder_name.clone(),
            });
            (
                r.title
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| folder_name.clone()),
                r.kind
                    .unwrap_or_else(|| {
                        if scene_pkg.is_file() {
                            "scene".into()
                        } else {
                            "video".into()
                        }
                    })
                    .to_ascii_lowercase(),
                r.file.filter(|s| !s.trim().is_empty()),
                r.preview.filter(|s| !s.trim().is_empty()),
                wid,
            )
        }
        None => (
            folder_name.clone(),
            "scene".into(),
            Some("scene.json".into()),
            None,
            Some(folder_name),
        ),
    };

    Some(WeProject {
        dir,
        title,
        kind,
        file,
        preview,
        workshop_id,
    })
}

/// Discovers Steam library paths (`steamapps`) to locate the Wallpaper Engine Workshop folder.
fn steamapps_candidates() -> Vec<PathBuf> {
    let mut dirs = Vec::new();

    #[cfg(target_os = "windows")]
    {
        for base in [
            r"C:\Program Files (x86)\Steam\steamapps",
            r"C:\Program Files\Steam\steamapps",
            r"C:\SteamLibrary\steamapps",
            r"D:\SteamLibrary\steamapps",
            r"D:\Steam\steamapps",
            r"E:\SteamLibrary\steamapps",
            r"E:\Steam\steamapps",
            r"F:\SteamLibrary\steamapps",
            r"G:\SteamLibrary\steamapps",
        ] {
            let p = PathBuf::from(base);
            if p.is_dir() && !dirs.contains(&p) {
                dirs.push(p);
            }
        }

        let vdf_paths = [
            PathBuf::from(r"C:\Program Files (x86)\Steam\steamapps\libraryfolders.vdf"),
            PathBuf::from(r"C:\Program Files\Steam\steamapps\libraryfolders.vdf"),
        ];
        for vdf in vdf_paths {
            if let Ok(text) = fs::read_to_string(&vdf) {
                for lib in parse_steam_vdf_paths(&text) {
                    let sa = lib.join("steamapps");
                    if sa.is_dir() && !dirs.contains(&sa) {
                        dirs.push(sa);
                    }
                }
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        let home = crate::config::home_dir();
        for rel in [
            ".local/share/Steam/steamapps",
            ".steam/steam/steamapps",
            ".var/app/com.valvesoftware.Steam/.local/share/Steam/steamapps",
        ] {
            let p = home.join(rel);
            if p.is_dir() && !dirs.contains(&p) {
                dirs.push(p);
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        let p = crate::config::home_dir().join("Library/Application Support/Steam/steamapps");
        if p.is_dir() && !dirs.contains(&p) {
            dirs.push(p);
        }
    }

    dirs
}

#[cfg(target_os = "windows")]
fn parse_steam_vdf_paths(text: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("\"path\"") {
            if let Some(start) = rest.find('"') {
                let tail = &rest[start + 1..];
                if let Some(end) = tail.find('"') {
                    let raw = tail[..end].replace("\\\\", "\\");
                    if !raw.is_empty() {
                        out.push(PathBuf::from(raw));
                    }
                }
            }
        }
    }
    out
}

pub fn find_workshop_dir() -> Option<PathBuf> {
    for sa in steamapps_candidates() {
        let workshop = sa.join("workshop").join("content").join("431960");
        if workshop.is_dir() {
            return Some(workshop);
        }
    }
    None
}

/// Imports a Wallpaper Engine project cleanly without any screen recording:
/// - `video` / direct media projects load the original video/GIF/image untouched;
/// - `scene` projects directly unpack the full-resolution `.tex` / embedded media from `scene.pkg`.
pub fn import_project(project: &WeProject, reporter: &Reporter) -> Result<WeImportOutcome, String> {
    reporter.phase(
        Phase::Preparing,
        format!("Importing Wallpaper Engine: {}", project.title),
    );
    reporter.info(format!(
        "Detected Wallpaper Engine project \"{}\" (type: {}).",
        project.title, project.kind
    ));

    // 1. Video or direct media project — original file untouched.
    if let Some(direct) = resolve_direct_media(project) {
        reporter.success(format!(
            "Loaded Wallpaper Engine media: {}",
            direct
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default()
        ));
        return Ok(WeImportOutcome {
            media_path: direct,
            display_name: project.title.clone(),
            source_note: format!("Wallpaper Engine ({})", project.kind),
        });
    }

    // 2. Scene project — direct lossless extraction from scene.pkg (no screen capture, zero noise).
    reporter.info("Extracting full-resolution asset directly from scene.pkg...");
    let extracted = extract_scene_asset(project, reporter)?;
    reporter.success(format!(
        "Extracted original asset from Wallpaper Engine scene \"{}\".",
        project.title
    ));
    Ok(WeImportOutcome {
        media_path: extracted,
        display_name: project.title.clone(),
        source_note: "Wallpaper Engine · Direct extract".into(),
    })
}

fn resolve_direct_media(project: &WeProject) -> Option<PathBuf> {
    let media_exts = [
        "mp4", "webm", "mkv", "mov", "avi", "gif", "png", "jpg", "jpeg", "webp", "bmp",
    ];

    if let Some(rel) = &project.file {
        let candidate = project.dir.join(rel);
        if candidate.is_file() {
            let ext = candidate
                .extension()
                .and_then(|e| e.to_str())
                .map(|s| s.to_ascii_lowercase())
                .unwrap_or_default();
            if media_exts.contains(&ext.as_str()) {
                return Some(candidate);
            }
        }
    }

    if project.kind == "video" {
        if let Ok(entries) = fs::read_dir(&project.dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if !p.is_file() {
                    continue;
                }
                let ext = p
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|s| s.to_ascii_lowercase())
                    .unwrap_or_default();
                if matches!(ext.as_str(), "mp4" | "webm" | "mkv" | "mov" | "avi" | "gif") {
                    return Some(p);
                }
            }
        }
    }

    None
}

/* =========================================================================
Pure-Rust Wallpaper Engine `scene.pkg` + `.tex` Direct Asset Extractor
Supports: RGBA8888 (fmt 0), DXT5/BC3 (fmt 4), DXT1/BC1 (fmt 7),
          plus embedded PNG / JPEG / WebP / GIF / MP4 inside TEXB0003/0004.
========================================================================= */

#[derive(Debug)]
struct PkgEntry {
    name: String,
    offset: u64,
    size: u64,
}

fn read_u32_le(r: &mut impl Read) -> Result<u32, String> {
    let mut b = [0u8; 4];
    r.read_exact(&mut b).map_err(|e| e.to_string())?;
    Ok(u32::from_le_bytes(b))
}

fn read_pkg_index(file: &mut File) -> Result<(u64, Vec<PkgEntry>), String> {
    let ver_len = read_u32_le(file)? as usize;
    if ver_len == 0 || ver_len > 64 {
        return Err("Invalid PKG header version length".into());
    }
    let mut ver_buf = vec![0u8; ver_len];
    file.read_exact(&mut ver_buf).map_err(|e| e.to_string())?;
    let ver = String::from_utf8_lossy(&ver_buf);
    if !ver.starts_with("PKGV") {
        return Err(format!("Unsupported PKG header: {ver}"));
    }

    let count = read_u32_le(file)? as usize;
    if count > 20_000 {
        return Err("PKG entry count exceeds safe limit".into());
    }

    let mut entries = Vec::with_capacity(count);
    for _ in 0..count {
        let name_len = read_u32_le(file)? as usize;
        if name_len == 0 || name_len > 1024 {
            return Err("Invalid PKG entry name length".into());
        }
        let mut name_buf = vec![0u8; name_len];
        file.read_exact(&mut name_buf).map_err(|e| e.to_string())?;
        let name = String::from_utf8_lossy(&name_buf).into_owned();
        let offset = read_u32_le(file)? as u64;
        let size = read_u32_le(file)? as u64;
        entries.push(PkgEntry { name, offset, size });
    }
    let data_start = file.stream_position().map_err(|e| e.to_string())?;
    Ok((data_start, entries))
}

/// Pure-Rust LZ4 block decompressor (used by Wallpaper Engine `.tex` mipmaps).
pub fn lz4_decompress_block(src: &[u8], expected_len: usize) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(expected_len);
    let mut i = 0usize;

    while i < src.len() {
        let token = src[i];
        i += 1;

        let mut lit_len = (token >> 4) as usize;
        if lit_len == 15 {
            loop {
                if i >= src.len() {
                    return Err("Truncated LZ4 literal length".into());
                }
                let extra = src[i] as usize;
                i += 1;
                lit_len += extra;
                if extra != 255 {
                    break;
                }
            }
        }
        if i + lit_len > src.len() {
            return Err("Truncated LZ4 literal payload".into());
        }
        out.extend_from_slice(&src[i..i + lit_len]);
        i += lit_len;

        if i >= src.len() {
            break;
        }
        if i + 2 > src.len() {
            return Err("Truncated LZ4 match offset".into());
        }
        let offset = u16::from_le_bytes([src[i], src[i + 1]]) as usize;
        i += 2;
        if offset == 0 || offset > out.len() {
            return Err("Invalid LZ4 match offset".into());
        }

        let mut match_len = (token & 0x0F) as usize + 4;
        if (token & 0x0F) == 15 {
            loop {
                if i >= src.len() {
                    return Err("Truncated LZ4 match length".into());
                }
                let extra = src[i] as usize;
                i += 1;
                match_len += extra;
                if extra != 255 {
                    break;
                }
            }
        }

        let start = out.len() - offset;
        for k in 0..match_len {
            let byte = out[start + k];
            out.push(byte);
        }
    }

    Ok(out)
}

fn unpack_rgb565(c: u16) -> [u8; 3] {
    let r = (((c >> 11) & 0x1F) as u32 * 255 / 31) as u8;
    let g = (((c >> 5) & 0x3F) as u32 * 255 / 63) as u8;
    let b = ((c & 0x1F) as u32 * 255 / 31) as u8;
    [r, g, b]
}

fn decode_dxt_color_block(block: &[u8], four_color_mode: bool) -> [[u8; 4]; 16] {
    let c0 = u16::from_le_bytes([block[0], block[1]]);
    let c1 = u16::from_le_bytes([block[2], block[3]]);
    let rgb0 = unpack_rgb565(c0);
    let rgb1 = unpack_rgb565(c1);

    let mut palette = [[0u8; 4]; 4];
    palette[0] = [rgb0[0], rgb0[1], rgb0[2], 255];
    palette[1] = [rgb1[0], rgb1[1], rgb1[2], 255];
    if four_color_mode || c0 > c1 {
        palette[2] = [
            ((2 * rgb0[0] as u16 + rgb1[0] as u16) / 3) as u8,
            ((2 * rgb0[1] as u16 + rgb1[1] as u16) / 3) as u8,
            ((2 * rgb0[2] as u16 + rgb1[2] as u16) / 3) as u8,
            255,
        ];
        palette[3] = [
            ((rgb0[0] as u16 + 2 * rgb1[0] as u16) / 3) as u8,
            ((rgb0[1] as u16 + 2 * rgb1[1] as u16) / 3) as u8,
            ((rgb0[2] as u16 + 2 * rgb1[2] as u16) / 3) as u8,
            255,
        ];
    } else {
        palette[2] = [
            ((rgb0[0] as u16 + rgb1[0] as u16) / 2) as u8,
            ((rgb0[1] as u16 + rgb1[1] as u16) / 2) as u8,
            ((rgb0[2] as u16 + rgb1[2] as u16) / 2) as u8,
            255,
        ];
        palette[3] = [0, 0, 0, 0];
    }

    let bits = u32::from_le_bytes([block[4], block[5], block[6], block[7]]);
    let mut pixels = [[0u8; 4]; 16];
    for (i, px) in pixels.iter_mut().enumerate() {
        let idx = ((bits >> (i * 2)) & 0x03) as usize;
        *px = palette[idx];
    }
    pixels
}

fn decode_dxt(src: &[u8], width: u32, height: u32, is_dxt5: bool) -> Result<Vec<u8>, String> {
    let bw = (width as usize).div_ceil(4);
    let bh = (height as usize).div_ceil(4);
    let block_size = if is_dxt5 { 16 } else { 8 };
    if src.len() < bw * bh * block_size {
        return Err("DXT texture buffer truncated".into());
    }

    let mut rgba = vec![0u8; (width as usize) * (height as usize) * 4];
    for by in 0..bh {
        for bx in 0..bw {
            let off = (by * bw + bx) * block_size;
            let color_slice = if is_dxt5 {
                &src[off + 8..off + 16]
            } else {
                &src[off..off + 8]
            };
            let pixels = decode_dxt_color_block(color_slice, is_dxt5);

            for py in 0..4 {
                let y = by * 4 + py;
                if y >= height as usize {
                    continue;
                }
                for px in 0..4 {
                    let x = bx * 4 + px;
                    if x >= width as usize {
                        continue;
                    }
                    let dst = (y * width as usize + x) * 4;
                    rgba[dst..dst + 4].copy_from_slice(&pixels[py * 4 + px]);
                }
            }
        }
    }
    Ok(rgba)
}

enum DecodedTex {
    Encoded {
        ext: &'static str,
        bytes: Vec<u8>,
    },
    RawRgba {
        tex_w: u32,
        img_w: u32,
        img_h: u32,
        rgba: Vec<u8>,
    },
}

fn read_nul_tag(data: &[u8], pos: &mut usize) -> Result<String, String> {
    let start = *pos;
    while *pos < data.len() && data[*pos] != 0 {
        *pos += 1;
    }
    if *pos >= data.len() {
        return Err("Unterminated TEX tag".into());
    }
    let tag = String::from_utf8_lossy(&data[start..*pos]).into_owned();
    *pos += 1;
    Ok(tag)
}

fn read_u32_slice(data: &[u8], pos: &mut usize) -> Result<u32, String> {
    if *pos + 4 > data.len() {
        return Err("Unexpected EOF in TEX header".into());
    }
    let val = u32::from_le_bytes([data[*pos], data[*pos + 1], data[*pos + 2], data[*pos + 3]]);
    *pos += 4;
    Ok(val)
}

fn decode_tex_primary(data: &[u8]) -> Result<DecodedTex, String> {
    let mut pos = 0usize;
    let magic1 = read_nul_tag(data, &mut pos)?;
    if !magic1.starts_with("TEXV") {
        return Err(format!("Invalid TEX magic: {magic1}"));
    }
    let magic2 = read_nul_tag(data, &mut pos)?;
    if !magic2.starts_with("TEXI") {
        return Err(format!("Invalid TEXI header: {magic2}"));
    }

    let format = read_u32_slice(data, &mut pos)?;
    let _flags = read_u32_slice(data, &mut pos)?;
    let tex_w = read_u32_slice(data, &mut pos)?;
    let tex_h = read_u32_slice(data, &mut pos)?;
    let img_w = read_u32_slice(data, &mut pos)?;
    let img_h = read_u32_slice(data, &mut pos)?;
    let _unk = read_u32_slice(data, &mut pos)?;

    let magic3 = read_nul_tag(data, &mut pos)?;
    if !magic3.starts_with("TEXB") {
        return Err(format!("Invalid TEXB header: {magic3}"));
    }

    let _image_count = read_u32_slice(data, &mut pos)?;
    let mut free_image_format: i32 = -1;
    if magic3 == "TEXB0003" || magic3 == "TEXB0004" {
        free_image_format = read_u32_slice(data, &mut pos)? as i32;
        if magic3 == "TEXB0004" {
            let _is_video_mp4 = read_u32_slice(data, &mut pos)?;
        }
    }

    let _mipmap_count = read_u32_slice(data, &mut pos)?;
    let mip_w = read_u32_slice(data, &mut pos)?;
    let mip_h = read_u32_slice(data, &mut pos)?;

    let (is_lz4, decompressed_len) = if magic3 == "TEXB0001" {
        (false, 0usize)
    } else {
        let lz4 = read_u32_slice(data, &mut pos)? != 0;
        let dec_len = read_u32_slice(data, &mut pos)? as usize;
        (lz4, dec_len)
    };

    let byte_count = read_u32_slice(data, &mut pos)? as usize;
    if pos + byte_count > data.len() {
        return Err("TEX mipmap payload truncated".into());
    }
    let payload = &data[pos..pos + byte_count];
    let decoded = if is_lz4 {
        lz4_decompress_block(payload, decompressed_len)?
    } else {
        payload.to_vec()
    };

    // Embedded PNG/JPEG/WebP/GIF/MP4 containers (TEXB0003 / TEXB0004).
    if decoded.len() >= 8 && &decoded[..8] == b"\x89PNG\r\n\x1a\n" {
        return Ok(DecodedTex::Encoded {
            ext: "png",
            bytes: decoded,
        });
    }
    if decoded.len() >= 3 && &decoded[..3] == b"\xff\xd8\xff" {
        return Ok(DecodedTex::Encoded {
            ext: "jpg",
            bytes: decoded,
        });
    }
    if decoded.len() >= 12 && &decoded[..4] == b"RIFF" && &decoded[8..12] == b"WEBP" {
        return Ok(DecodedTex::Encoded {
            ext: "webp",
            bytes: decoded,
        });
    }
    if decoded.len() >= 6 && (&decoded[..6] == b"GIF89a" || &decoded[..6] == b"GIF87a") {
        return Ok(DecodedTex::Encoded {
            ext: "gif",
            bytes: decoded,
        });
    }
    if free_image_format == 35 || (decoded.len() >= 12 && &decoded[4..8] == b"ftyp") {
        return Ok(DecodedTex::Encoded {
            ext: "mp4",
            bytes: decoded,
        });
    }

    if mip_w > 0 && mip_h > 0 {
        let crop_w = img_w.min(mip_w).max(1);
        let crop_h = img_h.min(mip_h).max(1);
        match format {
            // RGBA8888
            0 => {
                let expected = (mip_w as usize)
                    .saturating_mul(mip_h as usize)
                    .saturating_mul(4);
                if decoded.len() >= expected {
                    return Ok(DecodedTex::RawRgba {
                        tex_w: mip_w,
                        img_w: crop_w,
                        img_h: crop_h,
                        rgba: decoded,
                    });
                }
            }
            // DXT5 (BC3)
            4 => {
                let rgba = decode_dxt(&decoded, mip_w, mip_h, true)?;
                return Ok(DecodedTex::RawRgba {
                    tex_w: mip_w,
                    img_w: crop_w,
                    img_h: crop_h,
                    rgba,
                });
            }
            // DXT1 (BC1)
            7 => {
                let rgba = decode_dxt(&decoded, mip_w, mip_h, false)?;
                return Ok(DecodedTex::RawRgba {
                    tex_w: mip_w,
                    img_w: crop_w,
                    img_h: crop_h,
                    rgba,
                });
            }
            _ => {}
        }
    }

    Err(format!(
        "Unsupported TEX pixel format ({format}, {magic3}, {tex_w}x{tex_h})"
    ))
}

fn write_cropped_bmp(
    path: &Path,
    tex_w: u32,
    img_w: u32,
    img_h: u32,
    rgba: &[u8],
) -> Result<(), String> {
    let row_stride = ((img_w * 3) + 3) & !3;
    let pixel_bytes = row_stride * img_h;
    let file_size = 54 + pixel_bytes;

    let mut bmp = Vec::with_capacity(file_size as usize);
    bmp.extend_from_slice(b"BM");
    bmp.extend_from_slice(&file_size.to_le_bytes());
    bmp.extend_from_slice(&0u32.to_le_bytes());
    bmp.extend_from_slice(&54u32.to_le_bytes());
    bmp.extend_from_slice(&40u32.to_le_bytes());
    bmp.extend_from_slice(&(img_w as i32).to_le_bytes());
    bmp.extend_from_slice(&(-(img_h as i32)).to_le_bytes());
    bmp.extend_from_slice(&1u16.to_le_bytes());
    bmp.extend_from_slice(&24u16.to_le_bytes());
    bmp.extend_from_slice(&0u32.to_le_bytes());
    bmp.extend_from_slice(&pixel_bytes.to_le_bytes());
    bmp.extend_from_slice(&2835u32.to_le_bytes());
    bmp.extend_from_slice(&2835u32.to_le_bytes());
    bmp.extend_from_slice(&0u32.to_le_bytes());
    bmp.extend_from_slice(&0u32.to_le_bytes());

    let pad = (row_stride - img_w * 3) as usize;
    for y in 0..img_h {
        let src_row = (y as usize) * (tex_w as usize) * 4;
        for x in 0..img_w {
            let px = src_row + (x as usize) * 4;
            bmp.push(rgba[px + 2]);
            bmp.push(rgba[px + 1]);
            bmp.push(rgba[px]);
        }
        bmp.extend(std::iter::repeat_n(0u8, pad));
    }

    fs::write(path, bmp).map_err(|e| format!("Failed to write extracted BMP: {e}"))
}

fn extract_scene_asset(project: &WeProject, reporter: &Reporter) -> Result<PathBuf, String> {
    fs::create_dir_all(work_dir()).map_err(|e| e.to_string())?;
    let id = project.workshop_id.as_deref().unwrap_or("scene");
    let safe_id: String = id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    let stem = if safe_id.is_empty() {
        "scene"
    } else {
        &safe_id
    };

    let pkg_path = project.dir.join("scene.pkg");
    if pkg_path.is_file() {
        if let Ok(mut file) = File::open(&pkg_path) {
            if let Ok((data_start, mut entries)) = read_pkg_index(&mut file) {
                entries.retain(|e| {
                    let lower = e.name.to_ascii_lowercase();
                    lower.ends_with(".tex")
                        && !lower.contains("mask")
                        && !lower.contains("particle")
                        && !lower.contains("lightshaft")
                        && !lower.contains("effect")
                });
                entries.sort_by_key(|e| std::cmp::Reverse(e.size));

                for entry in entries.into_iter().take(6) {
                    if entry.size > 64 * 1024 * 1024 {
                        continue;
                    }
                    let mut buf = vec![0u8; entry.size as usize];
                    if file
                        .seek(SeekFrom::Start(data_start + entry.offset))
                        .is_ok()
                        && file.read_exact(&mut buf).is_ok()
                    {
                        match decode_tex_primary(&buf) {
                            Ok(DecodedTex::Encoded { ext, bytes }) => {
                                let out = work_dir().join(format!("we-art-{stem}.{ext}"));
                                fs::write(&out, bytes)
                                    .map_err(|e| format!("Failed to save extracted asset: {e}"))?;
                                reporter.info(format!(
                                    "Extracted embedded {} from {}.",
                                    ext.to_ascii_uppercase(),
                                    entry.name
                                ));
                                return Ok(out);
                            }
                            Ok(DecodedTex::RawRgba {
                                tex_w,
                                img_w,
                                img_h,
                                rgba,
                            }) => {
                                if let Some(ffmpeg) = find_ffmpeg() {
                                    let out_png = work_dir().join(format!("we-art-{stem}.png"));
                                    let tmp_bmp = work_dir().join(format!("we-art-{stem}.tmp.bmp"));
                                    if write_cropped_bmp(&tmp_bmp, tex_w, img_w, img_h, &rgba)
                                        .is_ok()
                                    {
                                        let mut cmd = Command::new(&ffmpeg);
                                        cmd.args(["-y", "-v", "error", "-i"])
                                            .arg(&tmp_bmp)
                                            .arg(&out_png)
                                            .stdout(Stdio::null())
                                            .stderr(Stdio::null());
                                        #[cfg(windows)]
                                        {
                                            use std::os::windows::process::CommandExt;
                                            cmd.creation_flags(0x0800_0000);
                                        }
                                        let ok = cmd.status().map(|s| s.success()).unwrap_or(false);
                                        let _ = fs::remove_file(&tmp_bmp);
                                        if ok && out_png.is_file() {
                                            reporter.info(format!(
                                                "Decoded {} ({}×{}) to lossless PNG.",
                                                entry.name, img_w, img_h
                                            ));
                                            return Ok(out_png);
                                        }
                                    }
                                }
                                let out_bmp = work_dir().join(format!("we-art-{stem}.bmp"));
                                write_cropped_bmp(&out_bmp, tex_w, img_w, img_h, &rgba)?;
                                reporter.info(format!(
                                    "Decoded {} ({}×{}) to lossless BMP.",
                                    entry.name, img_w, img_h
                                ));
                                return Ok(out_bmp);
                            }
                            Err(_) => continue,
                        }
                    }
                }
            }
        }
    }

    let mut preview_candidates = Vec::new();
    if let Some(p) = &project.preview {
        preview_candidates.push(project.dir.join(p));
    }
    preview_candidates.push(project.dir.join("preview.gif"));
    preview_candidates.push(project.dir.join("preview.jpg"));
    preview_candidates.push(project.dir.join("preview.png"));

    for candidate in preview_candidates {
        if candidate.is_file() {
            return Ok(candidate);
        }
    }

    Err("Could not extract artwork or video from Wallpaper Engine folder.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lz4_decompresses_literals_and_overlapping_matches() {
        let compressed = [0x40u8, b'A', b'B', b'C', b'D', 0x02, 0x00];
        let out = lz4_decompress_block(&compressed, 8).unwrap();
        assert_eq!(out, b"ABCDCDCD");

        let rle = [0x15u8, b'X', 0x01, 0x00];
        let out_rle = lz4_decompress_block(&rle, 10).unwrap();
        assert_eq!(out_rle, b"XXXXXXXXXX");
    }

    #[test]
    fn detects_video_and_scene_projects() {
        let dir = std::env::temp_dir().join("agy-we-detect-test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("project.json"),
            r#"{"title":"Demo Loop","type":"video","file":"loop.mp4","workshopid":"12345"}"#,
        )
        .unwrap();
        fs::write(dir.join("loop.mp4"), b"dummy").unwrap();

        let detected = detect_project(&dir).expect("should detect folder");
        assert_eq!(detected.title, "Demo Loop");
        assert_eq!(detected.kind, "video");
        assert_eq!(
            resolve_direct_media(&detected).unwrap(),
            dir.join("loop.mp4")
        );

        let by_json = detect_project(&dir.join("project.json")).expect("should detect json");
        assert_eq!(by_json.workshop_id.as_deref(), Some("12345"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn decodes_synthetic_lz4_rgba_tex() {
        let rgba = [
            255, 0, 0, 255, 0, 255, 0, 255, // row 0
            0, 0, 255, 255, 255, 255, 255, 255, // row 1
        ];
        let mut lz4 = vec![0xF0u8, 1u8];
        lz4.extend_from_slice(&rgba);

        let mut tex = Vec::new();
        tex.extend_from_slice(b"TEXV0005\0TEXI0001\0");
        for v in [0u32, 0, 2, 2, 2, 2, 0] {
            tex.extend_from_slice(&v.to_le_bytes());
        }
        tex.extend_from_slice(b"TEXB0002\0");
        for v in [1u32, 1, 2, 2, 1, 16, lz4.len() as u32] {
            tex.extend_from_slice(&v.to_le_bytes());
        }
        tex.extend_from_slice(&lz4);

        match decode_tex_primary(&tex).expect("should decode RGBA tex") {
            DecodedTex::RawRgba {
                tex_w,
                img_w,
                img_h,
                rgba: decoded,
            } => {
                assert_eq!((tex_w, img_w, img_h), (2, 2, 2));
                assert_eq!(decoded, rgba);
            }
            _ => panic!("expected RawRgba"),
        }
    }

    #[test]
    fn decodes_dxt1_solid_color_block() {
        // Pure red in RGB565 = 0xF800; all 16 pixels select index 0.
        let block = [0x00u8, 0xF8, 0x00, 0x00, 0, 0, 0, 0];
        let rgba = decode_dxt(&block, 4, 4, false).unwrap();
        assert_eq!(rgba.len(), 64);
        assert_eq!(&rgba[0..4], &[255, 0, 0, 255]);
    }
}
