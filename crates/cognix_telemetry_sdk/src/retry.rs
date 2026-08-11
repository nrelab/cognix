use std::time::Duration;

/// Bounded exponential backoff policy used by callers when retrying failed batches.
///
/// Kept independent of any concrete async sleep function so callers can use
/// their runtime's timer (`tokio::time::sleep`, `cognixui::r#async::Timer`, etc.).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    pub max_retries: u32,
    pub initial_backoff: Duration,
    pub max_backoff: Duration,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: 3,
            initial_backoff: Duration::from_secs(1),
            max_backoff: Duration::from_secs(30),
        }
    }
}

impl RetryPolicy {
    /// Returns the delay to wait before retrying after `attempt` (0-indexed failure),
    /// or `None` once `max_retries` is exhausted.
    ///
    /// When the server supplies a `Retry-After` delay, it takes precedence as
    /// long as it does not exceed `max_backoff`.
    pub fn next_delay(&self, attempt: u32, retry_after: Option<Duration>) -> Option<Duration> {
        if attempt >= self.max_retries {
            return None;
        }

        if let Some(hint) = retry_after {
            return Some(hint.min(self.max_backoff));
        }

        let multiplier = 1u32.checked_shl(attempt).unwrap_or(u32::MAX);
        let backoff = self.initial_backoff.saturating_mul(multiplier);
        Some(backoff.min(self.max_backoff))
    }
}

#[cfg(test)]
#[path = "retry_tests.rs"]
mod tests;
