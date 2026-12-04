#!/usr/bin/env bash
# Install (or update) multi-ai-login on Linux and macOS from the latest
# GitHub Release. Re-running this script is the update command — it
# always fetches the newest release.
#
#   Linux (Debian/Ubuntu):   curl -fsSL https://raw.githubusercontent.com/devcoderama/multi-ai-login/main/scripts/install.sh | bash
#   Linux (other distros):    same command — installs the .AppImage to ~/.local/bin
#   macOS:                    same command — installs the .dmg into /Applications
#
# Options:
#   --deb       force the .deb package on Linux (needs sudo)
#   --appimage  force the .AppImage on Linux (no sudo, goes to ~/.local/bin)
#   --help      show this help
set -euo pipefail

REPO="devcoderama/multi-ai-login"
APP="multi-ai-login"
FORCE=""

while [ $# -gt 0 ]; do
  case "$1" in
    --deb) FORCE="deb"; shift ;;
    --appimage) FORCE="appimage"; shift ;;
    --help|-h)
      echo "Usage: install.sh [--deb | --appimage]"
      echo "Installs or updates $APP from the latest GitHub Release."
      exit 0
      ;;
    *) echo "Unknown option: $1" >&2; exit 1 ;;
  esac
done

need() { command -v "$1" >/dev/null 2>&1 || { echo "Missing required tool: $1" >&2; exit 1; }; }
need curl

OS="$(uname -s)"
ARCH="$(uname -m)"
case "$ARCH" in
  x86_64|amd64) ARCH_PATTERN="x64|amd64" ;;
  arm64|aarch64) ARCH_PATTERN="aarch64|arm64" ;;
  *) echo "Unsupported architecture: $ARCH" >&2; exit 1 ;;
esac

echo "Fetching latest release of $REPO..."
API_URL="https://api.github.com/repos/$REPO/releases/latest"
RELEASE_JSON="$(curl -fsSL "$API_URL")"
TAG="$(printf '%s' "$RELEASE_JSON" | grep -o '"tag_name": *"[^"]*"' | head -n 1 | sed 's/.*"tag_name": *"//; s/"//')"
[ -n "$TAG" ] || { echo "Could not find the latest release." >&2; exit 1; }
echo "Latest release: $TAG"

download_asset() {
  # $1 = grep pattern for the asset name, $2 = output path
  local url
  url="$(printf '%s' "$RELEASE_JSON" | grep -o '"browser_download_url": *"[^"]*"' | sed 's/.*"browser_download_url": *"//; s/"//' | grep -E "$1" | head -n 1)"
  [ -n "$url" ] || { echo "No release asset matched: $1" >&2; exit 1; }
  echo "Downloading: $url"
  curl -fsSL -o "$2" "$url"
}

TMPDIR="$(mktemp -d)"
trap 'rm -rf "$TMPDIR"' EXIT

if [ "$OS" = "Darwin" ]; then
  need hdiutil
  if [ "$ARCH" = "x86_64" ]; then
    echo "Only an Apple Silicon (aarch64) macOS build is published for now; Intel Macs are not covered yet." >&2
    exit 1
  fi
  DMG="$TMPDIR/$APP.dmg"
  download_asset "aarch64\.dmg$" "$DMG"
  echo "Installing to /Applications..."
  MOUNT="$(hdiutil attach "$DMG" -nobrowse -readonly | grep -o '/Volumes/[^ ]*$' | head -n 1)"
  [ -n "$MOUNT" ] || { echo "Could not mount the .dmg." >&2; exit 1; }
  trap 'hdiutil detach "$MOUNT" -quiet 2>/dev/null || true; rm -rf "$TMPDIR"' EXIT
  APP_PATH="$(find "$MOUNT" -maxdepth 1 -name '*.app' | head -n 1)"
  [ -n "$APP_PATH" ] || { echo "No .app found inside the .dmg." >&2; exit 1; }
  rm -rf "/Applications/$APP.app"
  cp -R "$APP_PATH" /Applications/
  hdiutil detach "$MOUNT" -quiet
  echo "Done. $APP $TAG is installed — open it from /Applications or Spotlight."
  exit 0
fi

if [ "$OS" != "Linux" ]; then
  echo "Unsupported OS: $OS (this script covers Linux and macOS; Windows uses scripts/install.ps1)." >&2
  exit 1
fi

# Linux: .deb when possible, otherwise .AppImage.
if [ "$FORCE" = "appimage" ]; then
  USE_DEB=0
elif [ "$FORCE" = "deb" ]; then
  USE_DEB=1
elif command -v dpkg >/dev/null 2>&1; then
  USE_DEB=1
else
  USE_DEB=0
fi

if [ "$USE_DEB" -eq 1 ]; then
  DEB="$TMPDIR/$APP.deb"
  download_asset "_amd64\.deb$" "$DEB"
  echo "Installing the .deb package (needs sudo)..."
  if command -v sudo >/dev/null 2>&1; then
    sudo apt-get install -y "$DEB" 2>/dev/null || sudo dpkg -i "$DEB"
  else
    dpkg -i "$DEB"
  fi
  echo "Done. $APP $TAG is installed — run '$APP' or find it in your app menu."
  exit 0
fi

# AppImage fallback — no sudo, no package manager.
IMG="$TMPDIR/$APP.AppImage"
download_asset "\.AppImage$" "$IMG"
chmod +x "$IMG"
mkdir -p "$HOME/.local/bin"
cp "$IMG" "$HOME/.local/bin/$APP"
chmod +x "$HOME/.local/bin/$APP"
echo "Done. $APP $TAG is installed at ~/.local/bin/$APP"
echo "Make sure ~/.local/bin is on your PATH, then run: $APP"
