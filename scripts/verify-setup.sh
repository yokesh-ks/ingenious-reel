#!/usr/bin/env bash
# verify-setup.sh — confirm that every component is correctly installed
# Run this after scripts/setup.sh to get a pass/warn/fail checklist.
#
# Exit codes:
#   0 — all required checks passed (warnings are non-fatal)
#   1 — one or more required checks failed
set -uo pipefail

GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
BOLD='\033[1m'
NC='\033[0m'

PASS=0
WARN=0
FAIL=0

pass()  { echo -e "  ${GREEN}✓${NC}  $*"; ((PASS++)) || true; }
warn()  { echo -e "  ${YELLOW}⚠${NC}  $*"; ((WARN++)) || true; }
fail()  { echo -e "  ${RED}✗${NC}  $*"; ((FAIL++)) || true; }
header(){ echo -e "\n${BOLD}$*${NC}"; }

DATA_DIR="${XDG_DATA_HOME:-${HOME}/.local/share}/ingenious-reel"
IR_MODELS_DIR="${IR_MODELS_DIR:-${DATA_DIR}/models}"
IR_BIN_DIR="${IR_BIN_DIR:-${HOME}/.local/bin}"
YTDLP_MIN="2025.01.01"

echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo " ingenious-reel — setup verification"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"

# ── Rust ──────────────────────────────────────────────────────────────────────
header "Rust toolchain"

if command -v cargo &>/dev/null; then
    rust_ver=$(rustc --version 2>/dev/null | cut -d' ' -f2)
    pass "rustc ${rust_ver}"
else
    fail "Rust not found. Install from https://rustup.rs"
fi

if command -v cargo &>/dev/null; then
    pass "cargo found"
else
    fail "cargo not found"
fi

# ── FFmpeg ────────────────────────────────────────────────────────────────────
header "FFmpeg"

if command -v ffmpeg &>/dev/null; then
    ff_ver=$(ffmpeg -version 2>&1 | head -1 | awk '{print $3}')
    pass "ffmpeg ${ff_ver}"
else
    fail "ffmpeg not found — required for audio/frame extraction"
fi

if command -v ffprobe &>/dev/null; then
    fp_ver=$(ffprobe -version 2>&1 | head -1 | awk '{print $3}')
    pass "ffprobe ${fp_ver}"
else
    fail "ffprobe not found — required for metadata extraction"
fi

# pkg-config headers (needed to compile ffmpeg-next)
if pkg-config --exists libavcodec 2>/dev/null || pkgconf --exists libavcodec 2>/dev/null; then
    pass "libavcodec headers found (ffmpeg-next will compile)"
else
    fail "libavcodec headers not found — cargo build will fail. Install ffmpeg dev packages."
fi

# ── Python + yt-dlp ───────────────────────────────────────────────────────────
header "Python + yt-dlp"

py_ok=false
for candidate in python3.11 python3.12 python3.13 python3; do
    if command -v "${candidate}" &>/dev/null; then
        ver=$("${candidate}" -c 'import sys; print(f"{sys.version_info.major}.{sys.version_info.minor}")' 2>/dev/null || true)
        major="${ver%%.*}"; minor="${ver#*.}"
        if [[ "${major:-0}" -ge 3 && "${minor:-0}" -ge 11 ]]; then
            pass "Python ${ver} (${candidate})"
            py_ok=true
            break
        fi
    fi
done
$py_ok || fail "Python 3.11+ not found — required by yt-dlp ≥ 2025.01"

if command -v yt-dlp &>/dev/null; then
    ytdlp_ver=$(yt-dlp --version 2>/dev/null || true)
    ver_norm="${ytdlp_ver//.}"
    min_norm="${YTDLP_MIN//.}"
    if [[ "${ver_norm}" < "${min_norm}" ]]; then
        warn "yt-dlp ${ytdlp_ver} is below minimum ${YTDLP_MIN} — YouTube Shorts will not work"
    else
        pass "yt-dlp ${ytdlp_ver} (≥ ${YTDLP_MIN})"
    fi
else
    warn "yt-dlp not found — video download will not work. Run: pip install 'yt-dlp>=${YTDLP_MIN}'"
fi

# ── whisper-cli ───────────────────────────────────────────────────────────────
header "whisper-cli (transcription)"

whisper_bin=""
for candidate in whisper-cli "${IR_BIN_DIR}/whisper-cli" whisper-cpp main; do
    if command -v "${candidate}" &>/dev/null 2>&1 || [[ -x "${candidate}" ]]; then
        whisper_bin="${candidate}"
        break
    fi
done

if [[ -n "${whisper_bin}" ]]; then
    pass "whisper-cli found at $(command -v "${whisper_bin}" 2>/dev/null || echo "${whisper_bin}")"
else
    warn "whisper-cli not found — transcription will not work. Run: bash scripts/install-whisper.sh"
fi

# ── Models ────────────────────────────────────────────────────────────────────
header "Models"

if [[ -d "${IR_MODELS_DIR}" ]] && ls "${IR_MODELS_DIR}"/*.bin &>/dev/null 2>&1; then
    model_count=$(ls "${IR_MODELS_DIR}"/*.bin 2>/dev/null | wc -l | tr -d ' ')
    models=$(ls "${IR_MODELS_DIR}"/*.bin 2>/dev/null | xargs -I{} basename {} | tr '\n' ' ')
    pass "${model_count} model(s) in ${IR_MODELS_DIR}: ${models}"
else
    warn "No .bin models found in ${IR_MODELS_DIR} — transcription requires a ggml model. Run: bash scripts/install-whisper.sh"
fi

# ── Build ─────────────────────────────────────────────────────────────────────
header "Rust build"

if command -v cargo &>/dev/null; then
    if cargo build --quiet 2>/dev/null; then
        pass "cargo build (debug) succeeded"
    else
        fail "cargo build failed — check compiler errors above"
    fi

    # Check binaries exist
    for bin in orchestrate renderer planner compare; do
        if [[ -f "target/debug/${bin}" ]]; then
            pass "target/debug/${bin} present"
        else
            fail "target/debug/${bin} missing after build"
        fi
    done
else
    fail "cargo not available — build skipped"
fi

# ── Tests ─────────────────────────────────────────────────────────────────────
header "Test suite"

if command -v cargo &>/dev/null; then
    test_out=$(cargo test --quiet 2>&1)
    if echo "${test_out}" | grep -q "^test result: ok"; then
        passed=$(echo "${test_out}" | grep "^test result: ok" | head -1 | grep -oE '[0-9]+ passed' | head -1)
        pass "cargo test: ${passed}"
    else
        fail "cargo test failed"
        echo "${test_out}" | grep -E "^(FAILED|error)" | head -10
    fi
else
    fail "cargo not available — tests skipped"
fi

# ── Summary ───────────────────────────────────────────────────────────────────
echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo -e " ${GREEN}${PASS} passed${NC}  ${YELLOW}${WARN} warnings${NC}  ${RED}${FAIL} failed${NC}"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"

if [[ ${FAIL} -gt 0 ]]; then
    echo -e " ${RED}Setup incomplete.${NC} Fix the failed checks above and re-run."
    exit 1
elif [[ ${WARN} -gt 0 ]]; then
    echo -e " ${YELLOW}Setup mostly complete.${NC} Warnings indicate optional features."
    echo " The core pipeline (build + tests) is functional."
else
    echo -e " ${GREEN}All checks passed.${NC} ingenious-reel is ready to use."
fi
