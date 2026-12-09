#!/usr/bin/env bash
# install-deps.sh — install system dependencies for ingenious-reel
# Supports: macOS (Homebrew), Debian/Ubuntu, Fedora/RHEL, Arch, openSUSE
set -euo pipefail

PACKAGES_BREW="ffmpeg pkgconf"
PACKAGES_APT="ffmpeg pkg-config libavcodec-dev libavformat-dev libavutil-dev libavfilter-dev libavdevice-dev libswscale-dev libswresample-dev"
PACKAGES_DNF="ffmpeg-free ffmpeg-free-devel pkgconf-pkg-config"
PACKAGES_PACMAN="ffmpeg pkgconf"
PACKAGES_ZYPPER="ffmpeg pkgconf"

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
    if ! dpkg -l ffmpeg &>/dev/null 2>&1; then
        info "Updating apt and installing packages..."
        sudo apt-get update -qq
        # shellcheck disable=SC2086
        sudo apt-get install -y ${PACKAGES_APT}
    else
        info "ffmpeg already installed."
        # Ensure dev headers are present
        # shellcheck disable=SC2086
        sudo apt-get install -y ${PACKAGES_APT}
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

    info "All dependencies installed. Build with:"
    echo "    cargo build --release"
}

main() {
    echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
    echo " ingenious-reel — dependency installer"
    echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
    check_rust
    detect_and_install
    verify
}

main "$@"
