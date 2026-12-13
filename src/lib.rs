// Animation renderer modules (existing)
pub mod config;
pub mod easing;
pub mod effects;
pub mod layers;

// Video intelligence platform modules (Phase 1 — interface contracts)
pub mod manifest;
pub mod skills;

// Video intelligence platform modules (Phase 2 — foundation)
pub mod db;
pub mod error;
pub mod hardware;
pub mod logger;
pub mod platform_config;
pub mod run_manager;
pub mod storage;

// Video intelligence platform modules (Phase 3 — media infrastructure)
pub mod media;

// Video intelligence platform modules (Phase 4 — transcription)
pub mod transcription;

// Video intelligence platform modules (Phase 5 — video analysis)
pub mod analysis;

// Video intelligence platform modules (Phase 6 — intelligence)
pub mod intelligence;

// Video intelligence platform modules (Phase 7 — orchestration)
pub mod orchestrator;
