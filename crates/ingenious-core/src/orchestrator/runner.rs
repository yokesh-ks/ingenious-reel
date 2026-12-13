use anyhow::{anyhow, Result};
use std::collections::HashSet;
use tokio_util::sync::CancellationToken;

use ingenious_skills::{OrchestrateOutput, VideoOrchestrator, WorkflowSpec};

use super::{executor::execute, intent::parse, planner::WorkflowDag, retry::RetryConfig};

/// Minimal orchestrator that plans and validates a workflow DAG without
/// running external processes (external integration is tested end-to-end).
#[derive(Default)]
pub struct WorkflowRunner {
    pub retry_cfg: RetryConfig,
}

impl VideoOrchestrator for WorkflowRunner {
    async fn resume(&self, _run_id: &str) -> Result<OrchestrateOutput> {
        // Resume looks up the run manifest and re-executes pending stages.
        // Full implementation requires RunManager integration.
        Err(anyhow!(
            "resume requires a RunManager; wire one in to use this"
        ))
    }

    async fn run(&self, _url: &str, spec: &WorkflowSpec) -> Result<OrchestrateOutput> {
        let stages = parse(spec);
        let dag = WorkflowDag::from_stages(&stages);
        let cancel = CancellationToken::new();
        let skip: HashSet<String> = HashSet::new();

        // Validate DAG (toposort check) before running.
        let _order = dag.topological_order();

        let results = execute(&dag, &skip, &cancel, &self.retry_cfg, |stage| {
            let stage_name = stage.name().to_owned();
            async move {
                // Stub: real execution delegates to individual skill impls.
                tracing::info!(stage = %stage_name, "executing stage");
                Ok(())
            }
        })
        .await;

        let failed: Vec<_> = results.iter().filter(|r| !r.success).collect();
        if let Some(f) = failed.first() {
            return Err(anyhow!(
                "stage '{}' failed: {}",
                f.stage,
                f.error.as_deref().unwrap_or("unknown error")
            ));
        }

        Ok(OrchestrateOutput {
            run_id: uuid::Uuid::new_v4().to_string(),
            report_path: None,
            download: None,
            transcription: None,
            analysis: None,
            intelligence: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ingenious_skills::{DetailLevel, TranscriptFormat};

    fn default_spec() -> WorkflowSpec {
        WorkflowSpec {
            include_download: true,
            include_transcription: false,
            include_analysis: false,
            include_intelligence: false,
            detail: DetailLevel::Minimal,
            transcript_formats: vec![TranscriptFormat::Txt],
        }
    }

    #[tokio::test]
    async fn runner_returns_ok_for_valid_spec() {
        let runner = WorkflowRunner::default();
        let result = runner
            .run("https://example.com/video", &default_spec())
            .await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn runner_generates_unique_run_ids() {
        let runner = WorkflowRunner::default();
        let a = runner
            .run("https://example.com/v1", &default_spec())
            .await
            .unwrap();
        let b = runner
            .run("https://example.com/v2", &default_spec())
            .await
            .unwrap();
        assert_ne!(a.run_id, b.run_id);
    }
}
