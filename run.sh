#!/usr/bin/env bash
# Orbit browser: installs what is missing, then runs.
set -e
cd "$(dirname "$0")"

say() { echo -e "\n==> $1"; }

# ---------- 1. system libraries ----------
missing=0
command -v gcc >/dev/null 2>&1        || missing=1
command -v pkg-config >/dev/null 2>&1 || missing=1
command -v curl >/dev/null 2>&1       || missing=1
if [ "$missing" = 0 ]; then
  for lib in webkit2gtk-4.1 gtk+-3.0 libsoup-3.0 javascriptcoregtk-4.1 openssl; do
    pkg-config --exists "$lib" 2>/dev/null || { missing=1; break; }
  done
fi

if [ "$missing" = 1 ]; then
  say "Some system libraries are missing. Installing (sudo password needed)..."
  if command -v apt-get >/dev/null 2>&1; then
    sudo apt-get update
    sudo apt-get install -y build-essential pkg-config curl libssl-dev \
      libgtk-3-dev libwebkit2gtk-4.1-dev libjavascriptcoregtk-4.1-dev libsoup-3.0-dev
  elif command -v dnf >/dev/null 2>&1; then
    sudo dnf install -y gcc pkgconf-pkg-config curl openssl-devel \
      gtk3-devel webkit2gtk4.1-devel libsoup3-devel
  elif command -v pacman >/dev/null 2>&1; then
    sudo pacman -S --needed --noconfirm base-devel pkgconf curl openssl gtk3 webkit2gtk-4.1 libsoup3
  else
    echo "Unknown Linux. Install GTK3, WebKitGTK 4.1, libsoup3, OpenSSL dev packages and a C compiler, then run again."
    exit 1
  fi
else
  say "System libraries: already installed."
fi

# ---------- 2. Rust ----------
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
if ! command -v cargo >/dev/null 2>&1; then
  say "Rust not found. Installing..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  . "$HOME/.cargo/env"
else
  say "Rust: already installed."
fi

# ---------- 3. run ----------
say "Starting the browser (first run takes a few minutes to build)..."
cargo run --release
