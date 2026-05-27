<# 
  Portway – Windows Default Browser Registration Script
  Run this as Administrator to register Portway as a choosable default browser.
  
  Usage:
    Right-click → "Run with PowerShell" (as Admin)
    Or: powershell -ExecutionPolicy Bypass -File register-browser.ps1
#>

param(
  [switch]$Unregister
)

$ErrorActionPreference = "Stop"

# Find the exe next to this script, or in known build locations
$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$exePaths = @(
  (Join-Path $scriptDir "portway.exe"),
  (Join-Path $scriptDir "src-tauri\target\x86_64-pc-windows-gnu\release\portway.exe"),
  (Join-Path $scriptDir "src-tauri\target\release\portway.exe")
)

$exePath = $null
foreach ($p in $exePaths) {
  if (Test-Path $p) { $exePath = (Resolve-Path $p).Path; break }
}

if (-not $exePath) {
  Write-Host "ERROR: portway.exe not found." -ForegroundColor Red
  Write-Host "Place this script next to portway.exe or in the project root."
  Read-Host "Press Enter to exit"
  exit 1
}

Write-Host ""
Write-Host "  Portway Registration" -ForegroundColor Cyan
Write-Host "  ========================" -ForegroundColor DarkCyan
Write-Host "  Executable: $exePath" -ForegroundColor Gray
Write-Host ""

# Check admin
$isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
  Write-Host "ERROR: This script must be run as Administrator." -ForegroundColor Red
  Write-Host "Right-click → 'Run as administrator'"
  Read-Host "Press Enter to exit"
  exit 1
}

if ($Unregister) {
  Write-Host "Removing Portway registration..." -ForegroundColor Yellow

  # Remove registry keys
  $keysToRemove = @(
    "HKLM:\SOFTWARE\Clients\StartMenuInternet\Portway",
    "HKLM:\SOFTWARE\Classes\Portway.Url.Http",
    "HKLM:\SOFTWARE\Classes\Portway.Url.Https",
    "HKLM:\SOFTWARE\Classes\Portway.HTML"
  )
  foreach ($key in $keysToRemove) {
    if (Test-Path $key) {
      Remove-Item $key -Recurse -Force
      Write-Host "  Removed: $key" -ForegroundColor DarkGray
    }
  }

  # Remove RegisteredApplications entry
  $regApps = "HKLM:\SOFTWARE\RegisteredApplications"
  if (Test-Path $regApps) {
    try { Remove-ItemProperty -Path $regApps -Name "Portway" -ErrorAction SilentlyContinue } catch {}
  }

  Write-Host ""
  Write-Host "Portway unregistered successfully." -ForegroundColor Green
  Write-Host "Go to Settings > Default Apps to choose a different default browser."
  Read-Host "Press Enter to exit"
  exit 0
}

# ── Register ──
Write-Host "Registering Portway as a selectable default browser..." -ForegroundColor Cyan

$escapedExe = $exePath.Replace('\', '\\')

# 1. StartMenuInternet client
$clientKey = "HKLM:\SOFTWARE\Clients\StartMenuInternet\Portway"
New-Item -Path $clientKey -Force | Out-Null
Set-ItemProperty -Path $clientKey -Name "(Default)" -Value "Portway"

# DefaultIcon
New-Item -Path "$clientKey\DefaultIcon" -Force | Out-Null
Set-ItemProperty -Path "$clientKey\DefaultIcon" -Name "(Default)" -Value "`"$exePath`",0"

# shell\open\command
New-Item -Path "$clientKey\shell\open\command" -Force | Out-Null
Set-ItemProperty -Path "$clientKey\shell\open\command" -Name "(Default)" -Value "`"$exePath`""

# Capabilities
$capKey = "$clientKey\Capabilities"
New-Item -Path $capKey -Force | Out-Null
Set-ItemProperty -Path $capKey -Name "ApplicationName" -Value "Portway"
Set-ItemProperty -Path $capKey -Name "ApplicationDescription" -Value "Choose your browser for every link"

# URL Associations
New-Item -Path "$capKey\URLAssociations" -Force | Out-Null
Set-ItemProperty -Path "$capKey\URLAssociations" -Name "http" -Value "Portway.Url.Http"
Set-ItemProperty -Path "$capKey\URLAssociations" -Name "https" -Value "Portway.Url.Https"

# File Associations
New-Item -Path "$capKey\FileAssociations" -Force | Out-Null
Set-ItemProperty -Path "$capKey\FileAssociations" -Name ".htm" -Value "Portway.HTML"
Set-ItemProperty -Path "$capKey\FileAssociations" -Name ".html" -Value "Portway.HTML"

Write-Host "  Created: StartMenuInternet\Portway" -ForegroundColor DarkGray

# 2. RegisteredApplications
$regApps = "HKLM:\SOFTWARE\RegisteredApplications"
if (-not (Test-Path $regApps)) { New-Item -Path $regApps -Force | Out-Null }
Set-ItemProperty -Path $regApps -Name "Portway" -Value "SOFTWARE\Clients\StartMenuInternet\Portway\Capabilities"
Write-Host "  Created: RegisteredApplications entry" -ForegroundColor DarkGray

# 3. URL Protocol handlers
foreach ($proto in @("Http", "Https")) {
  $classKey = "HKLM:\SOFTWARE\Classes\Portway.Url.$proto"
  New-Item -Path $classKey -Force | Out-Null
  Set-ItemProperty -Path $classKey -Name "(Default)" -Value "Portway URL"
  Set-ItemProperty -Path $classKey -Name "URL Protocol" -Value ""
  New-Item -Path "$classKey\shell\open\command" -Force | Out-Null
  Set-ItemProperty -Path "$classKey\shell\open\command" -Name "(Default)" -Value "`"$exePath`" `"%1`""
  Write-Host "  Created: Portway.Url.$proto" -ForegroundColor DarkGray
}

# 4. HTML file handler
$htmlKey = "HKLM:\SOFTWARE\Classes\Portway.HTML"
New-Item -Path $htmlKey -Force | Out-Null
Set-ItemProperty -Path $htmlKey -Name "(Default)" -Value "Portway HTML Document"
New-Item -Path "$htmlKey\shell\open\command" -Force | Out-Null
Set-ItemProperty -Path "$htmlKey\shell\open\command" -Name "(Default)" -Value "`"$exePath`" `"%1`""
Write-Host "  Created: Portway.HTML" -ForegroundColor DarkGray

Write-Host ""
Write-Host "Registration complete!" -ForegroundColor Green
Write-Host ""
Write-Host "Next step: Set Portway as your default browser:" -ForegroundColor Yellow
Write-Host "  1. Open Windows Settings (Win + I)" -ForegroundColor White
Write-Host "  2. Go to Apps > Default Apps" -ForegroundColor White
Write-Host "  3. Find 'Portway' and set it as default" -ForegroundColor White
Write-Host ""

# Offer to open Default Apps
$open = Read-Host "Open Default Apps settings now? (y/n)"
if ($open -eq 'y' -or $open -eq 'Y') {
  Start-Process "ms-settings:defaultapps"
}
