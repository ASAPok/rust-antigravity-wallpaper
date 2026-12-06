# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.4.0] - 2026-12-07

### Added
- **Wallpaper Engine (direct extraction, zero screen capture) & 24-bit Animated WebP**: drag-and-drop or browse Steam Workshop `431960` folders, `project.json`, `scene.pkg`, or static `.png`/`.jpg`/`.webp`/`.bmp` images. Loads `video` projects untouched, extracts full-resolution `scene.pkg` textures (`RGBA8888`, `DXT1`, `DXT5`, LZ4, embedded PNG/JPEG/WebP/MP4) directly in pure Rust with zero screen recording, and encodes video wallpapers to crisp 24-bit Animated WebP (`1280 px`, `20 fps`, zero GIF dithering noise).
- **Full automatic first-time hook installation**: `src/asar.rs` now inserts `dist/bg.gif` and `dist/local-wallpaper.cjs` into stock/updated `app.asar` archives and idempotently injects `require("./local-wallpaper.cjs").attach(hubContents);` into `dist/utils.js`.
- **Automatic FFmpeg installation**: auto-installs FFmpeg via `winget`/`choco`/`scoop` (Windows), `brew` (macOS), or `pkexec apt-get`/`dnf`/`pacman`/`zypper` (Linux) on video install, via the UI top-bar button, or via `--install-deps`.
- **Full cross-platform support (Windows, Linux, macOS)**:
  - Native WebView shell across Edge WebView2 (Windows), WKWebView (macOS), and WebKitGTK with Wayland + X11 support (Linux).
  - Cross-platform `app.asar` auto-detection, process stop/restart, file manager integration, and `custom_asar_path` manual locator (**Locate app.asar** / `--asar`).
  - Automatic privilege elevation via `pkexec` (Linux `.deb`/system installs) and `osascript` + ad-hoc `codesign` bundle refresh on macOS.
  - Cross-platform runtime paths in `assets/antigravity-wallpaper.cjs`.
- **Expanded Antigravity UI transparency**: transparent split-pane conversation panel alongside the embedded browser, user message bubbles, `+ New Conversation` / sidebar dark buttons, command output / `<pre>` blocks + dark top/bottom fade gradients, and `Preview | Raw` segmented switches.
- **Multi-OS GitHub Actions CI & Release workflows**: builds and publishes Windows `.exe`, Ubuntu/Debian `.deb` (declaring `libwebkit2gtk-4.1-0`, `libgtk-3-0`, `ffmpeg` dependencies), Linux `.tar.gz`, macOS arm64 + x64 `.dmg`, and `SHA256SUMS.txt`.
- One-command Linux/macOS dependency and source installer script (`scripts/install.sh`).

## [0.3.0] - 2026-12-07

### Added
- Native HTML interface with live Antigravity workspace preview, real-time dimming/fit controls, byte-range media streaming, native drag-and-drop, EN/RU switcher, and modular Rust architecture.

## [0.2.0]

### Added
- Initial `eframe`/`egui` Windows utility with FFmpeg conversion, SHA-256 ASAR verification, backups, and headless `--set` CLI.
