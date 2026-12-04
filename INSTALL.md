# Install, update & uninstall multi-ai-login

The app is built on GitHub Actions for Linux, macOS and Windows. Every
version tag (`v0.1.0`, `v0.2.0`, …) produces a GitHub Release with ready
installers — no need to build anything yourself.

**Download page:** https://github.com/devcoderama/multi-ai-login/releases

Release assets per platform:

| Platform | Files |
| --- | --- |
| Linux (Debian/Ubuntu) | `multi-ai-login_<version>_amd64.deb` |
| Linux (any distro) | `multi-ai-login_<version>_amd64.AppImage` |
| macOS | `multi-ai-login_<version>_aarch64.dmg` (Apple Silicon only for now) |
| Windows | `multi-ai-login_<version>_x64_en-US.msi`, `…_x64-setup.exe` |

## Install

### Linux

Debian / Ubuntu (downloads the `.deb` and installs it):

```bash
curl -fsSL https://raw.githubusercontent.com/devcoderama/multi-ai-login/main/scripts/install.sh | bash
```

Any other distro, or if you prefer no package manager (installs the
`.AppImage` to `~/.local/bin`):

```bash
curl -fsSL https://raw.githubusercontent.com/devcoderama/multi-ai-login/main/scripts/install.sh | bash -s -- --appimage
```

Manual alternative: download the `.deb` from the Releases page and run
`sudo apt install ./multi-ai-login_*_amd64.deb`, or download the
`.AppImage`, run `chmod +x multi-ai-login_*.AppImage` and double-click it.

### macOS

```bash
curl -fsSL https://raw.githubusercontent.com/devcoderama/multi-ai-login/main/scripts/install.sh | bash
```

This downloads the `.dmg` for your chip (Apple Silicon / Intel) and
copies the app into `/Applications`. Note: only an Apple Silicon
(aarch64) macOS build is published for now — Intel Macs are not
covered yet.

Manual alternative: download the `.dmg` from the Releases page, open it
and drag the app into `/Applications`.

### Windows

Run in PowerShell **as Administrator**:

```powershell
irm https://raw.githubusercontent.com/devcoderama/multi-ai-login/main/scripts/install.ps1 | iex
```

This installs the `.msi` silently. For the `.exe` (NSIS) installer
instead, add `-Exe`:

```powershell
irm https://raw.githubusercontent.com/devcoderama/multi-ai-login/main/scripts/install.ps1 | iex -Exe
```

Manual alternative: download the `.msi` or `-setup.exe` from the
Releases page and double-click it.

## Update

Re-run the same install command for your platform. It always fetches
the latest release and replaces the installed version. Your accounts
and sessions are kept — they live in the app's local data folder, not
in the installer.

```bash
# Linux / macOS — same as install
curl -fsSL https://raw.githubusercontent.com/devcoderama/multi-ai-login/main/scripts/install.sh | bash
```

```powershell
# Windows (PowerShell as Administrator) — same as install
irm https://raw.githubusercontent.com/devcoderama/multi-ai-login/main/scripts/install.ps1 | iex
```

## Uninstall

### Linux

```bash
curl -fsSL https://raw.githubusercontent.com/devcoderama/multi-ai-login/main/scripts/uninstall.sh | bash
```

Manual:

```bash
sudo apt remove multi-ai-login        # if installed from the .deb
rm -f ~/.local/bin/multi-ai-login     # if installed from the .AppImage
```

### macOS

```bash
curl -fsSL https://raw.githubusercontent.com/devcoderama/multi-ai-login/main/scripts/uninstall.sh | bash
```

Manual: drag `multi-ai-login` from `/Applications` to the Trash.

### Windows

Run in PowerShell as Administrator:

```powershell
irm https://raw.githubusercontent.com/devcoderama/multi-ai-login/main/scripts/uninstall.ps1 | iex
```

Manual: Settings → Apps → `multi-ai-login` → Uninstall.

### Also delete local data

By default uninstall keeps your accounts and sessions, so reinstalling
restores them. To wipe them too, add the purge flag:

```bash
# Linux / macOS
curl -fsSL https://raw.githubusercontent.com/devcoderama/multi-ai-login/main/scripts/uninstall.sh | bash -s -- --purge
```

```powershell
# Windows
irm https://raw.githubusercontent.com/devcoderama/multi-ai-login/main/scripts/uninstall.ps1 | iex -Purge
```

## How releases are made (for maintainers)

1. Bump the version in `src-tauri/tauri.conf.json` and
   `src-tauri/Cargo.toml` so they match the tag.
2. Commit and push to `main`.
3. Create the tag and push it:

```bash
git tag v0.1.0
git push origin v0.1.0
```

4. The `publish` job in `.github/workflows/tauri.yml` builds on Ubuntu,
   macOS and Windows and uploads the installers to the `v0.1.0` release.
   Watch it in the repo's **Actions** tab.
