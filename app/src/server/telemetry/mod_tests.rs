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
