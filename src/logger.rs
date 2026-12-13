// Logging setup: tracing + tracing-subscriber, optional run-scoped log file.

use std::path::Path;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

/// Initialise global tracing subscriber.
/// Call once at process start before any logging occurs.
/// `level_override` takes precedence over the `RUST_LOG` env var.
pub fn init(level_override: Option<&str>) {
    let filter = if let Some(lvl) = level_override {
        EnvFilter::new(lvl)
    } else {
        EnvFilter::from_default_env()
    };

    let _ = tracing_subscriber::registry()
        .with(fmt::layer().with_target(false).compact())
        .with(filter)
        .try_init();
}

/// Initialise tracing with an additional file appender for a specific run.
/// Returns a guard that must be kept alive for the duration of the run;
/// dropping it flushes and closes the log file.
pub fn init_with_run_log(
    level_override: Option<&str>,
    log_path: &Path,
) -> anyhow::Result<tracing_appender::non_blocking::WorkerGuard> {
    let dir = log_path.parent().unwrap_or(Path::new("."));
    let file = log_path
        .file_name()
        .and_then(|f| f.to_str())
        .unwrap_or("run.log");

    let appender = tracing_appender::rolling::never(dir, file);
    let (non_blocking, guard) = tracing_appender::non_blocking(appender);

    let filter = if let Some(lvl) = level_override {
        EnvFilter::new(lvl)
    } else {
        EnvFilter::from_default_env()
    };

    let _ = tracing_subscriber::registry()
        .with(fmt::layer().with_target(false).compact())
        .with(fmt::layer().with_ansi(false).with_writer(non_blocking))
        .with(filter)
        .try_init();

    Ok(guard)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_does_not_panic() {
        // try_init is used internally, so a second call is a no-op rather than panic.
        init(Some("warn"));
        init(Some("info"));
    }
}
