use std::time::Duration;

use http::StatusCode;
use thiserror::Error;

/// Errors produced by [`crate::TelemetrySink`] implementations.
#[derive(Debug, Error)]
pub enum TelemetryError {
    #[error("invalid telemetry SDK configuration: {0}")]
    InvalidConfig(String),

    #[error("failed to serialize telemetry batch: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error(
        "retryable telemetry error (status={status:?}, retry_after={retry_after:?}): {message}"
    )]
    Retryable {
        status: Option<StatusCode>,
        retry_after: Option<Duration>,
        message: String,
    },

    #[error("permanent telemetry error (status={status:?}): {message}")]
    Permanent {
        status: Option<StatusCode>,
        message: String,
    },

    #[error("telemetry connection error: {0}")]
    Connect(String),

    #[error("telemetry transport error: {0}")]
    Transport(String),
}

impl TelemetryError {
    /// Returns `true` if retrying the same batch (with its original `event_id`s)
    /// may succeed.
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::Retryable { .. } | Self::Connect(_) | Self::Transport(_) => true,
            Self::InvalidConfig(_) | Self::Serialization(_) | Self::Permanent { .. } => false,
        }
    }

    /// Returns `true` if the error represents a connection failure outside client control.
    pub fn is_connect(&self) -> bool {
        matches!(self, Self::Connect(_))
    }

    /// Returns the server-suggested retry delay, if present.
    pub fn retry_after(&self) -> Option<Duration> {
        match self {
            Self::Retryable { retry_after, .. } => *retry_after,
            Self::InvalidConfig(_)
            | Self::Serialization(_)
            | Self::Permanent { .. }
            | Self::Connect(_)
            | Self::Transport(_) => None,
        }
    }
}
