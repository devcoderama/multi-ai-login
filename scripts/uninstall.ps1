# Uninstall multi-ai-login on Windows.
#
#   Run in PowerShell as Administrator:
#     irm https://raw.githubusercontent.com/devcoderama/multi-ai-login/main/scripts/uninstall.ps1 | iex
#
#   -Purge   also deletes the app's local data
#            (accounts + sessions stored on this device).
param(
  [switch]$Purge
)

$ErrorActionPreference = 'Stop'
$App = 'multi-ai-login'
$Identifier = 'com.devcoderama.multiailogin'

# Find the installed product in the registry and run its uninstaller.
$uninstalled = $false
$roots = @(
  'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*',
  'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*',
  'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*'
)
foreach ($root in $roots) {
  foreach ($key in (Get-ItemProperty $root -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -like "$App*" })) {
    $cmd = $key.UninstallString
    if ($cmd) {
      Write-Host "Uninstalling via: $cmd"
      if ($cmd -match 'msiexec') {
        $code = ($cmd -replace '(?i).*(\{[0-9A-F-]{36}\}).*', '$1')
        Start-Process -FilePath 'msiexec.exe' -ArgumentList "/x $code /quiet /norestart" -Wait
      } else {
        Start-Process -FilePath 'cmd.exe' -ArgumentList "/c `"$cmd`" /S" -Wait
      }
      $uninstalled = $true
    }
  }
}

# Fallbacks for a manual / portable install.
$progFiles = Join-Path $env:ProgramFiles $App
if (Test-Path $progFiles) {
  $uninstaller = Get-ChildItem $progFiles -Filter 'uninstall*.exe' -ErrorAction SilentlyContinue | Select-Object -First 1
  if ($uninstaller) { Start-Process -FilePath $uninstaller.FullName -ArgumentList '/S' -Wait }
  Remove-Item $progFiles -Recurse -Force -ErrorAction SilentlyContinue
  $uninstalled = $true
}
$startMenu = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\$App.lnk"
Remove-Item $startMenu -Force -ErrorAction SilentlyContinue

if ($Purge) {
  $data = Join-Path $env:APPDATA $Identifier
  $localData = Join-Path $env:LOCALAPPDATA $Identifier
  Remove-Item $data, $localData -Recurse -Force -ErrorAction SilentlyContinue
  Write-Host 'Removed local app data (accounts + sessions).'
}

if ($uninstalled) {
  Write-Host "Done. $App is uninstalled."
} else {
  Write-Host "$App was not found as an installed program. If you installed it another way, remove it from Settings > Apps."
}
