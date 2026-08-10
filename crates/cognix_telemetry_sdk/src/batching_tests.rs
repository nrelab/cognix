use chrono::Utc;
use serde_json::json;

use super::*;

fn sample_event(size: usize) -> TelemetryRecord {
    TelemetryRecord::track(
        "Test.Event".to_string(),
        None,
        "anon".to_string(),
        1,
        Utc::now(),
        false,
        Some(json!({ "data": "x".repeat(size) })),
    )
}

#[test]
fn chunk_events_returns_empty_for_empty_input() {
    let chunks = chunk_events(Vec::new(), 10, 1024).expect("empty input succeeds");
    assert!(chunks.is_empty());
}

#[test]
fn chunk_events_splits_by_max_events() {
    let events = vec![sample_event(4), sample_event(4), sample_event(4)];
    let chunks = chunk_events(events, 2, 10_000).expect("chunking succeeds");

    assert_eq!(chunks.len(), 2);
    assert_eq!(chunks[0].len(), 2);
    assert_eq!(chunks[1].len(), 1);
}

#[test]
fn chunk_events_splits_by_max_bytes() {
    let first = sample_event(100);
    let single_size = serde_json::to_vec(&first).unwrap().len();
    let events = vec![first, sample_event(100), sample_event(100)];

    let chunks = chunk_events(events, 10, single_size + 10).expect("chunking succeeds");
    assert_eq!(chunks.len(), 3);
}

#[test]
fn chunk_events_emits_oversized_single_event_solo() {
    let events = vec![sample_event(500), sample_event(4)];
    let chunks = chunk_events(events, 10, 100).expect("oversized event should not fail");

    assert_eq!(chunks.len(), 2);
    assert_eq!(chunks[0].len(), 1);
    assert_eq!(chunks[1].len(), 1);
}

#[test]
fn classify_status_maps_http_codes() {
    let empty = HeaderMap::new();
    assert!(classify_status(StatusCode::OK, &empty).is_ok());
    assert!(classify_status(StatusCode::ACCEPTED, &empty).is_ok());

    assert!(
        classify_status(StatusCode::REQUEST_TIMEOUT, &empty)
            .unwrap_err()
            .is_retryable()
    );
    assert!(
        classify_status(StatusCode::INTERNAL_SERVER_ERROR, &empty)
            .unwrap_err()
            .is_retryable()
    );

    let mut headers = HeaderMap::new();
    headers.insert(header::RETRY_AFTER, "7".parse().unwrap());
    let err = classify_status(StatusCode::TOO_MANY_REQUESTS, &headers).unwrap_err();
    assert!(err.is_retryable());
    assert_eq!(err.retry_after(), Some(Duration::from_secs(7)));

    let permanent = classify_status(StatusCode::BAD_REQUEST, &empty).unwrap_err();
    assert!(!permanent.is_retryable());
}

#[test]
fn parse_retry_after_handles_whitespace_and_non_numeric_values() {
    let mut headers = HeaderMap::new();
    headers.insert(header::RETRY_AFTER, "  12  ".parse().unwrap());
    assert_eq!(parse_retry_after(&headers), Some(Duration::from_secs(12)));

    headers.insert(
        header::RETRY_AFTER,
        "Wed, 21 Oct 2015 07:28:00 GMT".parse().unwrap(),
    );
    assert_eq!(parse_retry_after(&headers), None);

    headers.insert(header::RETRY_AFTER, "invalid".parse().unwrap());
    assert_eq!(parse_retry_after(&headers), None);
}
