#!/usr/bin/env bash
# Uninstall multi-ai-login on Linux and macOS.
#
#   curl -fsSL https://raw.githubusercontent.com/devcoderama/multi-ai-login/main/scripts/uninstall.sh | bash
#
#   --purge   also delete the app's local data
#             (accounts + sessions stored on this device).
#   --help    show this help
set -euo pipefail

APP="multi-ai-login"
IDENTIFIER="com.devcoderama.multiailogin"
PURGE=0

while [ $# -gt 0 ]; do
  case "$1" in
    --purge) PURGE=1; shift ;;
    --help|-h)
      echo "Usage: uninstall.sh [--purge]"
      echo "Removes $APP. --purge also deletes local accounts and sessions."
      exit 0
      ;;
    *) echo "Unknown option: $1" >&2; exit 1 ;;
  esac
done

OS="$(uname -s)"

if [ "$OS" = "Darwin" ]; then
  rm -rf "/Applications/$APP.app"
  echo "Removed /Applications/$APP.app"
  if [ "$PURGE" -eq 1 ]; then
    rm -rf "$HOME/Library/Application Support/$IDENTIFIER" \
           "$HOME/Library/Caches/$IDENTIFIER" \
           "$HOME/Library/Preferences/$IDENTIFIER.plist"
    echo "Removed local app data."
  fi
  echo "Done. $APP is uninstalled."
  exit 0
fi

if [ "$OS" != "Linux" ]; then
  echo "Unsupported OS: $OS (this script covers Linux and macOS; Windows uses scripts/uninstall.ps1)." >&2
  exit 1
fi

# Debian/Ubuntu package, if that is how it was installed.
if command -v dpkg >/dev/null 2>&1 && dpkg -l "$APP" 2>/dev/null | grep -q "^ii"; then
  if command -v sudo >/dev/null 2>&1; then
    sudo apt-get remove -y "$APP" 2>/dev/null || sudo dpkg -r "$APP"
  else
    dpkg -r "$APP"
  fi
  echo "Removed the $APP package."
fi

# AppImage install, if that is how it was installed.
rm -f "$HOME/.local/bin/$APP" "/usr/local/bin/$APP"
rm -f "$HOME/.local/share/applications/$APP.desktop"

if [ "$PURGE" -eq 1 ]; then
  rm -rf "$HOME/.local/share/$IDENTIFIER" "$HOME/.config/$IDENTIFIER"
  echo "Removed local app data (accounts + sessions)."
fi

echo "Done. $APP is uninstalled."
