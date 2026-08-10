use chrono::Utc;
use cognixui::telemetry::{Event, EventPayload};
use serde_json::json;

use super::*;

// AWS-style access key example used in tests; matches `AWS_ACCESS_ID` in
// `DEFAULT_REGEXES_WITH_NAMES`. The example value is the standard one used in
// AWS documentation and is not a real key.
const AWS_KEY: &str = "AKIAIOSFODNN7EXAMPLE";

/// Constructs a minimal `Event` with a `NamedEvent` payload for testing.
fn make_named_event(value: serde_json::Value, contains_ugc: bool) -> Event {
    let now = Utc::now();
    Event {
        payload: EventPayload::NamedEvent {
            user_id: None,
            anonymous_id: "anon".to_string(),
            name: "TestEvent".into(),
            value: Some(value),
        },
        session_created_at: now,
        timestamp: now,
        contains_ugc,
    }
}

/// Extracts the inner payload `Value` from a `Track`-typed `BatchMessageItem`.
/// This mirrors the structure produced by `form_rudder_track_message`, which
/// wraps the event payload under `properties.payload`.
fn extract_payload(message: RudderBatchMessageItem) -> serde_json::Value {
    let track = match message {
        RudderBatchMessageItem::Track(track) => track,
        other => panic!("expected Track message, got {other:?}"),
    };
    track
        .properties
        .expect("track properties should be set")
        .get("payload")
        .cloned()
        .expect("payload should be set in properties")
}

#[test]
fn to_rudder_batch_message_redacts_ugc_named_events() {
    let payload = json!({
        "command": format!("aws s3 cp {AWS_KEY} ./file"),
        "ok": true,
    });
    let event = make_named_event(payload, /*contains_ugc=*/ true);

    let batch = event.to_rudder_batch_message();
    assert!(batch.contains_ugc);

    let payload = extract_payload(batch.message);
    assert_eq!(
        payload["command"],
        format!("aws s3 cp {} ./file", "*".repeat(AWS_KEY.len())),
    );
    assert_eq!(payload["ok"], true);
}

#[test]
fn to_rudder_batch_message_does_not_redact_non_ugc_named_events() {
    let original_command = format!("aws s3 cp {AWS_KEY} ./file");
    let payload = json!({
        "command": original_command.clone(),
        "ok": true,
    });
    let event = make_named_event(payload, /*contains_ugc=*/ false);

    let batch = event.to_rudder_batch_message();
    assert!(!batch.contains_ugc);

    let payload = extract_payload(batch.message);
    // No redaction should have been applied since the event is not flagged as UGC.
    assert_eq!(payload["command"], original_command);
    assert_eq!(payload["ok"], true);
}

#[test]
fn to_rudder_batch_message_redacts_nested_strings_in_ugc_payload() {
    let payload = json!({
        "outer": {
            "inner_array": [
                format!("first secret: {AWS_KEY}"),
                "no secret here",
            ],
            "scalar_int": 42,
        }
    });
    let event = make_named_event(payload, /*contains_ugc=*/ true);

    let batch = event.to_rudder_batch_message();
    let payload = extract_payload(batch.message);

    assert_eq!(
        payload["outer"]["inner_array"][0],
        format!("first secret: {}", "*".repeat(AWS_KEY.len())),
    );
    assert_eq!(payload["outer"]["inner_array"][1], "no secret here");
    assert_eq!(payload["outer"]["scalar_int"], 42);
}

#[test]
fn to_telemetry_record_redacts_ugc_named_events() {
    let payload = json!({
        "command": format!("aws s3 cp {AWS_KEY} ./file"),
        "ok": true,
    });
    let event = make_named_event(payload, /*contains_ugc=*/ true);
    let expected_session_id = event.session_created_at.timestamp();

    let record = event.to_telemetry_record();
    assert_eq!(record.kind, cognix_telemetry_sdk::RecordKind::Track);
    assert_eq!(record.event_name.as_deref(), Some("TestEvent"));
    assert_eq!(record.session_id, expected_session_id);
    assert!(record.contains_ugc);

    let payload = record.payload.expect("payload should be present");
    assert_eq!(
        payload["command"],
        format!("aws s3 cp {} ./file", "*".repeat(AWS_KEY.len())),
    );
    assert_eq!(payload["ok"], true);
}

#[test]
fn to_telemetry_record_does_not_redact_non_ugc_named_events() {
    let original_command = format!("aws s3 cp {AWS_KEY} ./file");
    let payload = json!({
        "command": original_command.clone(),
        "ok": true,
    });
    let event = make_named_event(payload, /*contains_ugc=*/ false);

    let record = event.to_telemetry_record();
    assert!(!record.contains_ugc);

    let payload = record.payload.expect("payload should be present");
    assert_eq!(payload["command"], original_command);
    assert_eq!(payload["ok"], true);
}

#[test]
fn to_telemetry_record_maps_identify_and_app_active() {
    let now = Utc::now();
    let identify = Event {
        payload: EventPayload::IdentifyUser {
            user_id: "uid_1".to_string(),
            anonymous_id: "anon_1".to_string(),
        },
        session_created_at: now,
        timestamp: now,
        contains_ugc: false,
    }
    .to_telemetry_record();
    assert_eq!(identify.kind, cognix_telemetry_sdk::RecordKind::Identify);
    assert_eq!(identify.user_id.as_deref(), Some("uid_1"));
    assert_eq!(identify.anonymous_id, "anon_1");
    assert!(identify.event_name.is_none());
    assert!(!identify.contains_ugc);

    let active = Event {
        payload: EventPayload::AppActive {
            user_id: None,
            anonymous_id: "anon_2".to_string(),
        },
        session_created_at: now,
        timestamp: now,
        contains_ugc: false,
    }
    .to_telemetry_record();
    assert_eq!(active.kind, cognix_telemetry_sdk::RecordKind::Track);
    assert_eq!(active.event_name.as_deref(), Some("Active App Usage"));
    assert_eq!(active.user_id, None);
    assert_eq!(active.anonymous_id, "anon_2");
    assert!(!active.contains_ugc);
}
