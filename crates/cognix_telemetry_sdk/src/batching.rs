use std::time::Duration;

use http::{HeaderMap, StatusCode, header};

use crate::error::TelemetryError;
use crate::schema::TelemetryRecord;

/// Splits `events` into chunks bounded by `max_events` and `max_bytes`.
///
/// An individual event larger than `max_bytes` is placed in its own single-item
/// chunk so callers can still attempt delivery (or let the server reject it
/// with `413`) instead of dropping silently or looping indefinitely.
pub fn chunk_events(
    events: Vec<TelemetryRecord>,
    max_events: usize,
    max_bytes: usize,
) -> Result<Vec<Vec<TelemetryRecord>>, TelemetryError> {
    if events.is_empty() {
        return Ok(Vec::new());
    }

    let max_events = max_events.max(1);
    let mut chunks = Vec::new();
    let mut current = Vec::new();
    let mut current_bytes = 0usize;

    for event in events {
        let event_bytes = serde_json::to_vec(&event)?.len();
        let would_exceed_count = current.len() >= max_events;
        let would_exceed_bytes =
            !current.is_empty() && current_bytes.saturating_add(event_bytes) > max_bytes;

        if would_exceed_count || would_exceed_bytes {
            chunks.push(current);
            current = Vec::new();
            current_bytes = 0;
        }

        current_bytes = current_bytes.saturating_add(event_bytes);
        current.push(event);
    }

    if !current.is_empty() {
        chunks.push(current);
    }

    Ok(chunks)
}

/// Maps an HTTP response status and headers to `Ok(())` or a classified [`TelemetryError`].
pub fn classify_status(status: StatusCode, headers: &HeaderMap) -> Result<(), TelemetryError> {
    if status.is_success() {
        return Ok(());
    }

    let retry_after = parse_retry_after(headers);
    let message = status
        .canonical_reason()
        .unwrap_or("unexpected status")
        .to_string();

    if status == StatusCode::REQUEST_TIMEOUT
        || status == StatusCode::TOO_MANY_REQUESTS
        || status.is_server_error()
    {
        return Err(TelemetryError::Retryable {
            status: Some(status),
            retry_after,
            message,
        });
    }

    Err(TelemetryError::Permanent {
        status: Some(status),
        message,
    })
}

/// Parses a numeric `Retry-After` header value (in seconds).
pub fn parse_retry_after(headers: &HeaderMap) -> Option<Duration> {
    let raw = headers.get(header::RETRY_AFTER)?.to_str().ok()?.trim();
    let seconds = raw.parse::<u64>().ok()?;
    Some(Duration::from_secs(seconds))
}

#[cfg(test)]
#[path = "batching_tests.rs"]
mod tests;
