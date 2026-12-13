#!/usr/bin/env bash
# setup.sh — full one-command setup for ingenious-reel
#
# Usage:
#   bash scripts/setup.sh           # full setup
#   bash scripts/setup.sh --no-whisper  # skip whisper.cpp build
#   bash scripts/setup.sh --no-model    # skip model download
#   bash scripts/setup.sh --release     # also build release binaries
#
# This script:
#   1. Checks Rust is installed (exits with install hint if not)
#   2. Runs scripts/install-deps.sh (ffmpeg, Python, yt-dlp)
#   3. Runs scripts/install-whisper.sh (whisper.cpp build + ggml model)
#   4. Builds the project (debug by default)
#   5. Runs the test suite
#   6. Runs scripts/verify-setup.sh for a final health check
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(dirname "${SCRIPT_DIR}")"

GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
BOLD='\033[1m'
NC='\033[0m'

info()  { echo -e "${GREEN}==>${NC} $*"; }
warn()  { echo -e "${YELLOW}warn:${NC} $*"; }
error() { echo -e "${RED}error:${NC} $*" >&2; exit 1; }
step()  { echo -e "\n${BOLD}── $* ──${NC}"; }

OPT_NO_WHISPER=false
OPT_NO_MODEL=false
OPT_RELEASE=false

for arg in "$@"; do
    case "${arg}" in
        --no-whisper) OPT_NO_WHISPER=true ;;
        --no-model)   OPT_NO_MODEL=true ;;
        --release)    OPT_RELEASE=true ;;
        --help|-h)
            echo "Usage: bash scripts/setup.sh [--no-whisper] [--no-model] [--release]"
            echo ""
            echo "  --no-whisper   skip whisper.cpp build (transcription unavailable)"
            echo "  --no-model     skip ggml model download"
            echo "  --release      also build release binaries after debug build"
            exit 0
            ;;
        *)
            warn "Unknown option: ${arg} (ignored)"
            ;;
    esac
done

# ── Banner ────────────────────────────────────────────────────────────────────

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo " ingenious-reel — full setup"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""
echo " Options:"
echo "   skip whisper build : ${OPT_NO_WHISPER}"
echo "   skip model download: ${OPT_NO_MODEL}"
echo "   release build      : ${OPT_RELEASE}"
echo ""

# ── Step 0: Rust ──────────────────────────────────────────────────────────────

step "0 / Rust toolchain"

if ! command -v cargo &>/dev/null; then
    error "Rust is not installed. Install it first:

    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
    source \"\$HOME/.cargo/env\"

Then re-run this script."
fi

info "Rust $(rustc --version | cut -d' ' -f2) — OK"

# ── Step 1: System dependencies ───────────────────────────────────────────────

step "1 / System dependencies (ffmpeg, Python, yt-dlp)"

# install-deps.sh is idempotent: safe to re-run
bash "${SCRIPT_DIR}/install-deps.sh"

# ── Step 2: whisper.cpp ───────────────────────────────────────────────────────

if $OPT_NO_WHISPER; then
    warn "Skipping whisper.cpp build (--no-whisper). Transcription will not work."
else
    step "2 / whisper.cpp + ggml model"

    whisper_flags=""
    $OPT_NO_MODEL && whisper_flags="--no-model"

    # Pass through model flags via environment; install-whisper.sh checks IR_WHISPER_MODEL
    if $OPT_NO_MODEL; then
        # Temporarily override to skip model download: hack via env
        SKIP_MODEL=true bash "${SCRIPT_DIR}/install-whisper.sh" || {
            warn "whisper.cpp build failed. Transcription will not work."
            warn "Re-run 'bash scripts/install-whisper.sh' manually after fixing any errors."
        }
    else
        bash "${SCRIPT_DIR}/install-whisper.sh" || {
            warn "whisper.cpp install failed. Transcription will not work."
            warn "Re-run 'bash scripts/install-whisper.sh' manually after fixing any errors."
        }
    fi
fi

# ── Step 3: Cargo build ───────────────────────────────────────────────────────

step "3 / Build (debug)"

cd "${REPO_ROOT}"
cargo build
info "Debug build complete."

if $OPT_RELEASE; then
    step "3b / Build (release)"
    cargo build --release
    info "Release build complete."
    echo ""
    echo "  Release binaries:"
    for bin in orchestrate renderer planner compare; do
        if [[ -f "target/release/${bin}" ]]; then
            size=$(du -sh "target/release/${bin}" | cut -f1)
            echo "    target/release/${bin}  (${size})"
        fi
    done
fi

# ── Step 4: Test suite ────────────────────────────────────────────────────────

step "4 / Test suite"

test_out=$(cargo test 2>&1)
if echo "${test_out}" | grep -q "^test result: ok"; then
    passed=$(echo "${test_out}" | grep "^test result: ok" | head -1)
    info "Tests: ${passed}"
else
    echo "${test_out}" | tail -20
    error "Test suite failed — see output above."
fi

# ── Step 5: Verify ────────────────────────────────────────────────────────────

step "5 / Verification"

bash "${SCRIPT_DIR}/verify-setup.sh" || {
    echo ""
    warn "Setup completed with warnings or errors. See verify-setup.sh output above."
    echo ""
    echo "  To re-run verification at any time:"
    echo "    bash scripts/verify-setup.sh"
    echo "  or:"
    echo "    make verify"
    exit 1
}

# ── Done ──────────────────────────────────────────────────────────────────────

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo -e " ${GREEN}Setup complete.${NC}"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""
echo "  Try it:"
echo ""
echo "    ./target/debug/orchestrate --help"
echo ""
echo "    ./target/debug/orchestrate \\"
echo "      --url 'https://www.youtube.com/watch?v=EXAMPLE' \\"
echo "      --detail low"
echo ""
echo "  Build release binaries:"
echo "    make build-release   (or: cargo build --release)"
echo ""
