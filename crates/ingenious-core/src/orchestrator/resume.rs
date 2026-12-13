use std::collections::HashSet;

use ingenious_storage::manifest::{RunManifest, StageStatus};

use super::intent::Stage;

/// Determine which stages can be skipped because they already completed.
///
/// Returns a set of stage names that are marked `Completed` in the manifest.
pub fn completed_stages(manifest: &RunManifest) -> HashSet<String> {
    manifest
        .stages
        .iter()
        .filter(|s| s.status == StageStatus::Completed)
        .map(|s| s.stage_name.clone())
        .collect()
}

/// Filter a list of stages to only those that need to run.
///
/// A stage is skipped when `skip` contains its name.
pub fn pending_stages<'a>(stages: &'a [Stage], skip: &HashSet<String>) -> Vec<&'a Stage> {
    stages.iter().filter(|s| !skip.contains(s.name())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ingenious_storage::manifest::{RunManifest, RunStatus, StageRecord, StageStatus};

    fn manifest_with_completed(names: &[&str]) -> RunManifest {
        RunManifest {
            run_id: "test-run".into(),
            project_id: "default".into(),
            source_url: "https://example.com".into(),
            video_id: None,
            status: RunStatus::Analyzing,
            created_at: "2026-01-01T00:00:00Z".into(),
            updated_at: "2026-01-01T00:00:00Z".into(),
            hardware_profile: "medium".into(),
            stages: names
                .iter()
                .map(|n| StageRecord {
                    stage_id: n.to_string(),
                    stage_name: n.to_string(),
                    status: StageStatus::Completed,
                    started_at: None,
                    completed_at: None,
                    error: None,
                })
                .collect(),
            artifacts: vec![],
        }
    }

    #[test]
    fn completed_stages_returns_correct_set() {
        let m = manifest_with_completed(&["download", "transcribe"]);
        let done = completed_stages(&m);
        assert!(done.contains("download"));
        assert!(done.contains("transcribe"));
        assert!(!done.contains("analyze"));
    }

    #[test]
    fn pending_stages_excludes_completed() {
        let stages = vec![Stage::Download, Stage::Transcribe, Stage::Analyze];
        let mut skip = HashSet::new();
        skip.insert("download".to_owned());
        let pending = pending_stages(&stages, &skip);
        assert_eq!(pending.len(), 2);
        assert_eq!(pending[0], &Stage::Transcribe);
    }

    #[test]
    fn all_stages_pending_when_skip_empty() {
        let stages = vec![Stage::Download, Stage::Transcribe];
        let skip = HashSet::new();
        assert_eq!(pending_stages(&stages, &skip).len(), 2);
    }
}
