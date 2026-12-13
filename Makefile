# Makefile — convenience targets for ingenious-reel
#
# Primary targets:
#   make setup          full one-command setup (deps + whisper + build + test + verify)
#   make build          debug build
#   make build-release  release build
#   make test           run the test suite
#   make verify         run the post-setup verification checklist
#   make check          fmt + build + clippy + test (CI gate)
#   make clean          remove build artifacts
#
# Setup targets:
#   make install-deps   install system dependencies (ffmpeg, Python, yt-dlp)
#   make install-whisper install whisper.cpp and download the default model
#
# Optional:
#   make fmt            apply rustfmt
#   make clippy         run clippy (warnings as errors)
#   make bench          run Criterion benchmarks

.PHONY: all setup install-deps install-whisper build build-release \
        test check fmt clippy bench verify clean help

# ── Default ───────────────────────────────────────────────────────────────────

all: build

# ── Setup ─────────────────────────────────────────────────────────────────────

setup:
	@bash scripts/setup.sh

setup-no-whisper:
	@bash scripts/setup.sh --no-whisper

install-deps:
	@bash scripts/install-deps.sh

install-whisper:
	@bash scripts/install-whisper.sh

verify:
	@bash scripts/verify-setup.sh

# ── Build ─────────────────────────────────────────────────────────────────────

build:
	cargo build

build-release:
	cargo build --release
	@echo ""
	@echo "Release binaries:"
	@for bin in orchestrate renderer planner compare; do \
	    if [ -f "target/release/$$bin" ]; then \
	        echo "  target/release/$$bin  ($$(du -sh target/release/$$bin | cut -f1))"; \
	    fi; \
	done

# ── Quality ───────────────────────────────────────────────────────────────────

fmt:
	cargo fmt

fmt-check:
	cargo fmt --check

clippy:
	cargo clippy --all-targets -- -D warnings

test:
	cargo test

bench:
	cargo bench

# check = the full gate that must pass before any PR merges
check: fmt-check build clippy test
	@echo ""
	@echo "All checks passed."

# ── Clean ─────────────────────────────────────────────────────────────────────

clean:
	cargo clean

# ── Help ──────────────────────────────────────────────────────────────────────

help:
	@echo ""
	@echo "ingenious-reel — available make targets"
	@echo ""
	@echo "  Setup"
	@echo "    make setup            full setup (deps + whisper + build + test + verify)"
	@echo "    make setup-no-whisper full setup, skip whisper.cpp build"
	@echo "    make install-deps     install system deps (ffmpeg, Python, yt-dlp)"
	@echo "    make install-whisper  build whisper.cpp + download default model"
	@echo "    make verify           run post-setup verification checklist"
	@echo ""
	@echo "  Build"
	@echo "    make build            debug build"
	@echo "    make build-release    release build"
	@echo ""
	@echo "  Quality"
	@echo "    make check            fmt + build + clippy + test (CI gate)"
	@echo "    make test             run the test suite"
	@echo "    make clippy           run clippy"
	@echo "    make fmt              apply rustfmt"
	@echo "    make bench            run benchmarks"
	@echo ""
	@echo "  Other"
	@echo "    make clean            remove build artifacts"
	@echo ""
