#!/usr/bin/env bash
# install-whisper.sh — build whisper.cpp and download a default ggml model
#
# What this does:
#   1. Clones or updates whisper.cpp into ~/.local/share/ingenious-reel/whisper.cpp
#   2. Builds the whisper-cli binary (CPU-only; Metal on macOS if available)
#   3. Symlinks the binary to ~/.local/bin/whisper-cli
#   4. Downloads the ggml-base.en model to IR_MODELS_DIR (default:
#      ~/.local/share/ingenious-reel/models/)
#
# Environment overrides:
#   IR_WHISPER_SRC   — where to clone/update whisper.cpp   (default: ~/.local/share/ingenious-reel/whisper.cpp)
#   IR_MODELS_DIR    — where to store ggml model files      (default: ~/.local/share/ingenious-reel/models)
#   IR_WHISPER_MODEL — which model to download              (default: ggml-base.en)
#   IR_BIN_DIR       — where to symlink the binary          (default: ~/.local/bin)
#
# After running:
#   whisper-cli --help
#   ls "$IR_MODELS_DIR"
set -euo pipefail

# ── Defaults ──────────────────────────────────────────────────────────────────

DATA_DIR="${XDG_DATA_HOME:-${HOME}/.local/share}/ingenious-reel"
IR_WHISPER_SRC="${IR_WHISPER_SRC:-${DATA_DIR}/whisper.cpp}"
IR_MODELS_DIR="${IR_MODELS_DIR:-${DATA_DIR}/models}"
IR_WHISPER_MODEL="${IR_WHISPER_MODEL:-ggml-base.en}"
IR_BIN_DIR="${IR_BIN_DIR:-${HOME}/.local/bin}"

WHISPER_REPO="https://github.com/ggerganov/whisper.cpp.git"
MODEL_BASE_URL="https://huggingface.co/ggerganov/whisper.cpp/resolve/main"

GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m'

info()  { echo -e "${GREEN}==>${NC} $*"; }
warn()  { echo -e "${YELLOW}warn:${NC} $*"; }
error() { echo -e "${RED}error:${NC} $*" >&2; exit 1; }

# ── Prerequisites ─────────────────────────────────────────────────────────────

check_build_tools() {
    local missing=()
    command -v git  &>/dev/null || missing+=("git")
    command -v make &>/dev/null || missing+=("make")
    # Need a C++ compiler; prefer clang on macOS, gcc on Linux
    if ! command -v clang++ &>/dev/null && ! command -v g++ &>/dev/null; then
        missing+=("clang++ or g++")
    fi
    if [[ ${#missing[@]} -gt 0 ]]; then
        error "Missing build tools: ${missing[*]}. Install them and re-run."
    fi
    info "Build tools: git, make, C++ compiler — all present."
}

check_download_tool() {
    if command -v curl &>/dev/null; then
        echo "curl"
    elif command -v wget &>/dev/null; then
        echo "wget"
    else
        error "Neither curl nor wget found. Install one and re-run."
    fi
}

# ── Clone / update whisper.cpp ────────────────────────────────────────────────

clone_or_update() {
    if [[ -d "${IR_WHISPER_SRC}/.git" ]]; then
        info "Updating existing whisper.cpp at ${IR_WHISPER_SRC} ..."
        git -C "${IR_WHISPER_SRC}" pull --ff-only --quiet
    else
        info "Cloning whisper.cpp into ${IR_WHISPER_SRC} ..."
        mkdir -p "$(dirname "${IR_WHISPER_SRC}")"
        git clone --depth 1 --quiet "${WHISPER_REPO}" "${IR_WHISPER_SRC}"
    fi
    info "whisper.cpp source ready."
}

# ── Build ─────────────────────────────────────────────────────────────────────

build_whisper() {
    info "Building whisper-cli (this takes ~1–2 minutes) ..."
    local make_flags="-j$(nproc 2>/dev/null || sysctl -n hw.ncpu 2>/dev/null || echo 2)"

    # On macOS with Apple Silicon, enable Metal for GPU acceleration
    if [[ "$(uname -s)" == "Darwin" ]]; then
        if xcrun --sdk macosx --show-sdk-path &>/dev/null 2>&1; then
            make_flags="${make_flags} WHISPER_METAL=1"
            info "Metal acceleration enabled (macOS)."
        fi
    fi

    # whisper.cpp >= 1.7 uses cmake; fall back to legacy Makefile if cmake absent
    if [[ -f "${IR_WHISPER_SRC}/CMakeLists.txt" ]] && command -v cmake &>/dev/null; then
        local build_dir="${IR_WHISPER_SRC}/build"
        mkdir -p "${build_dir}"
        cmake -S "${IR_WHISPER_SRC}" -B "${build_dir}" \
            -DCMAKE_BUILD_TYPE=Release \
            -DWHISPER_BUILD_EXAMPLES=ON \
            -DWHISPER_BUILD_TESTS=OFF \
            -DWHISPER_METAL="$(uname -s | grep -q Darwin && echo ON || echo OFF)" \
            -DCMAKE_INSTALL_PREFIX="${HOME}/.local" \
            --log-level=WARNING \
            -Wno-dev 2>/dev/null
        cmake --build "${build_dir}" --config Release --target whisper-cli -- "${make_flags}" 2>/dev/null
        # Binary location varies by cmake version
        local bin
        bin=$(find "${build_dir}" -type f -name "whisper-cli" -perm /111 | head -1)
        if [[ -z "${bin}" ]]; then
            # Older name: main
            bin=$(find "${build_dir}" -type f -name "main" -perm /111 | head -1)
        fi
        if [[ -z "${bin}" ]]; then
            error "whisper-cli binary not found after cmake build."
        fi
        link_binary "${bin}"
    elif [[ -f "${IR_WHISPER_SRC}/Makefile" ]]; then
        # Legacy Makefile build
        make -C "${IR_WHISPER_SRC}" ${make_flags} main 2>/dev/null
        link_binary "${IR_WHISPER_SRC}/main"
    else
        error "No CMakeLists.txt or Makefile found in ${IR_WHISPER_SRC}."
    fi
}

link_binary() {
    local bin="$1"
    mkdir -p "${IR_BIN_DIR}"
    ln -sf "${bin}" "${IR_BIN_DIR}/whisper-cli"
    info "whisper-cli linked at ${IR_BIN_DIR}/whisper-cli"

    # Verify the binary works
    if "${IR_BIN_DIR}/whisper-cli" --help &>/dev/null 2>&1; then
        info "whisper-cli: OK"
    else
        warn "whisper-cli --help returned non-zero. The binary may still work for transcription."
    fi
}

# ── Model download ────────────────────────────────────────────────────────────

download_model() {
    local model="${IR_WHISPER_MODEL}"
    local model_file="${model}.bin"
    local dest="${IR_MODELS_DIR}/${model_file}"
    local url="${MODEL_BASE_URL}/${model_file}"

    mkdir -p "${IR_MODELS_DIR}"

    if [[ -f "${dest}" ]]; then
        info "Model already present: ${dest}"
        return
    fi

    info "Downloading model ${model_file} (~150 MB for base.en) ..."
    local dl_tool
    dl_tool=$(check_download_tool)

    if [[ "${dl_tool}" == "curl" ]]; then
        curl -L --progress-bar --retry 3 --retry-delay 2 \
            -o "${dest}" "${url}"
    else
        wget --quiet --show-progress --tries=3 --retry-connrefused \
            -O "${dest}" "${url}"
    fi

    if [[ -f "${dest}" ]]; then
        local size
        size=$(du -sh "${dest}" | cut -f1)
        info "Model downloaded: ${dest} (${size})"
    else
        error "Model download failed: ${dest}"
    fi
}

# ── PATH hint ─────────────────────────────────────────────────────────────────

print_path_hint() {
    # Only print if IR_BIN_DIR is not already in PATH
    if ! echo "${PATH}" | tr ':' '\n' | grep -qx "${IR_BIN_DIR}"; then
        warn "${IR_BIN_DIR} is not in your PATH."
        echo ""
        echo "  Add it to your shell profile:"
        echo ""
        if [[ "${SHELL}" == *"zsh"* ]]; then
            echo "    echo 'export PATH=\"${IR_BIN_DIR}:\$PATH\"' >> ~/.zshrc && source ~/.zshrc"
        else
            echo "    echo 'export PATH=\"${IR_BIN_DIR}:\$PATH\"' >> ~/.bashrc && source ~/.bashrc"
        fi
        echo ""
    fi
}

# ── Main ──────────────────────────────────────────────────────────────────────

main() {
    echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
    echo " ingenious-reel — whisper.cpp installer"
    echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
    check_build_tools
    clone_or_update
    build_whisper
    download_model
    print_path_hint

    echo ""
    info "Done. whisper-cli and model ${IR_WHISPER_MODEL} are ready."
    echo ""
    echo "  Binary : ${IR_BIN_DIR}/whisper-cli"
    echo "  Model  : ${IR_MODELS_DIR}/${IR_WHISPER_MODEL}.bin"
    echo ""
    echo "  Set these env vars to point ingenious-reel at them:"
    echo "    IR_WHISPER_BINARY=${IR_BIN_DIR}/whisper-cli"
    echo "    IR_WHISPER_MODEL=${IR_MODELS_DIR}/${IR_WHISPER_MODEL}.bin"
}

main "$@"
