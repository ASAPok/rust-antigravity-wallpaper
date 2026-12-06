# Antigravity Wallpaper

**English** | [Русский](README.ru.md)

[![Platforms: Windows | Linux | macOS](https://img.shields.io/badge/platforms-Windows%20%7C%20Linux%20%7C%20macOS-1f242c)](#installation)
[![Built with Rust](https://img.shields.io/badge/rust-2021-1f242c)](#build-from-source)
[![License: MIT](https://img.shields.io/badge/license-MIT-1f242c)](LICENSE)

A lightweight cross-platform desktop utility in Rust (**Windows, Linux (Ubuntu/Debian/Fedora/Arch), and macOS**) with an embedded **HTML interface and live IDE preview** for setting animated GIF or video wallpapers inside Antigravity IDE — with automatic hook setup and automatic FFmpeg installation.

![Antigravity Wallpaper interface preview](docs/preview.png)

## Features

- **Zero manual setup** — automatically injects `dist/bg.gif`, `dist/local-wallpaper.cjs`, and the `dist/utils.js` hook into stock or freshly updated `app.asar` archives, and automatically installs **FFmpeg** via your OS package manager (`winget`/`choco`/`scoop` on Windows, `apt`/`dnf`/`pacman`/`zypper` via `pkexec` on Linux, `brew` on macOS) if missing when converting video files.
- **Cross-platform native WebView** — uses Edge WebView2 on Windows, WKWebView on macOS, and WebKitGTK (X11 + Wayland) on Linux. HTML, CSS, JS, and the wallpaper injection module are embedded directly into a single binary.
- **Live Antigravity preview stage** — plays your GIF or video behind a scaled replica of the Antigravity dark workspace so you can verify text legibility before patching `app.asar`.
- **Real-time appearance controls** — tune background dimming (`0–92%`) and fit mode (`Stretch`, `Contain`, `Center`) live, toggle the IDE overlay on/off, or pause playback.
- **Full UI transparency** — keeps the wallpaper visible behind split-pane conversation panels (including alongside the embedded browser), user message bubbles, sidebar buttons (`+ New Conversation`), command output / `<pre>` blocks (stripping dark top/bottom fade gradients), and segmented toggles (`Preview | Raw`) while preserving popovers, menus, dialogs, and colored action buttons.
- **Drag-and-drop & byte-range video streaming** — drop `.gif`, `.mp4`, `.webm`, `.mkv`, `.mov`, `.avi`, static images (`.png`, `.jpg`, `.webp`, `.bmp`), or **Wallpaper Engine Workshop folders** (`steamapps/workshop/content/431960/<id>`, `project.json`, `scene.pkg`) directly onto the window.
- **Wallpaper Engine integration (zero screen recording)** — opens your Steam Workshop `431960` folder in one click, loads `video` wallpapers untouched, and directly extracts full-resolution assets from `scene.pkg` (`RGBA8888`, `DXT1`, `DXT5`, LZ4, and embedded PNG/JPEG/WebP/MP4) with zero screen capture, zero cursor, and zero artifacts.
- **24-bit Animated WebP video encoding** — converts video clips into full 24-bit true-color Animated WebP (`20 fps`, up to `1280 px`, zero 256-color GIF dithering noise), with automatic fallback to GIF if FFmpeg lacks `libwebp`.
- **Safe ASAR patching & backups** — verifies every entry's SHA-256 integrity hash across the rebuilt `app.asar`, automatically creates an `app.asar.original.<timestamp>.bak` backup on first patch, elevates via `pkexec` (Linux) / `osascript` (macOS) when patching system directories, refreshes ad-hoc `codesign` on macOS `.app` bundles, and restores the original archive in one confirmation.
- **Bilingual UI & headless CLI** — instant `EN / RU` language switch in the UI, plus CLI commands (`--set`, `--install-deps`, `--restore`, `--status`, `--asar`).

## Installation

Download prebuilt releases from the [GitHub Releases](https://github.com/ASAPok/rust-antigravity-wallpaper/releases) page:

### Windows (10 / 11)
1. Download `rust-antigravity-wallpaper-windows-x64.exe` and run it.
2. Edge WebView2 is preinstalled on Windows 10/11; if FFmpeg is missing, the app installs it automatically via `winget` when you pick a video (or click **Install FFmpeg** in the top bar).

### Linux (Ubuntu / Debian / Mint / Pop!_OS)
Install the `.deb` package — `apt` automatically installs `libwebkit2gtk-4.1-0`, `libgtk-3-0`, and `ffmpeg`:
```bash
sudo apt install ./rust-antigravity-wallpaper_*_amd64.deb
rust-antigravity-wallpaper
```
For other distros (Fedora, Arch, openSUSE), extract `rust-antigravity-wallpaper-linux-x64.tar.gz` or run `./scripts/install.sh` from a source checkout.

### macOS (Apple Silicon & Intel)
1. Download `Antigravity-Wallpaper-macos-arm64.dmg` (Apple Silicon) or `Antigravity-Wallpaper-macos-x64.dmg` (Intel).
2. Drag **Antigravity Wallpaper.app** into `/Applications` and launch it.
3. If macOS Gatekeeper flags the unsigned community build on first launch:
   ```bash
   xattr -dr com.apple.quarantine "/Applications/Antigravity Wallpaper.app"
   ```

### Build from Source

Requires Rust `1.92+` ([rustup.rs](https://rustup.rs/)). On Linux/macOS you can also run `./scripts/install.sh` to install build dependencies, FFmpeg, compile, and install automatically.

```bash
# Ubuntu / Debian build dependencies
sudo apt install -y libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev pkg-config ffmpeg

git clone https://github.com/ASAPok/rust-antigravity-wallpaper.git
cd rust-antigravity-wallpaper
cargo build --release
```

## Usage

### Desktop GUI
1. Launch **Antigravity Wallpaper** — it auto-detects `app.asar` on Windows, Linux, and macOS (or click **Locate app.asar** if installed in a custom path).
2. Drop a `.gif` or video file onto the window (or click **Browse**).
3. Adjust **Background dim** (`0–92%`) and **Fit mode** (`Stretch` / `Contain` / `Center`) while inspecting readability in the live preview.
4. Click **Install wallpaper** — the app installs FFmpeg if needed, converts video to an optimized looping GIF, installs/updates the `app.asar` hook with full SHA-256 verification, and restarts Antigravity.
5. To tweak only dim/mode later without re-patching `app.asar`, click **Settings only**.
6. To revert cleanly to stock Antigravity, click **Restore original** twice.

> **Browser preview:** Open `ui/index.html` directly in any browser to test the interface and preview local GIF/MP4/WebM files without compiling Rust.

### Command-Line Interface (CLI)

```bash
# Inspect detected OS, app.asar path, auto-hook readiness, FFmpeg, and backups (JSON)
rust-antigravity-wallpaper --status

# Automatically install FFmpeg via system package manager
rust-antigravity-wallpaper --install-deps

# Install a wallpaper headlessly (auto-installs hook & FFmpeg if needed)
rust-antigravity-wallpaper --set "/path/to/loop.mp4" --dim 0.65 --mode stretch

# Install a Wallpaper Engine workshop item directly (video or scene!)
rust-antigravity-wallpaper --set "D:\SteamLibrary\steamapps\workshop\content\431960\965748201" --dim 0.55

# Percentage values (> 1.0) and custom app.asar path are also supported
rust-antigravity-wallpaper --set "/path/to/bg.gif" --dim 45 --mode contain --asar "/custom/resources/app.asar" --no-restart

# Restore the original app.asar backup
rust-antigravity-wallpaper --restore
```

### Environment Variables & Runtime Paths

| Platform | Working directory (`config.json`, `wallpaper.gif`, `wallpaper.log`) |
| --- | --- |
| **Windows** | `%LOCALAPPDATA%\antigravity-wallpaper` |
| **Linux** | `$XDG_CONFIG_HOME/antigravity-wallpaper` (default `~/.config/antigravity-wallpaper`) |
| **macOS** | `~/Library/Application Support/antigravity-wallpaper` |

| Variable | Purpose |
| --- | --- |
| `AGY_ASAR_OVERRIDE` | Override path to `app.asar` |
| `AGY_EXE_OVERRIDE` | Override path to the Antigravity executable |
| `AGY_NO_CLOSE` | Skip closing and restarting Antigravity (useful for safe testing) |

## Project Structure

```text
├── .github/workflows/             # Cross-platform CI + Release (.exe, .deb, .tar.gz, .dmg)
├── assets/
│   └── antigravity-wallpaper.cjs  # Cross-platform Electron wallpaper stylesheet & DOM cleaner
├── docs/
│   └── preview.png                # Application screenshot
├── scripts/
│   └── install.sh                 # One-command Linux/macOS dependency & source installer
├── src/
│   ├── main.rs                    # CLI parser and GUI entry point
│   ├── config.rs                  # Cross-platform paths, config.json I/O, event/log reporter
│   ├── asar.rs                    # ASAR inspection, auto-hook injection, SHA-256 verification, elevation & backups
│   ├── wallpaper.rs               # Auto-FFmpeg installer, conversion, cross-platform process control
│   ├── wallpaper_engine.rs        # Wallpaper Engine project detector, scene capture, and pure-Rust PKG/TEX decoder
│   └── ui.rs                      # Native tao + wry WebView shell (WebView2 / WKWebView / WebKitGTK), Range streaming, IPC
└── ui/
    ├── index.html                 # HTML interface & Antigravity preview mockup
    ├── styles.css                 # Graphite studio theme
    └── app.js                     # Live preview logic, EN/RU localization, IPC & browser fallback
```

## Credits

- **Author:** [Dmitry Sokolov (@ASAPok)](https://github.com/ASAPok)
- **Co-author / AI Assistant:** **Gemini** (Google)

## Disclaimer

This is an unofficial community tool and is not affiliated with or endorsed by Google. It modifies your local `app.asar` archive; an original backup is created automatically before patching so you can restore the stock application at any time.

## License

Released under the [MIT License](LICENSE).
