use rudder_message::Track;
use virtual_fs::VirtualFS;

use super::*;

// Tests that events with UGC are not persisted to desk.
//
// Events are constructed directly via `create_event` rather than recorded
// through the global telemetry queue, which is shared with every other test
// running in the same process.
#[test]
fn test_persist_events_doesnt_include_ugc_events() {
    let telemetry_api = TelemetryApi::new();

    VirtualFS::test(
        "test_persist_events_doesnt_include_ugc_events",
        |dirs, _sandbox| {
            let user_id = Some("user".into());
            let anonymous_id = "anonymous_id".to_owned();
            let timestamp = cognixui::time::get_current_time();

            let events = vec![
                cognixui::telemetry::create_event(
                    user_id.clone(),
                    anonymous_id.clone(),
                    "non UGC event name".into(),
                    None,  /* payload */
                    false, /* contains_ugc  */
                    timestamp,
                ),
                cognixui::telemetry::create_event(
                    user_id.clone(),
                    anonymous_id.clone(),
                    "UGC event name".into(),
                    None, /* payload */
                    true, /* contains_ugc  */
                    timestamp,
                ),
            ];

            let file_path = dirs.root().join("rudderstack");
            let file = File::create(&file_path).expect("Failed to create file");

            telemetry_api
                .persist_events_at_path(&file, 10, events)
                .expect("Should be able to persist events");

            let file_content: Vec<RudderBatchMessage> =
                serde_json::from_reader(File::open(file_path).expect("Failed to open file"))
                    .expect("Failed to parse file");

            assert_eq!(file_content.len(), 1);

            let track = file_content[0].unwrap_track();
            assert_eq!(track.event, "non UGC event name");
        },
    );
}

impl RudderBatchMessage {
    fn unwrap_track(&self) -> &Track {
        match self {
            RudderBatchMessage::Track(track) => track,
            _ => panic!("Expected a track event"),
        }
    }
}

#[test]
fn test_filter_non_ugc_records_excludes_ugc_and_respects_limit() {
    let timestamp = cognixui::time::get_current_time();
    let events = vec![
        cognixui::telemetry::create_event(
            Some("user".into()),
            "anon".to_owned(),
            "older non-ugc".into(),
            None,
            false,
            timestamp,
        ),
        cognixui::telemetry::create_event(
            Some("user".into()),
            "anon".to_owned(),
            "latest non-ugc".into(),
            None,
            false,
            timestamp,
        ),
        cognixui::telemetry::create_event(
            Some("user".into()),
            "anon".to_owned(),
            "ugc event".into(),
            None,
            true,
            timestamp,
        ),
    ];

    let records = filter_non_ugc_records(events, 2);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].event_name.as_deref(), Some("latest non-ugc"));
    assert!(!records[0].contains_ugc);
}

#[test]
fn test_should_delete_persisted_file_classification() {
    assert!(should_delete_persisted_file(&Ok(())));
    assert!(should_delete_persisted_file(&Err(anyhow::anyhow!(
        TelemetryError::Permanent {
            status: Some(http::StatusCode::BAD_REQUEST),
            message: "bad request".to_string(),
        }
    ))));
    assert!(!should_delete_persisted_file(&Err(anyhow::anyhow!(
        TelemetryError::Retryable {
            status: Some(http::StatusCode::TOO_MANY_REQUESTS),
            retry_after: None,
            message: "rate limited".to_string(),
        }
    ))));
    assert!(!should_delete_persisted_file(&Err(anyhow::anyhow!(
        TelemetryError::Connect("connection refused".to_string())
    ))));
}

#[test]
fn test_first_party_records_round_trip_without_ugc() {
    VirtualFS::test(
        "test_first_party_records_round_trip_without_ugc",
        |dirs, _sandbox| {
            let timestamp = cognixui::time::get_current_time();
            let events = vec![
                cognixui::telemetry::create_event(
                    Some("user".into()),
                    "anon".to_owned(),
                    "non UGC event".into(),
                    None,
                    false,
                    timestamp,
                ),
                cognixui::telemetry::create_event(
                    Some("user".into()),
                    "anon".to_owned(),
                    "UGC event".into(),
                    None,
                    true,
                    timestamp,
                ),
            ];

            let records = filter_non_ugc_records(events, 10);
            let file_path = dirs.root().join(FIRST_PARTY_TELEMETRY_EVENTS_FILE_NAME);
            let file = File::create(&file_path).expect("Failed to create file");
            serde_json::to_writer(&file, &records).expect("Failed to write records");

            let loaded: Vec<TelemetryRecord> =
                serde_json::from_reader(File::open(file_path).expect("Failed to open file"))
                    .expect("Failed to parse records");

            assert_eq!(loaded.len(), 1);
            assert_eq!(loaded[0].event_name.as_deref(), Some("non UGC event"));
            assert!(!loaded[0].contains_ugc);
        },
    );
}
