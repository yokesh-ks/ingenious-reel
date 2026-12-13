use std::collections::HashSet;

use tokio_util::sync::CancellationToken;

use super::intent::Stage;
use super::planner::WorkflowDag;
use super::retry::{with_retry, RetryConfig};

/// Result of a single stage execution.
#[derive(Debug)]
pub struct StageResult {
    pub stage: String,
    pub success: bool,
    pub error: Option<String>,
}

/// Executes all stages in the DAG's topological order.
///
/// Each stage is passed to `run_stage`. Stages whose names appear in
/// `skip` are recorded as skipped without calling `run_stage`.
/// The executor stops on first unrecoverable failure (after retries).
pub async fn execute<F, Fut>(
    dag: &WorkflowDag,
    skip: &HashSet<String>,
    cancel: &CancellationToken,
    retry_cfg: &RetryConfig,
    mut run_stage: F,
) -> Vec<StageResult>
where
    F: FnMut(&Stage) -> Fut,
    Fut: std::future::Future<Output = anyhow::Result<()>>,
{
    let mut results = Vec::new();

    for stage in dag.topological_order() {
        if cancel.is_cancelled() {
            break;
        }

        if skip.contains(stage.name()) {
            results.push(StageResult {
                stage: stage.name().to_owned(),
                success: true,
                error: None,
            });
            continue;
        }

        let outcome = with_retry(retry_cfg, || run_stage(stage)).await;
        match outcome {
            Ok(()) => results.push(StageResult {
                stage: stage.name().to_owned(),
                success: true,
                error: None,
            }),
            Err(e) => {
                results.push(StageResult {
                    stage: stage.name().to_owned(),
                    success: false,
                    error: Some(e.to_string()),
                });
                // Stop execution on failure.
                break;
            }
        }
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::orchestrator::intent::Stage;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::Arc;
    use std::time::Duration;

    fn fast_retry() -> RetryConfig {
        RetryConfig {
            max_attempts: 1,
            initial_interval: Duration::from_millis(1),
            max_interval: Duration::from_millis(1),
            multiplier: 1.0,
        }
    }

    #[tokio::test]
    async fn executes_all_stages_in_order() {
        let stages = vec![Stage::Download, Stage::Transcribe, Stage::Analyze];
        let dag = WorkflowDag::from_stages(&stages);
        let skip = HashSet::new();
        let cancel = CancellationToken::new();
        let order: Arc<tokio::sync::Mutex<Vec<String>>> =
            Arc::new(tokio::sync::Mutex::new(Vec::new()));
        let o = order.clone();

        let results = execute(&dag, &skip, &cancel, &fast_retry(), |stage| {
            let o = o.clone();
            let name = stage.name().to_owned();
            async move {
                o.lock().await.push(name);
                Ok(())
            }
        })
        .await;

        assert_eq!(results.len(), 3);
        assert!(results.iter().all(|r| r.success));
        let order = order.lock().await;
        assert_eq!(order[0], "download");
        assert_eq!(order[2], "analyze");
    }

    #[tokio::test]
    async fn stops_on_first_failure() {
        let stages = vec![Stage::Download, Stage::Transcribe, Stage::Analyze];
        let dag = WorkflowDag::from_stages(&stages);
        let skip = HashSet::new();
        let cancel = CancellationToken::new();
        let call_count = Arc::new(AtomicU32::new(0));
        let cc = call_count.clone();

        let results = execute(&dag, &skip, &cancel, &fast_retry(), |_stage| {
            let cc = cc.clone();
            async move {
                let n = cc.fetch_add(1, Ordering::SeqCst);
                if n == 1 {
                    Err(anyhow::anyhow!("simulated failure"))
                } else {
                    Ok(())
                }
            }
        })
        .await;

        // download succeeds, transcribe fails → analyze never runs
        assert_eq!(results.len(), 2);
        assert!(results[0].success);
        assert!(!results[1].success);
        assert_eq!(call_count.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn skipped_stages_are_not_called() {
        let stages = vec![Stage::Download, Stage::Transcribe];
        let dag = WorkflowDag::from_stages(&stages);
        let mut skip = HashSet::new();
        skip.insert("download".to_owned());
        let cancel = CancellationToken::new();
        let called = Arc::new(AtomicU32::new(0));
        let c = called.clone();

        let results = execute(&dag, &skip, &cancel, &fast_retry(), |_stage| {
            let c = c.clone();
            async move {
                c.fetch_add(1, Ordering::SeqCst);
                Ok(())
            }
        })
        .await;

        // download is skipped (not called), transcribe is run
        assert_eq!(results.len(), 2);
        assert_eq!(called.load(Ordering::SeqCst), 1);
    }
}
