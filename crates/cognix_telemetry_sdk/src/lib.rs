//! First-party telemetry SDK for Cognix clients and services.
//!
//! Replaces the vendored RudderStack message structs with a typed,
//! versioned wire contract targeting `POST /telemetry/v1/batch`.
//!
//! The core crate has no `cognix_*` or `cognixui_*` dependencies so it can
//! be shared across desktop, web (WASM), TUI, and server binaries. Enable the
//! `cognix-http-client` feature to use [`CognixHttpSink`] over the workspace
//! `http_client::Client`.

mod batching;
mod config;
mod error;
#[cfg(feature = "cognix-http-client")]
mod http_client_sink;
mod retry;
mod schema;
mod sink;

pub use batching::{chunk_events, classify_status, parse_retry_after};
pub use config::{
    DEFAULT_MAX_BATCH_BYTES, DEFAULT_MAX_BATCH_EVENTS, DEFAULT_TELEMETRY_ENDPOINT_PATH,
    TELEMETRY_KEY_HEADER, TelemetryAuth, TelemetrySdkConfig,
};
pub use error::TelemetryError;
#[cfg(feature = "cognix-http-client")]
pub use http_client_sink::{CognixHttpSink, default_http_client};
pub use retry::RetryPolicy;
pub use schema::{
    BatchRequest, ClientContext, OsContext, RecordKind, SCHEMA_VERSION, TelemetryRecord,
};
pub use sink::{FanoutSink, NoopSink, SinkFuture, TelemetrySink};
