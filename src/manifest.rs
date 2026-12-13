// Run manifest schema: in-memory struct and filesystem JSON snapshot.
// SQLite (ADR-004) is the authoritative store; manifest.json is a human-readable copy.

use serde::{Deserialize, Serialize};

// ── Run status ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    Created,
    Downloading,
    Downloaded,
    ExtractingAudio,
    Transcribing,
    Transcribed,
    Analyzing,
    Analyzed,
    GeneratingIntelligence,
    Completed,
    Failed,
    Cancelled,
}

impl std::fmt::Display for RunStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = serde_json::to_value(self)
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned))
            .unwrap_or_else(|| format!("{self:?}"));
        write!(f, "{s}")
    }
}

// ── Stage status ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StageStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Skipped,
}

// ── Records ───────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StageRecord {
    pub stage_id: String,
    pub stage_name: String,
    pub status: StageStatus,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactRef {
    pub artifact_id: String,
    pub artifact_type: String,
    pub path: String,
    pub size_bytes: Option<u64>,
    pub checksum: Option<String>,
}

// ── Project manifest ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectManifest {
    pub project_id: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub run_count: u32,
    pub video_count: u32,
}

impl ProjectManifest {
    pub fn new(project_id: String, name: String) -> Self {
        let now = iso_now();
        Self {
            project_id,
            name,
            description: None,
            created_at: now.clone(),
            updated_at: now,
            run_count: 0,
            video_count: 0,
        }
    }

    pub fn touch(&mut self) {
        self.updated_at = iso_now();
    }
}

// ── Run manifest ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunManifest {
    pub run_id: String,
    pub project_id: String,
    pub source_url: String,
    pub video_id: Option<String>,
    pub status: RunStatus,
    pub created_at: String,
    pub updated_at: String,
    pub hardware_profile: String,
    pub stages: Vec<StageRecord>,
    pub artifacts: Vec<ArtifactRef>,
}

impl RunManifest {
    pub fn new(
        run_id: String,
        project_id: String,
        source_url: String,
        hardware_profile: String,
    ) -> Self {
        let now = iso_now();
        Self {
            run_id,
            project_id,
            source_url,
            video_id: None,
            status: RunStatus::Created,
            created_at: now.clone(),
            updated_at: now,
            hardware_profile,
            stages: Vec::new(),
            artifacts: Vec::new(),
        }
    }

    pub fn touch(&mut self) {
        self.updated_at = iso_now();
    }
}

pub fn iso_now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format_unix_secs(secs)
}

fn format_unix_secs(secs: u64) -> String {
    let days_since_epoch = secs / 86400;
    let time_of_day = secs % 86400;
    let h = time_of_day / 3600;
    let m = (time_of_day % 3600) / 60;
    let s = time_of_day % 60;
    let (y, mo, d) = days_to_ymd(days_since_epoch);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{m:02}:{s:02}Z")
}

fn days_to_ymd(mut days: u64) -> (u32, u32, u32) {
    let mut year = 1970u32;
    loop {
        let days_in_year = if is_leap(year) { 366 } else { 365 };
        if days < days_in_year {
            break;
        }
        days -= days_in_year;
        year += 1;
    }
    let month_days: [u64; 12] = [
        31,
        if is_leap(year) { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let mut month = 1u32;
    for md in &month_days {
        if days < *md {
            break;
        }
        days -= md;
        month += 1;
    }
    (year, month, days as u32 + 1)
}

fn is_leap(y: u32) -> bool {
    y.is_multiple_of(400) || (y.is_multiple_of(4) && !y.is_multiple_of(100))
}

// ── SQLite schema ─────────────────────────────────────────────────────────────

pub const SQL_CREATE_PROJECTS: &str = r#"
CREATE TABLE IF NOT EXISTS projects (
    id              TEXT PRIMARY KEY,
    name            TEXT NOT NULL,
    description     TEXT,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);
"#;

pub const SQL_CREATE_RUNS: &str = r#"
CREATE TABLE IF NOT EXISTS runs (
    id              TEXT PRIMARY KEY,
    project_id      TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    source_url      TEXT NOT NULL,
    video_id        TEXT,
    status          TEXT NOT NULL DEFAULT 'created',
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL,
    hardware_profile TEXT NOT NULL,
    config_json     TEXT
);
"#;

pub const SQL_CREATE_STAGES: &str = r#"
CREATE TABLE IF NOT EXISTS stages (
    id              TEXT PRIMARY KEY,
    run_id          TEXT NOT NULL REFERENCES runs(id) ON DELETE CASCADE,
    stage_name      TEXT NOT NULL,
    status          TEXT NOT NULL DEFAULT 'pending',
    started_at      TEXT,
    completed_at    TEXT,
    error           TEXT
);
"#;

pub const SQL_CREATE_ARTIFACTS: &str = r#"
CREATE TABLE IF NOT EXISTS artifacts (
    id              TEXT PRIMARY KEY,
    run_id          TEXT NOT NULL REFERENCES runs(id) ON DELETE CASCADE,
    stage_id        TEXT REFERENCES stages(id),
    artifact_type   TEXT NOT NULL,
    path            TEXT NOT NULL,
    size_bytes      INTEGER,
    checksum        TEXT
);
"#;

pub const SQL_CREATE_MODELS: &str = r#"
CREATE TABLE IF NOT EXISTS models (
    id              TEXT PRIMARY KEY,
    name            TEXT NOT NULL,
    version         TEXT NOT NULL,
    path            TEXT NOT NULL,
    profile         TEXT NOT NULL,
    checksum        TEXT,
    downloaded_at   TEXT NOT NULL
);
"#;

pub const SQL_CREATE_TRANSCRIPT_SEGMENTS: &str = r#"
CREATE TABLE IF NOT EXISTS transcript_segments (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    run_id          TEXT NOT NULL REFERENCES runs(id) ON DELETE CASCADE,
    start_secs      REAL NOT NULL,
    end_secs        REAL NOT NULL,
    text            TEXT NOT NULL
);

CREATE VIRTUAL TABLE IF NOT EXISTS transcript_fts
    USING fts5(text, content=transcript_segments, content_rowid=id);
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_new_has_created_status() {
        let m = RunManifest::new(
            "r1".into(),
            "my-project".into(),
            "https://example.com/v".into(),
            "low".into(),
        );
        assert_eq!(m.status, RunStatus::Created);
        assert_eq!(m.run_id, "r1");
        assert_eq!(m.project_id, "my-project");
        assert!(m.video_id.is_none());
    }

    #[test]
    fn project_manifest_new() {
        let p = ProjectManifest::new("my-project".into(), "My Project".into());
        assert_eq!(p.project_id, "my-project");
        assert_eq!(p.run_count, 0);
        assert_eq!(p.video_count, 0);
    }

    #[test]
    fn iso_now_produces_valid_format() {
        let ts = iso_now();
        assert!(ts.ends_with('Z'), "timestamp should end with Z: {ts}");
        assert_eq!(ts.len(), 20, "timestamp should be 20 chars: {ts}");
    }

    #[test]
    fn run_status_serialises() {
        let s = serde_json::to_string(&RunStatus::Completed).unwrap();
        assert_eq!(s, r#""completed""#);
    }

    #[test]
    fn is_leap_year_correct() {
        assert!(is_leap(2000));
        assert!(is_leap(2024));
        assert!(!is_leap(1900));
        assert!(!is_leap(2023));
    }
}
