#!/usr/bin/env bash
set -euo pipefail

# One-step dependency + build + install helper for Linux (Ubuntu/Debian/Fedora/Arch) and macOS.
OS="$(uname -s)"
echo "[antigravity-wallpaper] Detected OS: ${OS}"

if [[ "${OS}" == "Linux" ]]; then
  if command -v apt-get >/dev/null 2>&1; then
    echo "[antigravity-wallpaper] Installing Ubuntu/Debian dependencies (WebKitGTK, GTK3, FFmpeg)..."
    sudo apt-get update
    sudo apt-get install -y libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev pkg-config build-essential ffmpeg
  elif command -v dnf >/dev/null 2>&1; then
    echo "[antigravity-wallpaper] Installing Fedora dependencies..."
    sudo dnf install -y webkit2gtk4.1-devel gtk3-devel libsoup3-devel pkgconf-pkg-config gcc ffmpeg
  elif command -v pacman >/dev/null 2>&1; then
    echo "[antigravity-wallpaper] Installing Arch Linux dependencies..."
    sudo pacman -Sy --needed --noconfirm webkit2gtk-4.1 gtk3 libsoup3 pkgconf base-devel ffmpeg
  elif command -v zypper >/dev/null 2>&1; then
    echo "[antigravity-wallpaper] Installing openSUSE dependencies..."
    sudo zypper --non-interactive install webkit2gtk3-soup2-devel gtk3-devel pkg-config gcc ffmpeg
  else
    echo "[antigravity-wallpaper] Unknown Linux distro — make sure webkit2gtk-4.1, gtk3, and ffmpeg are installed."
  fi
elif [[ "${OS}" == "Darwin" ]]; then
  if command -v brew >/dev/null 2>&1; then
    echo "[antigravity-wallpaper] Ensuring FFmpeg is installed via Homebrew..."
    brew list ffmpeg >/dev/null 2>&1 || brew install ffmpeg
  else
    echo "[antigravity-wallpaper] Homebrew not found. Install FFmpeg manually if you plan to convert videos."
  fi
fi

if ! command -v cargo >/dev/null 2>&1; then
  echo "[antigravity-wallpaper] Installing Rust toolchain via rustup..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  # shellcheck disable=SC1091
  source "${HOME}/.cargo/env"
fi

echo "[antigravity-wallpaper] Building release binary..."
cargo build --release

if [[ "${OS}" == "Linux" ]]; then
  mkdir -p "${HOME}/.local/bin" "${HOME}/.local/share/applications"
  install -m 755 target/release/rust-antigravity-wallpaper "${HOME}/.local/bin/rust-antigravity-wallpaper"
  cat > "${HOME}/.local/share/applications/antigravity-wallpaper.desktop" <<EOF
[Desktop Entry]
Name=Antigravity Wallpaper
Comment=Animated GIF and video wallpapers for Antigravity IDE
Exec=${HOME}/.local/bin/rust-antigravity-wallpaper
Terminal=false
Type=Application
Categories=Utility;Graphics;
EOF
  echo "[antigravity-wallpaper] Installed to ${HOME}/.local/bin/rust-antigravity-wallpaper"
elif [[ "${OS}" == "Darwin" ]]; then
  APP_DIR="${HOME}/Applications/Antigravity Wallpaper.app"
  mkdir -p "${APP_DIR}/Contents/MacOS" "${APP_DIR}/Contents/Resources"
  cp target/release/rust-antigravity-wallpaper "${APP_DIR}/Contents/MacOS/rust-antigravity-wallpaper"
  chmod +x "${APP_DIR}/Contents/MacOS/rust-antigravity-wallpaper"
  VERSION=$(grep '^version = ' Cargo.toml | head -n1 | cut -d'"' -f2)
  cat > "${APP_DIR}/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>Antigravity Wallpaper</string>
  <key>CFBundleIdentifier</key>
  <string>com.community.antigravity-wallpaper</string>
  <key>CFBundleVersion</key>
  <string>${VERSION}</string>
  <key>CFBundleShortVersionString</key>
  <string>${VERSION}</string>
  <key>CFBundleExecutable</key>
  <string>rust-antigravity-wallpaper</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
EOF
  codesign --force --deep --sign - "${APP_DIR}" || true
  echo "[antigravity-wallpaper] Installed to ${APP_DIR}"
fi
