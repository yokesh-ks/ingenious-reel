// SQLite database layer: connection, migration, and run/stage/artifact CRUD.
// ADR-004: SQLite for structured metadata; filesystem for large artefacts.

use crate::error::DatabaseError;
use crate::manifest::{
    ArtifactRef, RunManifest, RunStatus, StageRecord, StageStatus, SQL_CREATE_ARTIFACTS,
    SQL_CREATE_MODELS, SQL_CREATE_PROJECTS, SQL_CREATE_RUNS, SQL_CREATE_STAGES,
    SQL_CREATE_TRANSCRIPT_SEGMENTS,
};
use sqlx::{sqlite::SqliteConnectOptions, Pool, Row, Sqlite, SqlitePool};
use std::path::Path;

pub struct Database {
    pool: Pool<Sqlite>,
}

impl Database {
    /// Open (or create) the SQLite database at `db_path` and run migrations.
    pub async fn open(db_path: &Path) -> Result<Self, DatabaseError> {
        let opts = SqliteConnectOptions::new()
            .filename(db_path)
            .create_if_missing(true);
        let pool = SqlitePool::connect_with(opts).await?;
        let db = Self { pool };
        db.migrate().await?;
        Ok(db)
    }

    /// Open an in-memory SQLite database (for tests).
    #[cfg(test)]
    pub async fn open_memory() -> Result<Self, DatabaseError> {
        use sqlx::sqlite::SqliteConnectOptions;
        use std::str::FromStr;
        let opts = SqliteConnectOptions::from_str("sqlite::memory:").unwrap();
        let pool = SqlitePool::connect_with(opts).await?;
        let db = Self { pool };
        db.migrate().await?;
        Ok(db)
    }

    async fn migrate(&self) -> Result<(), DatabaseError> {
        for sql in [
            SQL_CREATE_PROJECTS,
            SQL_CREATE_RUNS,
            SQL_CREATE_STAGES,
            SQL_CREATE_ARTIFACTS,
            SQL_CREATE_MODELS,
        ] {
            sqlx::query(sql).execute(&self.pool).await?;
        }
        // FTS5 virtual table — execute separately since it contains two statements.
        for stmt in SQL_CREATE_TRANSCRIPT_SEGMENTS.split(';') {
            let s = stmt.trim();
            if !s.is_empty() {
                sqlx::query(s).execute(&self.pool).await?;
            }
        }
        Ok(())
    }

    // ── Project CRUD ──────────────────────────────────────────────────────────

    /// Upsert a project row (insert if not exists, ignore if already present).
    pub async fn ensure_project(&self, project_id: &str, name: &str) -> Result<(), DatabaseError> {
        let now = crate::manifest::iso_now();
        sqlx::query(
            "INSERT INTO projects (id, name, created_at, updated_at) VALUES (?, ?, ?, ?)\n             ON CONFLICT(id) DO NOTHING",
        )
        .bind(project_id)
        .bind(name)
        .bind(&now)
        .bind(&now)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    // ── Run CRUD ──────────────────────────────────────────────────────────────

    pub async fn insert_run(&self, m: &RunManifest) -> Result<(), DatabaseError> {
        sqlx::query(
            "INSERT INTO runs (id, project_id, source_url, video_id, status, created_at, updated_at, hardware_profile)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&m.run_id)
        .bind(&m.project_id)
        .bind(&m.source_url)
        .bind(&m.video_id)
        .bind(m.status.to_string())
        .bind(&m.created_at)
        .bind(&m.updated_at)
        .bind(&m.hardware_profile)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn update_run_status(
        &self,
        run_id: &str,
        status: &RunStatus,
        updated_at: &str,
    ) -> Result<(), DatabaseError> {
        sqlx::query("UPDATE runs SET status = ?, updated_at = ? WHERE id = ?")
            .bind(status.to_string())
            .bind(updated_at)
            .bind(run_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn get_run(&self, run_id: &str) -> Result<Option<RunManifest>, DatabaseError> {
        let row = sqlx::query(
            "SELECT id, project_id, source_url, video_id, status, created_at, updated_at, hardware_profile
             FROM runs WHERE id = ?",
        )
        .bind(run_id)
        .fetch_optional(&self.pool)
        .await?;

        let Some(row) = row else { return Ok(None) };

        let status_str: String = row.try_get("status").unwrap_or_default();
        let status = parse_run_status(&status_str);
        let stages = self.get_stages(run_id).await?;
        let artifacts = self.get_artifacts(run_id).await?;

        Ok(Some(RunManifest {
            run_id: row.try_get("id").unwrap_or_default(),
            project_id: row.try_get("project_id").unwrap_or_default(),
            source_url: row.try_get("source_url").unwrap_or_default(),
            video_id: row.try_get("video_id").ok().flatten(),
            status,
            created_at: row.try_get("created_at").unwrap_or_default(),
            updated_at: row.try_get("updated_at").unwrap_or_default(),
            hardware_profile: row.try_get("hardware_profile").unwrap_or_default(),
            stages,
            artifacts,
        }))
    }

    // ── Stage CRUD ────────────────────────────────────────────────────────────

    pub async fn upsert_stage(
        &self,
        run_id: &str,
        stage: &StageRecord,
    ) -> Result<(), DatabaseError> {
        sqlx::query(
            "INSERT INTO stages (id, run_id, stage_name, status, started_at, completed_at, error)
             VALUES (?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT(id) DO UPDATE SET
               status = excluded.status,
               started_at = excluded.started_at,
               completed_at = excluded.completed_at,
               error = excluded.error",
        )
        .bind(&stage.stage_id)
        .bind(run_id)
        .bind(&stage.stage_name)
        .bind(stage_status_str(&stage.status))
        .bind(&stage.started_at)
        .bind(&stage.completed_at)
        .bind(&stage.error)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn get_stages(&self, run_id: &str) -> Result<Vec<StageRecord>, DatabaseError> {
        let rows = sqlx::query(
            "SELECT id, stage_name, status, started_at, completed_at, error FROM stages WHERE run_id = ?",
        )
        .bind(run_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| StageRecord {
                stage_id: r.try_get("id").unwrap_or_default(),
                stage_name: r.try_get("stage_name").unwrap_or_default(),
                status: parse_stage_status(r.try_get("status").unwrap_or("")),
                started_at: r.try_get("started_at").ok(),
                completed_at: r.try_get("completed_at").ok(),
                error: r.try_get("error").ok(),
            })
            .collect())
    }

    // ── Artifact CRUD ─────────────────────────────────────────────────────────

    pub async fn insert_artifact(
        &self,
        run_id: &str,
        stage_id: Option<&str>,
        artifact: &ArtifactRef,
    ) -> Result<(), DatabaseError> {
        sqlx::query(
            "INSERT INTO artifacts (id, run_id, stage_id, artifact_type, path, size_bytes, checksum)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&artifact.artifact_id)
        .bind(run_id)
        .bind(stage_id)
        .bind(&artifact.artifact_type)
        .bind(&artifact.path)
        .bind(artifact.size_bytes.map(|n| n as i64))
        .bind(&artifact.checksum)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn get_artifacts(&self, run_id: &str) -> Result<Vec<ArtifactRef>, DatabaseError> {
        let rows = sqlx::query(
            "SELECT id, artifact_type, path, size_bytes, checksum FROM artifacts WHERE run_id = ?",
        )
        .bind(run_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| ArtifactRef {
                artifact_id: r.try_get("id").unwrap_or_default(),
                artifact_type: r.try_get("artifact_type").unwrap_or_default(),
                path: r.try_get("path").unwrap_or_default(),
                size_bytes: r
                    .try_get::<Option<i64>, _>("size_bytes")
                    .ok()
                    .flatten()
                    .map(|n| n as u64),
                checksum: r.try_get("checksum").ok(),
            })
            .collect())
    }

    // ── Transcript FTS ────────────────────────────────────────────────────────

    pub async fn insert_transcript_segment(
        &self,
        run_id: &str,
        start_secs: f64,
        end_secs: f64,
        text: &str,
    ) -> Result<(), DatabaseError> {
        sqlx::query(
            "INSERT INTO transcript_segments (run_id, start_secs, end_secs, text)
             VALUES (?, ?, ?, ?)",
        )
        .bind(run_id)
        .bind(start_secs)
        .bind(end_secs)
        .bind(text)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub fn pool(&self) -> &Pool<Sqlite> {
        &self.pool
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn parse_run_status(s: &str) -> RunStatus {
    match s {
        "downloading" => RunStatus::Downloading,
        "downloaded" => RunStatus::Downloaded,
        "extracting_audio" => RunStatus::ExtractingAudio,
        "transcribing" => RunStatus::Transcribing,
        "transcribed" => RunStatus::Transcribed,
        "analyzing" => RunStatus::Analyzing,
        "analyzed" => RunStatus::Analyzed,
        "generating_intelligence" => RunStatus::GeneratingIntelligence,
        "completed" => RunStatus::Completed,
        "failed" => RunStatus::Failed,
        "cancelled" => RunStatus::Cancelled,
        _ => RunStatus::Created,
    }
}

fn parse_stage_status(s: &str) -> StageStatus {
    match s {
        "running" => StageStatus::Running,
        "completed" => StageStatus::Completed,
        "failed" => StageStatus::Failed,
        "skipped" => StageStatus::Skipped,
        _ => StageStatus::Pending,
    }
}

fn stage_status_str(s: &StageStatus) -> &'static str {
    match s {
        StageStatus::Pending => "pending",
        StageStatus::Running => "running",
        StageStatus::Completed => "completed",
        StageStatus::Failed => "failed",
        StageStatus::Skipped => "skipped",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn open_test_db() -> Database {
        Database::open_memory().await.unwrap()
    }

    async fn project_row(db: &Database) {
        sqlx::query("INSERT INTO projects (id, name, created_at, updated_at) VALUES ('default', 'Default', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')").execute(&db.pool).await.unwrap();
    }

    #[tokio::test]
    async fn migration_creates_tables() {
        let db = open_test_db().await;
        project_row(&db).await;
        let m = RunManifest::new(
            "r1".into(),
            "default".into(),
            "https://x.com".into(),
            "low".into(),
        );
        db.insert_run(&m).await.unwrap();
    }

    #[tokio::test]
    async fn run_insert_and_get() {
        let db = open_test_db().await;
        project_row(&db).await;
        let m = RunManifest::new(
            "r2".into(),
            "default".into(),
            "https://example.com/v".into(),
            "medium".into(),
        );
        db.insert_run(&m).await.unwrap();
        let fetched = db.get_run("r2").await.unwrap().unwrap();
        assert_eq!(fetched.run_id, "r2");
        assert_eq!(fetched.project_id, "default");
        assert_eq!(fetched.hardware_profile, "medium");
        assert_eq!(fetched.status, RunStatus::Created);
    }

    #[tokio::test]
    async fn stage_upsert_and_get() {
        let db = open_test_db().await;
        project_row(&db).await;
        let m = RunManifest::new(
            "r3".into(),
            "default".into(),
            "https://x.com".into(),
            "high".into(),
        );
        db.insert_run(&m).await.unwrap();

        let stage = StageRecord {
            stage_id: "s1".into(),
            stage_name: "download".into(),
            status: StageStatus::Completed,
            started_at: Some("2026-01-01T00:00:00Z".into()),
            completed_at: Some("2026-01-01T00:01:00Z".into()),
            error: None,
        };
        db.upsert_stage("r3", &stage).await.unwrap();
        let stages = db.get_stages("r3").await.unwrap();
        assert_eq!(stages.len(), 1);
        assert_eq!(stages[0].stage_name, "download");
        assert_eq!(stages[0].status, StageStatus::Completed);
    }

    #[tokio::test]
    async fn artifact_insert_and_get() {
        let db = open_test_db().await;
        project_row(&db).await;
        let m = RunManifest::new(
            "r4".into(),
            "default".into(),
            "https://x.com".into(),
            "low".into(),
        );
        db.insert_run(&m).await.unwrap();

        let art = ArtifactRef {
            artifact_id: "a1".into(),
            artifact_type: "video".into(),
            path: "/projects/default/assets/videos/file.mp4".into(),
            size_bytes: Some(1024 * 1024),
            checksum: None,
        };
        db.insert_artifact("r4", None, &art).await.unwrap();
        let arts = db.get_artifacts("r4").await.unwrap();
        assert_eq!(arts.len(), 1);
        assert_eq!(arts[0].artifact_type, "video");
    }
}
