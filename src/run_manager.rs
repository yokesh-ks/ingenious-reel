// RunManager: run creation, lifecycle state machine, and manifest persistence.

use crate::db::Database;
use crate::error::InfrastructureError;
use crate::manifest::{iso_now, ArtifactRef, RunManifest, RunStatus, StageRecord, StageStatus};
use crate::storage::StorageManager;
use uuid::Uuid;

pub struct RunManager {
    storage: StorageManager,
    db: Database,
}

impl RunManager {
    pub fn new(storage: StorageManager, db: Database) -> Self {
        Self { storage, db }
    }

    /// Create a new run under a project: assign UUID, write SQLite record,
    /// create directories, write manifest.
    pub async fn create_run(
        &self,
        project_id: &str,
        source_url: &str,
        hardware_profile: &str,
    ) -> Result<RunManifest, InfrastructureError> {
        let run_id = Uuid::new_v4().to_string();
        let manifest = RunManifest::new(
            run_id.clone(),
            project_id.to_owned(),
            source_url.to_owned(),
            hardware_profile.to_owned(),
        );

        self.db.ensure_project(project_id, project_id).await?;
        self.db.insert_run(&manifest).await?;
        self.storage.create_project_dirs(project_id)?;
        self.storage.create_run_dirs(project_id, &run_id)?;
        self.storage.write_manifest(&manifest)?;

        tracing::info!(run_id, project_id, "created run");
        Ok(manifest)
    }

    /// Transition a run to a new status, persisting to SQLite and manifest.json.
    pub async fn set_status(
        &self,
        manifest: &mut RunManifest,
        status: RunStatus,
    ) -> Result<(), InfrastructureError> {
        manifest.status = status;
        manifest.touch();
        self.db
            .update_run_status(&manifest.run_id, &manifest.status, &manifest.updated_at)
            .await?;
        self.storage.write_manifest(manifest)?;
        tracing::debug!(run_id = manifest.run_id, status = %manifest.status, "run status updated");
        Ok(())
    }

    /// Record a stage transition.
    pub async fn upsert_stage(
        &self,
        manifest: &mut RunManifest,
        stage: StageRecord,
    ) -> Result<(), InfrastructureError> {
        self.db.upsert_stage(&manifest.run_id, &stage).await?;
        if let Some(existing) = manifest
            .stages
            .iter_mut()
            .find(|s| s.stage_id == stage.stage_id)
        {
            *existing = stage;
        } else {
            manifest.stages.push(stage);
        }
        self.storage.write_manifest(manifest)?;
        Ok(())
    }

    /// Register an artifact in SQLite and the manifest snapshot.
    pub async fn add_artifact(
        &self,
        manifest: &mut RunManifest,
        stage_id: Option<&str>,
        artifact: ArtifactRef,
    ) -> Result<(), InfrastructureError> {
        self.db
            .insert_artifact(&manifest.run_id, stage_id, &artifact)
            .await?;
        manifest.artifacts.push(artifact);
        self.storage.write_manifest(manifest)?;
        Ok(())
    }

    /// Load a run manifest from SQLite (for resume).
    pub async fn load_run(&self, run_id: &str) -> Result<Option<RunManifest>, InfrastructureError> {
        Ok(self.db.get_run(run_id).await?)
    }

    // ── Stage helpers ─────────────────────────────────────────────────────────

    pub fn stage_started(stage_id: &str, name: &str) -> StageRecord {
        StageRecord {
            stage_id: stage_id.to_owned(),
            stage_name: name.to_owned(),
            status: StageStatus::Running,
            started_at: Some(iso_now()),
            completed_at: None,
            error: None,
        }
    }

    pub fn stage_completed(mut stage: StageRecord) -> StageRecord {
        stage.status = StageStatus::Completed;
        stage.completed_at = Some(iso_now());
        stage
    }

    pub fn stage_failed(mut stage: StageRecord, error: &str) -> StageRecord {
        stage.status = StageStatus::Failed;
        stage.completed_at = Some(iso_now());
        stage.error = Some(error.to_owned());
        stage
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform_config::PlatformConfig;
    use tempfile::tempdir;

    async fn make_manager(tmp: &std::path::Path) -> RunManager {
        let data_dir = tmp.join("data");
        let cfg = PlatformConfig {
            data_dir: data_dir.clone(),
            models: crate::platform_config::ModelsConfig {
                dir: data_dir.join("models"),
            },
            projects: crate::platform_config::ProjectsConfig {
                dir: data_dir.join("projects"),
                keep_days: 30,
            },
            log_level: "warn".into(),
        };

        let storage = StorageManager::from_config(&cfg);
        storage.init().unwrap();

        let db = Database::open(&cfg.db_path()).await.unwrap();
        RunManager::new(storage, db)
    }

    #[tokio::test]
    async fn create_run_persists_manifest() {
        let tmp = tempdir().unwrap();
        let rm = make_manager(tmp.path()).await;
        let m = rm
            .create_run("default", "https://x.com/v", "low")
            .await
            .unwrap();
        assert!(!m.run_id.is_empty());
        assert_eq!(m.project_id, "default");
        assert_eq!(m.status, RunStatus::Created);
        let path = tmp
            .path()
            .join("data/projects/default/runs")
            .join(&m.run_id)
            .join("manifest.json");
        assert!(path.exists(), "manifest.json should be written");
    }

    #[tokio::test]
    async fn set_status_updates_db_and_file() {
        let tmp = tempdir().unwrap();
        let rm = make_manager(tmp.path()).await;
        let mut m = rm
            .create_run("default", "https://x.com/v", "low")
            .await
            .unwrap();
        rm.set_status(&mut m, RunStatus::Downloading).await.unwrap();
        assert_eq!(m.status, RunStatus::Downloading);

        let loaded = rm.load_run(&m.run_id).await.unwrap().unwrap();
        assert_eq!(loaded.status, RunStatus::Downloading);
    }

    #[test]
    fn stage_helpers_set_correct_status() {
        let started = RunManager::stage_started("s1", "download");
        assert_eq!(started.status, StageStatus::Running);
        assert!(started.started_at.is_some());

        let done = RunManager::stage_completed(started.clone());
        assert_eq!(done.status, StageStatus::Completed);
        assert!(done.completed_at.is_some());

        let failed = RunManager::stage_failed(started, "network error");
        assert_eq!(failed.status, StageStatus::Failed);
        assert_eq!(failed.error.as_deref(), Some("network error"));
    }
}
