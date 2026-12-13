// StorageManager: project and run directory creation, path resolution, and cleanup.
//
// Layout:
// ```text
// {data_dir}/
//   ingenious-reel.db
//   models/
//   projects/
//     {project_slug}/
//       project.json
//       assets/
//         videos/        ← source video + .info.json (keyed by video ID)
//         audio/         ← extracted WAV (keyed by video ID)
//         captions/      ← subtitle files (keyed by video ID + language)
//       runs/
//         {run_id}/
//           manifest.json
//           run.log
//           frames/
//           transcripts/
//           report/
// ```

use crate::error::StorageError;
use std::path::{Path, PathBuf};

pub struct StorageManager {
    data_dir: PathBuf,
    models_dir: PathBuf,
    projects_dir: PathBuf,
}

impl StorageManager {
    pub fn new(data_dir: PathBuf, models_dir: PathBuf, projects_dir: PathBuf) -> Self {
        Self {
            data_dir,
            models_dir,
            projects_dir,
        }
    }

    pub fn from_config(cfg: &crate::platform_config::PlatformConfig) -> Self {
        Self::new(
            cfg.data_dir.clone(),
            cfg.models.dir.clone(),
            cfg.projects.dir.clone(),
        )
    }

    /// Create all top-level directories.
    pub fn init(&self) -> Result<(), StorageError> {
        for dir in [&self.data_dir, &self.models_dir, &self.projects_dir] {
            create_dir(dir)?;
        }
        Ok(())
    }

    // ── Project directories ───────────────────────────────────────────────────

    pub fn project_dir(&self, project_slug: &str) -> PathBuf {
        self.projects_dir.join(project_slug)
    }

    pub fn create_project_dirs(&self, project_slug: &str) -> Result<ProjectDirs, StorageError> {
        let base = self.project_dir(project_slug);
        let assets = base.join("assets");
        let dirs = ProjectDirs {
            base: base.clone(),
            assets: assets.clone(),
            videos: assets.join("videos"),
            audio: assets.join("audio"),
            captions: assets.join("captions"),
            runs: base.join("runs"),
        };
        for d in dirs.all() {
            create_dir(d)?;
        }
        Ok(dirs)
    }

    pub fn project_manifest_path(&self, project_slug: &str) -> PathBuf {
        self.project_dir(project_slug).join("project.json")
    }

    // ── Run directories ───────────────────────────────────────────────────────

    pub fn run_dir(&self, project_slug: &str, run_id: &str) -> PathBuf {
        self.project_dir(project_slug).join("runs").join(run_id)
    }

    pub fn create_run_dirs(
        &self,
        project_slug: &str,
        run_id: &str,
    ) -> Result<RunDirs, StorageError> {
        let base = self.run_dir(project_slug, run_id);
        let dirs = RunDirs {
            base: base.clone(),
            frames: base.join("frames"),
            transcripts: base.join("transcripts"),
            report: base.join("report"),
        };
        for d in dirs.all() {
            create_dir(d)?;
        }
        Ok(dirs)
    }

    pub fn manifest_path(&self, project_slug: &str, run_id: &str) -> PathBuf {
        self.run_dir(project_slug, run_id).join("manifest.json")
    }

    pub fn run_log_path(&self, project_slug: &str, run_id: &str) -> PathBuf {
        self.run_dir(project_slug, run_id).join("run.log")
    }

    // ── Manifest I/O ──────────────────────────────────────────────────────────

    pub fn write_manifest(
        &self,
        manifest: &crate::manifest::RunManifest,
    ) -> Result<(), StorageError> {
        let path = self.manifest_path(&manifest.project_id, &manifest.run_id);
        let json = serde_json::to_string_pretty(manifest).map_err(|e| StorageError::Write {
            path: path.clone(),
            source: std::io::Error::other(e),
        })?;
        std::fs::write(&path, json).map_err(|e| StorageError::Write { path, source: e })
    }

    pub fn read_manifest(
        &self,
        project_slug: &str,
        run_id: &str,
    ) -> Result<crate::manifest::RunManifest, StorageError> {
        let path = self.manifest_path(project_slug, run_id);
        let raw = std::fs::read_to_string(&path).map_err(|e| StorageError::Read {
            path: path.clone(),
            source: e,
        })?;
        serde_json::from_str(&raw).map_err(|e| StorageError::Read {
            path,
            source: std::io::Error::other(e),
        })
    }

    // ── Cleanup ───────────────────────────────────────────────────────────────

    pub fn delete_run(&self, project_slug: &str, run_id: &str) -> Result<(), StorageError> {
        let dir = self.run_dir(project_slug, run_id);
        if dir.exists() {
            std::fs::remove_dir_all(&dir).map_err(|e| StorageError::Write {
                path: dir,
                source: e,
            })?;
        }
        Ok(())
    }

    pub fn delete_project(&self, project_slug: &str) -> Result<(), StorageError> {
        let dir = self.project_dir(project_slug);
        if dir.exists() {
            std::fs::remove_dir_all(&dir).map_err(|e| StorageError::Write {
                path: dir,
                source: e,
            })?;
        }
        Ok(())
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    pub fn models_dir(&self) -> &Path {
        &self.models_dir
    }

    pub fn projects_dir(&self) -> &Path {
        &self.projects_dir
    }
}

/// Project-level filesystem paths (assets shared across all runs).
pub struct ProjectDirs {
    pub base: PathBuf,
    pub assets: PathBuf,
    pub videos: PathBuf,   // source video files + .info.json
    pub audio: PathBuf,    // extracted WAV files
    pub captions: PathBuf, // subtitle files
    pub runs: PathBuf,     // run subdirectories
}

impl ProjectDirs {
    fn all(&self) -> [&PathBuf; 6] {
        [
            &self.base,
            &self.assets,
            &self.videos,
            &self.audio,
            &self.captions,
            &self.runs,
        ]
    }
}

/// Run-level filesystem paths (output specific to one processing run).
pub struct RunDirs {
    pub base: PathBuf,
    pub frames: PathBuf,
    pub transcripts: PathBuf,
    pub report: PathBuf,
}

impl RunDirs {
    fn all(&self) -> [&PathBuf; 4] {
        [&self.base, &self.frames, &self.transcripts, &self.report]
    }
}

fn create_dir(path: &Path) -> Result<(), StorageError> {
    std::fs::create_dir_all(path).map_err(|e| StorageError::CreateDir {
        path: path.to_owned(),
        source: e,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn make_storage(tmp: &std::path::Path) -> StorageManager {
        StorageManager::new(
            tmp.join("data"),
            tmp.join("data/models"),
            tmp.join("data/projects"),
        )
    }

    #[test]
    fn init_creates_directories() {
        let tmp = tempdir().unwrap();
        let sm = make_storage(tmp.path());
        sm.init().unwrap();
        assert!(tmp.path().join("data").exists());
        assert!(tmp.path().join("data/models").exists());
        assert!(tmp.path().join("data/projects").exists());
    }

    #[test]
    fn create_project_dirs_creates_asset_subdirs() {
        let tmp = tempdir().unwrap();
        let sm = make_storage(tmp.path());
        sm.init().unwrap();
        let dirs = sm.create_project_dirs("my-project").unwrap();
        assert!(dirs.videos.exists());
        assert!(dirs.audio.exists());
        assert!(dirs.captions.exists());
        assert!(dirs.runs.exists());
    }

    #[test]
    fn create_run_dirs_creates_all_subdirs() {
        let tmp = tempdir().unwrap();
        let sm = make_storage(tmp.path());
        sm.init().unwrap();
        sm.create_project_dirs("my-project").unwrap();
        let dirs = sm.create_run_dirs("my-project", "run-001").unwrap();
        assert!(dirs.frames.exists());
        assert!(dirs.transcripts.exists());
        assert!(dirs.report.exists());
    }

    #[test]
    fn run_dir_is_nested_under_project() {
        let tmp = tempdir().unwrap();
        let sm = make_storage(tmp.path());
        let run_dir = sm.run_dir("my-project", "run-001");
        assert!(run_dir.to_str().unwrap().contains("my-project"));
        assert!(run_dir.to_str().unwrap().contains("run-001"));
    }

    #[test]
    fn manifest_roundtrip() {
        let tmp = tempdir().unwrap();
        let sm = make_storage(tmp.path());
        sm.init().unwrap();
        sm.create_project_dirs("my-project").unwrap();
        sm.create_run_dirs("my-project", "r1").unwrap();

        let m = crate::manifest::RunManifest::new(
            "r1".into(),
            "my-project".into(),
            "https://x.com/v".into(),
            "low".into(),
        );
        sm.write_manifest(&m).unwrap();
        let back = sm.read_manifest("my-project", "r1").unwrap();
        assert_eq!(back.run_id, "r1");
        assert_eq!(back.project_id, "my-project");
        assert_eq!(back.source_url, "https://x.com/v");
    }
}
