use crate::error::TelemetryError;
use crate::retry::RetryPolicy;

/// Default path appended to the server root URL for batch ingestion.
pub const DEFAULT_TELEMETRY_ENDPOINT_PATH: &str = "/telemetry/v1/batch";

/// Header carrying the channel write key for scoping and anonymous rate limiting.
pub const TELEMETRY_KEY_HEADER: &str = "X-Cognix-Telemetry-Key";

/// Default upper bound on events per HTTP batch.
pub const DEFAULT_MAX_BATCH_EVENTS: usize = 100;

/// Default upper bound on serialized JSON bytes per HTTP batch (512 KiB).
pub const DEFAULT_MAX_BATCH_BYTES: usize = 512 * 1024;

/// Configuration for the first-party telemetry HTTP sink.
#[derive(Debug, Clone)]
pub struct TelemetrySdkConfig {
    pub endpoint_url: String,
    pub write_key: String,
    pub max_batch_events: usize,
    pub max_batch_bytes: usize,
    pub retry_policy: RetryPolicy,
}

impl TelemetrySdkConfig {
    /// Creates a config with default batching and retry limits.
    pub fn new(endpoint_url: impl Into<String>, write_key: impl Into<String>) -> Self {
        Self {
            endpoint_url: endpoint_url.into(),
            write_key: write_key.into(),
            max_batch_events: DEFAULT_MAX_BATCH_EVENTS,
            max_batch_bytes: DEFAULT_MAX_BATCH_BYTES,
            retry_policy: RetryPolicy::default(),
        }
    }

    /// Validates required configuration invariants before constructing a sink.
    pub fn validate(&self) -> Result<(), TelemetryError> {
        if self.endpoint_url.trim().is_empty() {
            return Err(TelemetryError::InvalidConfig(
                "endpoint_url must not be empty".to_string(),
            ));
        }
        if self.write_key.trim().is_empty() {
            return Err(TelemetryError::InvalidConfig(
                "write_key must not be empty".to_string(),
            ));
        }
        if self.max_batch_events == 0 {
            return Err(TelemetryError::InvalidConfig(
                "max_batch_events must be greater than zero".to_string(),
            ));
        }
        if self.max_batch_bytes == 0 {
            return Err(TelemetryError::InvalidConfig(
                "max_batch_bytes must be greater than zero".to_string(),
            ));
        }
        Ok(())
    }
}

/// Optional per-request authentication context supplied alongside the batch.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TelemetryAuth {
    /// Bearer access token when the user is signed in.
    pub bearer_token: Option<String>,
}

impl TelemetryAuth {
    pub fn anonymous() -> Self {
        Self { bearer_token: None }
    }

    pub fn bearer(token: impl Into<String>) -> Self {
        Self {
            bearer_token: Some(token.into()),
        }
    }
}

#[cfg(test)]
#[path = "config_tests.rs"]
mod tests;
