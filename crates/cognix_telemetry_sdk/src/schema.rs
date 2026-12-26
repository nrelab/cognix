use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

/// Current wire schema version for `POST /telemetry/v1/batch`.
pub const SCHEMA_VERSION: u32 = 1;

/// Top-level batch request sent to the first-party telemetry ingest endpoint.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BatchRequest {
    pub schema_version: u32,
    pub batch_id: Uuid,
    pub sent_at: DateTime<Utc>,
    pub client_context: ClientContext,
    #[serde(default)]
    pub dropped_event_count: u64,
    pub events: Vec<TelemetryRecord>,
}

impl BatchRequest {
    /// Creates a new batch stamped with a fresh `batch_id` and `SCHEMA_VERSION`.
    pub fn new(
        client_context: ClientContext,
        events: Vec<TelemetryRecord>,
        dropped_event_count: u64,
        sent_at: DateTime<Utc>,
    ) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            batch_id: Uuid::new_v4(),
            sent_at,
            client_context,
            dropped_event_count,
            events,
        }
    }
}

/// Shared metadata attached once per batch rather than duplicated per event.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClientContext {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub os: Option<OsContext>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_agent: Option<String>,
    pub release_mode: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
}

/// Minimal operating system metadata included in [`ClientContext`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OsContext {
    pub category: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kernel_version: Option<String>,
}

/// Discriminator for a [`TelemetryRecord`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecordKind {
    Identify,
    Track,
}

/// A single telemetry event inside a [`BatchRequest`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TelemetryRecord {
    pub event_id: Uuid,
    pub kind: RecordKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    pub anonymous_id: String,
    pub session_id: i64,
    pub occurred_at: DateTime<Utc>,
    pub contains_ugc: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<Value>,
}

impl TelemetryRecord {
    /// Builds an `identify` record linking `user_id` and `anonymous_id`.
    pub fn identify(
        user_id: String,
        anonymous_id: String,
        session_id: i64,
        occurred_at: DateTime<Utc>,
    ) -> Self {
        Self {
            event_id: Uuid::new_v4(),
            kind: RecordKind::Identify,
            event_name: None,
            user_id: Some(user_id),
            anonymous_id,
            session_id,
            occurred_at,
            contains_ugc: false,
            payload: None,
        }
    }

    /// Builds a `track` record with an event name and optional JSON payload.
    pub fn track(
        event_name: String,
        user_id: Option<String>,
        anonymous_id: String,
        session_id: i64,
        occurred_at: DateTime<Utc>,
        contains_ugc: bool,
        payload: Option<Value>,
    ) -> Self {
        Self {
            event_id: Uuid::new_v4(),
            kind: RecordKind::Track,
            event_name: Some(event_name),
            user_id,
            anonymous_id,
            session_id,
            occurred_at,
            contains_ugc,
            payload,
        }
    }
}

#[cfg(test)]
#[path = "schema_tests.rs"]
mod tests;
