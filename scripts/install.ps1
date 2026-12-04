# Install (or update) multi-ai-login on Windows from the latest GitHub Release.
# Re-running this script is the update command — it always fetches the newest release.
#
#   Run in PowerShell as Administrator:
#     irm https://raw.githubusercontent.com/devcoderama/multi-ai-login/main/scripts/install.ps1 | iex
#
#   Or download and run it:
#     Invoke-WebRequest -Uri https://raw.githubusercontent.com/devcoderama/multi-ai-login/main/scripts/install.ps1 -OutFile install.ps1
#     .\install.ps1
#
# Installs the .msi package silently. Use -Exe to install the .exe (NSIS) installer instead.
param(
  [switch]$Exe
)

$ErrorActionPreference = 'Stop'
$Repo = 'devcoderama/multi-ai-login'
$App  = 'multi-ai-login'

Write-Host "Fetching latest release of $Repo..."
$release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest"
$tag = $release.tag_name
Write-Host "Latest release: $tag"

if ($Exe) {
  $asset = $release.assets | Where-Object { $_.name -like '*.exe' } | Select-Object -First 1
} else {
  $asset = $release.assets | Where-Object { $_.name -like '*.msi' } | Select-Object -First 1
}
if (-not $asset) { throw "No installer asset found in release $tag." }

$tmp = Join-Path $env:TEMP $asset.name
Write-Host "Downloading: $($asset.browser_download_url)"
Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $tmp

if ($Exe) {
  Write-Host "Installing $App $tag (NSIS installer)..."
  Start-Process -FilePath $tmp -ArgumentList '/S' -Wait
} else {
  Write-Host "Installing $App $tag (MSI, needs Administrator)..."
  Start-Process -FilePath 'msiexec.exe' -ArgumentList "/i `"$tmp`" /quiet /norestart" -Wait
}

Remove-Item $tmp -Force -ErrorAction SilentlyContinue
Write-Host "Done. $App $tag is installed — find it in the Start menu."
