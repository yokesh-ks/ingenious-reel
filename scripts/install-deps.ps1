# install-deps.ps1 — install system dependencies for ingenious-reel on Windows
# Run in an elevated PowerShell prompt (Run as Administrator)
# Supports: winget (built-in), Chocolatey, Scoop
#
# Usage:
#   powershell -ExecutionPolicy Bypass -File scripts\install-deps.ps1

$ErrorActionPreference = "Stop"

function Write-Info  { param($msg) Write-Host "==> $msg" -ForegroundColor Green }
function Write-Warn  { param($msg) Write-Host "warn: $msg" -ForegroundColor Yellow }
function Write-Fail  { param($msg) Write-Host "error: $msg" -ForegroundColor Red; exit 1 }

function Test-Command { param($name) return [bool](Get-Command $name -ErrorAction SilentlyContinue) }

Write-Host "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━" -ForegroundColor Cyan
Write-Host " ingenious-reel — dependency installer (Windows)" -ForegroundColor Cyan
Write-Host "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━" -ForegroundColor Cyan

# ── Rust check ────────────────────────────────────────────────────────────────
if (-not (Test-Command "cargo")) {
    Write-Warn "Rust/Cargo not found."
    Write-Host "Install from https://rustup.rs — download rustup-init.exe and run it."
    exit 1
}
$rustVersion = (rustc --version) -replace "rustc ",""
Write-Info "Rust $rustVersion found."

# ── Detect package manager ────────────────────────────────────────────────────
$manager = $null

if (Test-Command "winget") {
    $manager = "winget"
    Write-Info "Using winget."
} elseif (Test-Command "choco") {
    $manager = "choco"
    Write-Info "Using Chocolatey."
} elseif (Test-Command "scoop") {
    $manager = "scoop"
    Write-Info "Using Scoop."
} else {
    Write-Warn "No package manager found (winget / choco / scoop)."
    Write-Host ""
    Write-Host "Options:"
    Write-Host "  winget  — built-in on Windows 11; update App Installer from the Microsoft Store"
    Write-Host "  scoop   — user-level, no admin needed: irm get.scoop.sh | iex"
    Write-Host "  choco   — requires admin: Set-ExecutionPolicy Bypass -Scope Process -Force; [System.Net.ServicePointManager]::SecurityProtocol = [System.Net.ServicePointManager]::SecurityProtocol -bor 3072; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))"
    exit 1
}

# ── Install ffmpeg ─────────────────────────────────────────────────────────────
Write-Info "Installing ffmpeg..."
switch ($manager) {
    "winget" {
        winget install --id Gyan.FFmpeg -e --source winget --accept-package-agreements --accept-source-agreements
    }
    "choco" {
        choco install ffmpeg -y
    }
    "scoop" {
        scoop install ffmpeg
    }
}

# ── Install pkg-config ────────────────────────────────────────────────────────
Write-Info "Installing pkg-config..."
switch ($manager) {
    "winget" {
        # pkg-config not on winget; install via scoop bootstrap or use vcpkg
        Write-Warn "winget does not carry pkg-config. Installing Scoop to get it..."
        if (-not (Test-Command "scoop")) {
            Set-ExecutionPolicy RemoteSigned -Scope CurrentUser -Force
            Invoke-RestMethod get.scoop.sh | Invoke-Expression
        }
        scoop install pkg-config
    }
    "choco" {
        choco install pkgconfiglite -y
    }
    "scoop" {
        scoop install pkg-config
    }
}

# ── FFmpeg dev headers ─────────────────────────────────────────────────────────
# ffmpeg-sys-next also needs the FFmpeg include/lib files discoverable via pkg-config.
# The easiest way on Windows is VCPKG or the pre-built ffmpeg dev package.
Write-Info "Installing FFmpeg dev headers (via vcpkg or pre-built)..."
switch ($manager) {
    "winget" {
        Write-Warn "For ffmpeg-sys-next, set FFMPEG_DIR to your FFmpeg build directory."
        Write-Host "  Download a pre-built dev build from https://www.gyan.dev/ffmpeg/builds/"
        Write-Host "  Extract it and set the env var, e.g.:"
        Write-Host "  [System.Environment]::SetEnvironmentVariable('FFMPEG_DIR', 'C:\ffmpeg', 'User')"
    }
    "choco" {
        # ffmpeg choco package includes headers
        Write-Info "Headers included with the Chocolatey ffmpeg package."
        Write-Warn "Set FFMPEG_DIR if cargo cannot find them, e.g.:"
        Write-Host "  [System.Environment]::SetEnvironmentVariable('FFMPEG_DIR', (Get-Command ffmpeg).Source | Split-Path | Split-Path), 'User')"
    }
    "scoop" {
        # scoop ffmpeg bucket includes dev headers
        Write-Info "Headers should be in Scoop's ffmpeg prefix."
        $scoopPrefix = scoop prefix ffmpeg
        Write-Info "FFMPEG_DIR = $scoopPrefix"
        [System.Environment]::SetEnvironmentVariable("FFMPEG_DIR", $scoopPrefix, "User")
        $env:FFMPEG_DIR = $scoopPrefix
    }
}

# ── Verify ────────────────────────────────────────────────────────────────────
Write-Info "Verifying..."

if (-not (Test-Command "ffmpeg")) {
    Write-Warn "ffmpeg not found — you may need to restart your terminal to update PATH."
} else {
    $ffmpegVer = (ffmpeg -version 2>&1 | Select-String "ffmpeg version").ToString().Split(" ")[2]
    Write-Info "ffmpeg $ffmpegVer"
}

if (-not (Test-Command "pkg-config")) {
    Write-Warn "pkg-config not found — restart your terminal, or set PKG_CONFIG_PATH manually."
} else {
    Write-Info "pkg-config $(pkg-config --version)"
}

Write-Host ""
Write-Host "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━" -ForegroundColor Cyan
Write-Info "Done. Build with: cargo build --release"
Write-Host "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━" -ForegroundColor Cyan
