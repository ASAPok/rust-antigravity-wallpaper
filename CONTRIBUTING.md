# Contributing

Thank you for your interest in contributing to **Antigravity Wallpaper**.

## Prerequisites

- **Rust** toolchain (`1.92+`, installed via [rustup](https://rustup.rs/))
- **Windows 10 / 11**: Microsoft Edge WebView2 Runtime (preinstalled)
- **Linux (Ubuntu / Debian)**: `sudo apt install -y libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev pkg-config ffmpeg`
- **macOS**: Xcode Command Line Tools (`xcode-select --install`) and optionally Homebrew FFmpeg (`brew install ffmpeg`)

## Local Development

```bash
# Run unit tests
cargo test

# Lint with Clippy
cargo clippy --all-targets -- -D warnings

# Run the desktop app in debug mode
cargo run

# Build optimized release binary
cargo build --release
```

### Testing UI Changes Quickly

The interface lives in `ui/index.html`, `ui/styles.css`, and `ui/app.js` and is embedded into the binary via `include_str!`.
Open `ui/index.html` directly in any browser to test layout, dimming, fit modes, and EN/RU translations without recompiling Rust.

### Safe Patching Tests

Set `AGY_NO_CLOSE=1` and `AGY_ASAR_OVERRIDE=<path-to-test.asar>` (or pass `--asar <path>`) when testing `--set` so your live Antigravity installation is never closed or modified.

## Pull Request Guidelines

1. Keep changes modular (`src/asar.rs`, `src/config.rs`, `src/wallpaper.rs`, `src/ui.rs`, `ui/`, `assets/`).
2. Ensure cross-platform `#[cfg(target_os = ...)]` branches remain clean on Windows, Linux, and macOS.
3. Add or update unit tests for ASAR patching/auto-hooking or configuration logic.
4. Run `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` before opening a PR.
