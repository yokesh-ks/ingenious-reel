# ADR-001: Rust-First Architecture

**Date:** 2026-12-09  
**Status:** Accepted  
**Deciders:** Project maintainer

---

## Context

The Video Intelligence Platform was initially designed with Python as the primary implementation language for processing scripts, with Rust covering only the existing animation renderer. This produced a split-language system: Rust for rendering, Python for all intelligence processing.

The architectural review identified several problems with the Python-first approach:

- Two language runtimes to install, maintain, and test
- Python setup complexity (venvs, pyproject.toml, pip, psutil) across macOS, Linux, Windows
- No type-safe interfaces between processing stages
- No compile-time correctness guarantees on message passing and artefact contracts
- Higher memory overhead from the Python runtime
- Slower startup time
- Less predictable memory consumption on 4 GB devices
- Testing inconsistency (pytest vs cargo test)

## Decision

**Rust is the primary implementation language for all application logic.**

This means:
- CLI, orchestration, run management, skill interfaces, artefact management, and all processing pipelines are implemented in Rust
- The existing Rust renderer (`src/`) is part of the same application
- The five skills are Rust capability boundaries, not Python scripts
- Configuration, logging, database, and error handling all use Rust-native crates

**Rust does not mean reimplementing every external tool in Rust.** Mature external engines (FFmpeg, yt-dlp, Whisper runtimes) are integrated through process interfaces or FFI. This is the correct trade-off: Rust owns the application; external engines provide the specialised media and AI workloads.

## Consequences

**Positive:**
- Single language, single build system (`cargo build`)
- Compile-time guarantees on data flow and interface contracts
- Lower memory overhead than Python + pip dependencies
- Consistent testing (`cargo test`, Criterion)
- Better performance for CPU-intensive operations (frame processing, parallelism)
- Simpler deployment: one binary (or a small set of binaries)
- Uniform error handling (anyhow + thiserror)
- Uniform logging (tracing)

**Negative / trade-offs:**
- Rust ML/AI ecosystem is less mature than Python's; some models have no Rust bindings
- Some AI crates (whisper-rs, sherpa-rs) wrap C/C++ and require a C++ toolchain at build time
- Longer initial development time vs Python for prototype-speed iteration
- whisper.cpp / ONNX Runtime integrations require native library management

**Neutral:**
- Python scripts can still exist as evaluation tools and benchmarks (not part of the main codebase)
- Faster-whisper benchmarks informed hardware profile targets even though faster-whisper itself is not used

## Alternatives Considered

**Python-first with Rust renderer:** Rejected. Produces a split-language system with two runtimes, inconsistent testing, and higher deployment complexity.

**Python-only:** Rejected. Too slow for frame processing; memory overhead too high for 4 GB target; `ffmpeg-next` Rust bindings already exist and work.

**Hybrid (Python scripts invoked from Rust):** Rejected. Subprocess overhead for every processing stage; marshalling artefacts between languages adds latency and complexity; not worth it when Rust bindings are available.
