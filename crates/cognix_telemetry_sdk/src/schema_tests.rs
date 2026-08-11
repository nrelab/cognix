use chrono::{TimeZone, Utc};
use serde_json::{Value, json};

use super::*;

#[test]
fn batch_request_serializes_expected_v1_contract() {
    let ts = Utc.with_ymd_and_hms(2026, 12, 26, 0, 0, 0).unwrap();
    let context = ClientContext {
        os: Some(OsContext {
            category: "macos".to_string(),
            name: "macOS".to_string(),
            version: Some("15.2".to_string()),
            kernel_version: None,
        }),
        user_agent: None,
        release_mode: "stable_release".to_string(),
        app_version: Some("0.1.0".to_string()),
        client_id: Some("desktop".to_string()),
    };

    let identify = TelemetryRecord::identify("uid_1".to_string(), "anon_1".to_string(), 100, ts);
    let track = TelemetryRecord::track(
        "Feature.Action.Completed".to_string(),
        Some("uid_1".to_string()),
        "anon_1".to_string(),
        100,
        ts,
        true,
        Some(json!({ "success": true })),
    );

    let batch = BatchRequest::new(context, vec![identify, track], 2, ts);
    let serialized: Value = serde_json::to_value(&batch).expect("batch should serialize");

    assert_eq!(serialized["schema_version"], SCHEMA_VERSION);
    assert_eq!(serialized["dropped_event_count"], 2);
    assert!(serialized["client_context"].get("user_agent").is_none());
    assert!(
        serialized["client_context"]["os"]
            .get("kernel_version")
            .is_none()
    );

    let events = serialized["events"].as_array().expect("events array");
    assert_eq!(events.len(), 2);

    assert_eq!(events[0]["kind"], "identify");
    assert!(events[0].get("event_name").is_none());
    assert!(events[0].get("payload").is_none());
    assert_eq!(events[0]["contains_ugc"], false);

    assert_eq!(events[1]["kind"], "track");
    assert_eq!(events[1]["event_name"], "Feature.Action.Completed");
    assert_eq!(events[1]["contains_ugc"], true);
    assert_eq!(events[1]["payload"]["success"], true);

    let round_trip: BatchRequest =
        serde_json::from_value(serialized).expect("batch should deserialize");
    assert_eq!(round_trip, batch);
}
