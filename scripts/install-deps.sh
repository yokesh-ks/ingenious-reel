#!/usr/bin/env bash
# install-deps.sh — install system dependencies for ingenious-reel
# Supports: macOS (Homebrew), Debian/Ubuntu, Fedora/RHEL, Arch, openSUSE
#
# Runtime requirements for video-downloader skill (DL-06..DL-09):
#   - Python 3.11+  (required by yt-dlp ≥ 2025.01)
#   - yt-dlp ≥ 2025.01  (required for YouTube Shorts / SABR streaming)
set -euo pipefail

PACKAGES_BREW="ffmpeg pkgconf python@3.11"
PACKAGES_APT_BASE="ffmpeg pkg-config libavcodec-dev libavformat-dev libavutil-dev libavfilter-dev libavdevice-dev libswscale-dev libswresample-dev"
PACKAGES_APT_PYTHON="python3.11 python3.11-venv"
PACKAGES_APT_PYTHON_FALLBACK="python3 python3-venv"
PACKAGES_DNF="ffmpeg-free ffmpeg-free-devel pkgconf-pkg-config python3"
PACKAGES_PACMAN="ffmpeg pkgconf python"
PACKAGES_ZYPPER="ffmpeg pkgconf python3"

# Minimum yt-dlp version for YouTube Shorts (SABR) support
YTDLP_MIN="2025.01.01"

GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m'

info()    { echo -e "${GREEN}==>${NC} $*"; }
warn()    { echo -e "${YELLOW}warn:${NC} $*"; }
error()   { echo -e "${RED}error:${NC} $*" >&2; exit 1; }

check_rust() {
    if ! command -v cargo &>/dev/null; then
        warn "Rust/Cargo not found. Install from https://rustup.rs"
        echo "    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
        exit 1
    fi
    info "Rust $(rustc --version | cut -d' ' -f2) found."
}

check_python311() {
    # Accept python3.11 or any python3 that is 3.11+
    local py=""
    for candidate in python3.11 python3.12 python3.13 python3; do
        if command -v "${candidate}" &>/dev/null; then
            local ver
            ver="$("${candidate}" -c 'import sys; print(f"{sys.version_info.major}.{sys.version_info.minor}")'  2>/dev/null || true)"
            local major minor
            major="${ver%%.*}"
            minor="${ver#*.}"
            if [[ "${major}" -ge 3 && "${minor}" -ge 11 ]]; then
                py="${candidate}"
                break
            fi
        fi
    done

    if [[ -z "${py}" ]]; then
        warn "Python 3.11+ not found. yt-dlp ≥ 2025.01 requires Python 3.11+."
        warn "Install Python 3.11 and re-run this script, or yt-dlp will fall back to an older version without YouTube Shorts support."
        return 1
    fi
    info "Python $("${py}" --version 2>&1) found at $(command -v "${py}")."
    return 0
}

install_ytdlp() {
    # Find a suitable pip / pipx for installing yt-dlp.
    local py=""
    for candidate in python3.11 python3.12 python3.13 python3; do
        if command -v "${candidate}" &>/dev/null; then
            local ver
            ver="$("${candidate}" -c 'import sys; print(f"{sys.version_info.major}.{sys.version_info.minor}")'  2>/dev/null || true)"
            local major minor
            major="${ver%%.*}"
            minor="${ver#*.}"
            if [[ "${major}" -ge 3 && "${minor}" -ge 11 ]]; then
                py="${candidate}"
                break
            fi
        fi
    done

    if [[ -z "${py}" ]]; then
        warn "Skipping yt-dlp install — Python 3.11+ not available."
        return
    fi

    info "Installing yt-dlp via ${py} -m pip ..."
    if "${py}" -m pip install --upgrade --quiet "yt-dlp>=${YTDLP_MIN}" 2>/dev/null; then
        info "yt-dlp $(yt-dlp --version 2>/dev/null || echo '(version unknown)') installed."
    else
        warn "pip install failed. Trying pipx..."
        if command -v pipx &>/dev/null; then
            pipx install "yt-dlp>=${YTDLP_MIN}" || warn "pipx install failed. Install yt-dlp manually: ${py} -m pip install 'yt-dlp>=${YTDLP_MIN}'"
        else
            warn "Could not install yt-dlp automatically. Run: ${py} -m pip install 'yt-dlp>=${YTDLP_MIN}'"
        fi
    fi
}

install_macos() {
    info "macOS detected."

    if ! command -v brew &>/dev/null; then
        info "Homebrew not found — installing..."
        /bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"

        # Add Homebrew to PATH for the rest of this script
        if [[ -f /opt/homebrew/bin/brew ]]; then
            eval "$(/opt/homebrew/bin/brew shellenv)"
        elif [[ -f /usr/local/bin/brew ]]; then
            eval "$(/usr/local/bin/brew shellenv)"
        fi

        # Persist to shell profile
        PROFILE="${HOME}/.zprofile"
        if [[ "${SHELL}" == *"bash"* ]]; then
            PROFILE="${HOME}/.bash_profile"
        fi
        if [[ -f /opt/homebrew/bin/brew ]]; then
            echo 'eval "$(/opt/homebrew/bin/brew shellenv)"' >> "${PROFILE}"
            info "Added Homebrew to ${PROFILE}"
        fi
    else
        info "Homebrew $(brew --version | head -1) found."
    fi

    info "Installing: ${PACKAGES_BREW}"
    # shellcheck disable=SC2086
    brew install ${PACKAGES_BREW}
}

install_debian() {
    info "Debian/Ubuntu detected."
    sudo apt-get update -qq
    # shellcheck disable=SC2086
    sudo apt-get install -y ${PACKAGES_APT_BASE}
    # Try python3.11 first; fall back to python3 (3.12+ on Ubuntu 24.04)
    # shellcheck disable=SC2086
    if sudo apt-get install -y ${PACKAGES_APT_PYTHON} 2>/dev/null; then
        info "Python 3.11 installed."
    else
        warn "python3.11 not available in apt — installing python3 (3.12+ on Ubuntu 24.04 satisfies the ≥3.11 requirement)."
        # shellcheck disable=SC2086
        sudo apt-get install -y ${PACKAGES_APT_PYTHON_FALLBACK}
    fi
}

install_fedora() {
    info "Fedora/RHEL detected."
    # Enable RPM Fusion for ffmpeg (not in base repos)
    if ! dnf repolist | grep -q rpmfusion; then
        warn "RPM Fusion is required for ffmpeg on Fedora."
        echo "    sudo dnf install https://mirrors.rpmfusion.org/free/fedora/rpmfusion-free-release-\$(rpm -E %fedora).noarch.rpm"
        echo "    Then re-run this script."
        exit 1
    fi
    # shellcheck disable=SC2086
    sudo dnf install -y ${PACKAGES_DNF}
}

install_arch() {
    info "Arch Linux detected."
    # shellcheck disable=SC2086
    sudo pacman -S --needed --noconfirm ${PACKAGES_PACMAN}
}

install_opensuse() {
    info "openSUSE detected."
    # shellcheck disable=SC2086
    sudo zypper install -y ${PACKAGES_ZYPPER}
}

detect_and_install() {
    case "$(uname -s)" in
        Darwin)
            install_macos
            ;;
        Linux)
            if [[ -f /etc/os-release ]]; then
                # shellcheck disable=SC1091
                source /etc/os-release
                case "${ID:-}" in
                    debian|ubuntu|linuxmint|pop)
                        install_debian ;;
                    fedora|rhel|centos|rocky|almalinux)
                        install_fedora ;;
                    arch|manjaro|endeavouros)
                        install_arch ;;
                    opensuse*|sles)
                        install_opensuse ;;
                    *)
                        error "Unsupported Linux distro: ${ID}. Install ffmpeg + pkg-config dev headers manually." ;;
                esac
            else
                error "Cannot detect Linux distro (/etc/os-release missing)."
            fi
            ;;
        *)
            error "Unsupported OS: $(uname -s). On Windows, run scripts/install-deps.ps1 in PowerShell."
            ;;
    esac
}

verify_ytdlp() {
    if ! command -v yt-dlp &>/dev/null; then
        warn "yt-dlp not found in PATH. YouTube Shorts (SABR) will not work."
        warn "Install manually: python3.11 -m pip install 'yt-dlp>=${YTDLP_MIN}'"
        return
    fi

    local ver
    ver="$(yt-dlp --version 2>/dev/null || true)"
    info "yt-dlp ${ver} found."

    # Version format is YYYY.MM.DD — compare lexicographically after stripping dots.
    local ver_norm min_norm
    ver_norm="${ver//.}"
    min_norm="${YTDLP_MIN//.}"
    if [[ "${ver_norm}" < "${min_norm}" ]]; then
        warn "yt-dlp ${ver} is below the minimum required version ${YTDLP_MIN}."
        warn "YouTube Shorts (SABR streaming) will not work."
        warn "Upgrade: python3.11 -m pip install --upgrade 'yt-dlp>=${YTDLP_MIN}'"
    else
        info "yt-dlp version OK (≥ ${YTDLP_MIN})."
    fi
}

verify() {
    info "Verifying installation..."

    if ! command -v ffmpeg &>/dev/null; then
        error "ffmpeg not found in PATH after install."
    fi
    info "ffmpeg $(ffmpeg -version 2>&1 | head -1 | awk '{print $3}')"

    if ! command -v pkg-config &>/dev/null && ! command -v pkgconf &>/dev/null; then
        error "pkg-config / pkgconf not found in PATH after install."
    fi

    if pkg-config --exists libavcodec 2>/dev/null || pkgconf --exists libavcodec 2>/dev/null; then
        info "libavcodec headers found — ffmpeg-next will build."
    else
        warn "libavcodec headers not found via pkg-config."
        warn "On Debian/Ubuntu, run: sudo apt-get install libavcodec-dev libavformat-dev libavutil-dev libswscale-dev libswresample-dev libavfilter-dev libavdevice-dev"
    fi

    check_python311 || true
    verify_ytdlp

    info "All dependencies installed. Build with:"
    echo "    cargo build --release"
}

main() {
    echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
    echo " ingenious-reel — dependency installer"
    echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
    check_rust
    detect_and_install
    install_ytdlp
    verify
}

main "$@"
