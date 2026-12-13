use std::time::Duration;

/// Configuration for exponential backoff retries.
#[derive(Debug, Clone)]
pub struct RetryConfig {
    /// Maximum number of attempts (1 = no retry).
    pub max_attempts: u32,
    /// Initial backoff interval.
    pub initial_interval: Duration,
    /// Maximum backoff interval.
    pub max_interval: Duration,
    /// Multiplier applied after each attempt.
    pub multiplier: f64,
}

impl Default for RetryConfig {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            initial_interval: Duration::from_millis(500),
            max_interval: Duration::from_secs(30),
            multiplier: 2.0,
        }
    }
}

impl RetryConfig {
    /// Compute the backoff duration for a given attempt number (0-indexed).
    pub fn backoff_for(&self, attempt: u32) -> Duration {
        let millis =
            self.initial_interval.as_millis() as f64 * self.multiplier.powi(attempt as i32);
        let capped = millis.min(self.max_interval.as_millis() as f64) as u64;
        Duration::from_millis(capped)
    }
}

/// Run an async operation with exponential backoff retries.
///
/// Returns the first `Ok` result or the last `Err` after all attempts.
pub async fn with_retry<F, Fut, T, E>(config: &RetryConfig, mut op: F) -> Result<T, E>
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = Result<T, E>>,
    E: std::fmt::Debug,
{
    let mut last_err = None;
    for attempt in 0..config.max_attempts {
        match op().await {
            Ok(val) => return Ok(val),
            Err(e) => {
                last_err = Some(e);
                if attempt + 1 < config.max_attempts {
                    let delay = config.backoff_for(attempt);
                    tokio::time::sleep(delay).await;
                }
            }
        }
    }
    Err(last_err.expect("at least one attempt"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::Arc;

    #[test]
    fn backoff_doubles_each_attempt() {
        let cfg = RetryConfig {
            max_attempts: 4,
            initial_interval: Duration::from_millis(100),
            max_interval: Duration::from_secs(60),
            multiplier: 2.0,
        };
        assert_eq!(cfg.backoff_for(0), Duration::from_millis(100));
        assert_eq!(cfg.backoff_for(1), Duration::from_millis(200));
        assert_eq!(cfg.backoff_for(2), Duration::from_millis(400));
    }

    #[test]
    fn backoff_caps_at_max_interval() {
        let cfg = RetryConfig {
            max_attempts: 10,
            initial_interval: Duration::from_millis(500),
            max_interval: Duration::from_millis(1000),
            multiplier: 10.0,
        };
        assert!(cfg.backoff_for(5) <= Duration::from_millis(1000));
    }

    #[tokio::test]
    async fn retries_until_success() {
        let counter = Arc::new(AtomicU32::new(0));
        let cfg = RetryConfig {
            max_attempts: 3,
            initial_interval: Duration::from_millis(1),
            max_interval: Duration::from_millis(10),
            multiplier: 1.0,
        };
        let c = counter.clone();
        let result: Result<u32, &str> = with_retry(&cfg, || {
            let c = c.clone();
            async move {
                let n = c.fetch_add(1, Ordering::SeqCst);
                if n < 2 {
                    Err("not yet")
                } else {
                    Ok(n)
                }
            }
        })
        .await;
        assert!(result.is_ok());
        assert_eq!(counter.load(Ordering::SeqCst), 3);
    }
}
