// Transcription infrastructure: model management, VAD, transcriber, subtitle export.
// STT engine selection is deferred to Phase 4 benchmark (ADR-003).
// Until the benchmark selects a Rust-native engine, whisper-cli (subprocess) is used
// as the interim default; the trait abstraction allows hot-swapping the backend.

pub mod model_manager;
pub mod subtitles;
pub mod transcriber;
pub mod vad;
