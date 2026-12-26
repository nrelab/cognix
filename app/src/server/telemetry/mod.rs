mod collector;
mod context;
pub mod context_provider;
mod events;
mod macros;
pub mod rudder_message;
pub mod secret_redaction;

use std::fs::File;
#[cfg(not(target_family = "wasm"))]
use std::fs::OpenOptions;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::Result;
use chrono::Utc;
use cognix_core::channel::RudderStackDestination;
use cognix_telemetry_sdk::{
    BatchRequest, CognixHttpSink, TelemetryAuth, TelemetryError, TelemetryRecord,
    TelemetrySdkConfig, TelemetrySink, chunk_events,
};
use cognixui::telemetry::Event;
pub use collector::*;
pub use context::telemetry_context;
pub use events::*;
use futures::FutureExt;
use rudder_message::{
    Batch as RudderBatch, BatchMessage as RudderBatchMessageWithMetadata,
    BatchMessageItem as RudderBatchMessage, Message as RudderMessage,
};

use crate::ChannelState;
use crate::auth::UserUid;
use crate::features::FeatureFlag;
use crate::server::telemetry::context::AttachContext;
use crate::server::telemetry_ext::{TelemetryExt, first_party_client_context};
use crate::settings::PrivacySettingsSnapshot;

/// Filename for file where telemetry events are written on app quit.
const RUDDER_TELEMETRY_EVENTS_FILE_NAME: &str = "rudder_telemetry_events.json";

/// Filename for first-party telemetry events persisted on app quit.
const FIRST_PARTY_TELEMETRY_EVENTS_FILE_NAME: &str = "cognix_telemetry_events.json";

/// Filepath where the Rudder events should be written on app quit.
fn rudder_event_file_path() -> PathBuf {
    cognix_core::paths::secure_state_dir()
        .unwrap_or_else(cognix_core::paths::state_dir)
        .join(RUDDER_TELEMETRY_EVENTS_FILE_NAME)
}

/// Filepath where first-party telemetry records should be written on app quit.
fn first_party_event_file_path() -> PathBuf {
    cognix_core::paths::secure_state_dir()
        .unwrap_or_else(cognix_core::paths::state_dir)
        .join(FIRST_PARTY_TELEMETRY_EVENTS_FILE_NAME)
}

/// Returns `true` if a persisted telemetry spool file should be removed after
/// attempting to flush it. Transient/retryable network errors preserve the file
/// so the next startup can retry delivery; corrupt JSON or permanent 4xx errors
/// remove the file to avoid retrying forever.
pub(super) fn should_delete_persisted_file(result: &Result<()>) -> bool {
    let Err(error) = result else {
        return true;
    };

    for cause in error.chain() {
        if let Some(telemetry_error) = cause.downcast_ref::<TelemetryError>() {
            return !telemetry_error.is_retryable();
        }
        if let Some(reqwest_error) = cause.downcast_ref::<reqwest::Error>() {
            if reqwest_error.is_timeout() {
                return false;
            }
            #[cfg(not(target_family = "wasm"))]
            if reqwest_error.is_connect() {
                return false;
            }
            if let Some(status) = reqwest_error.status()
                && (status == http::StatusCode::REQUEST_TIMEOUT
                    || status == http::StatusCode::TOO_MANY_REQUESTS
                    || status.is_server_error())
            {
                return false;
            }
            return true;
        }
    }

    true
}

/// Removes all telemetry events from the app telemetry event queue.
pub fn clear_event_queue() {
    let _ = cognixui::telemetry::flush_events_with_stats();
}

pub struct TelemetryApi {
    pub(super) client: Arc<http_client::Client>,
}

impl Default for TelemetryApi {
    fn default() -> Self {
        Self::new()
    }
}

impl TelemetryApi {
    pub fn new() -> Self {
        let client = Arc::new(cognix_telemetry_sdk::default_http_client());
        Self { client }
    }

    fn first_party_sink(&self) -> Option<CognixHttpSink> {
        let config = ChannelState::first_party_telemetry_config()?;
        let sdk_config = TelemetrySdkConfig::new(config.endpoint_url, config.write_key);
        match CognixHttpSink::new(self.client.clone(), sdk_config) {
            Ok(sink) => Some(sink),
            Err(error) => {
                log::error!("Invalid first-party telemetry config: {error}");
                None
            }
        }
    }

    fn use_first_party_only(&self) -> bool {
        FeatureFlag::FirstPartyTelemetryOnly.is_enabled()
            && ChannelState::first_party_telemetry_config().is_some()
    }

    fn use_first_party_dual_write(&self) -> bool {
        FeatureFlag::FirstPartyTelemetryDualWrite.is_enabled()
            && ChannelState::first_party_telemetry_config().is_some()
    }

    /// Drains queued telemetry events and delivers them according to the active
    /// rollout flags (`FirstPartyTelemetryOnly`, `FirstPartyTelemetryDualWrite`,
    /// or legacy RudderStack).
    /// Returns the number of events that were flushed.
    pub async fn flush_events(
        &self,
        settings_snapshot: PrivacySettingsSnapshot,
        bearer_token: Option<String>,
    ) -> Result<usize> {
        let (events, dropped_event_count) = cognixui::telemetry::flush_events_with_stats();
        let event_count = events.len();

        #[cfg(not(target_family = "wasm"))]
        if FeatureFlag::SendTelemetryToFile.is_enabled() {
            self.persist_events_to_telemetry_log_file(events.clone())?;
        }

        if ChannelState::is_release_bundle() || FeatureFlag::WithSandboxTelemetry.is_enabled() {
            self.dispatch_events(events, dropped_event_count, settings_snapshot, bearer_token)
                .await?;
        }

        Ok(event_count)
    }

    async fn dispatch_events(
        &self,
        events: Vec<Event>,
        dropped_event_count: u64,
        settings_snapshot: PrivacySettingsSnapshot,
        bearer_token: Option<String>,
    ) -> Result<()> {
        if events.is_empty() {
            return Ok(());
        }

        if self.use_first_party_only() {
            let records = events
                .into_iter()
                .map(TelemetryExt::to_telemetry_record)
                .collect();
            return self
                .send_records_to_first_party(
                    records,
                    dropped_event_count,
                    settings_snapshot,
                    bearer_token,
                )
                .await;
        }

        if self.use_first_party_dual_write() {
            let records = events
                .iter()
                .cloned()
                .map(TelemetryExt::to_telemetry_record)
                .collect();
            let rudder_result = self
                .send_batch_messages_to_rudder(
                    events
                        .into_iter()
                        .map(Event::to_rudder_batch_message)
                        .collect(),
                    settings_snapshot,
                )
                .await;
            if let Err(error) = self
                .send_records_to_first_party(
                    records,
                    dropped_event_count,
                    settings_snapshot,
                    bearer_token,
                )
                .await
            {
                log::warn!("Shadow first-party telemetry sink failed: {error}");
            }
            return rudder_result;
        }

        self.send_batch_messages_to_rudder(
            events
                .into_iter()
                .map(Event::to_rudder_batch_message)
                .collect(),
            settings_snapshot,
        )
        .await
    }

    /// Sends first-party [`TelemetryRecord`] batches to `POST /telemetry/v1/batch`.
    async fn send_records_to_first_party(
        &self,
        mut records: Vec<TelemetryRecord>,
        dropped_event_count: u64,
        settings_snapshot: PrivacySettingsSnapshot,
        bearer_token: Option<String>,
    ) -> Result<()> {
        if records.is_empty() {
            return Ok(());
        }

        if settings_snapshot.should_disable_telemetry() {
            log::info!("Not sending telemetry events because telemetry is disabled.");
            return Ok(());
        }

        if !settings_snapshot.should_collect_ai_ugc_telemetry() {
            records.retain(|record| !record.contains_ugc);
        }

        if records.is_empty() {
            return Ok(());
        }

        let Some(sink) = self.first_party_sink() else {
            return Ok(());
        };

        let auth = TelemetryAuth { bearer_token };
        let client_context = first_party_client_context();
        let chunks = chunk_events(
            records,
            sink.config().max_batch_events,
            sink.config().max_batch_bytes,
        )?;

        let mut remaining_dropped = dropped_event_count;
        let mut last_error: Option<TelemetryError> = None;

        for chunk in chunks {
            let batch =
                BatchRequest::new(client_context.clone(), chunk, remaining_dropped, Utc::now());
            remaining_dropped = 0;

            if let Err(error) = sink.send_batch(&batch, &auth).await {
                if error.is_connect() {
                    log::warn!("Failed to send telemetry batch: {error}");
                }
                last_error = Some(error);
            }
        }

        match last_error {
            Some(error) => Err(error.into()),
            None => Ok(()),
        }
    }

    /// Flushes first-party telemetry records previously persisted to disk at `path`.
    pub async fn flush_persisted_first_party_events(
        &self,
        path: &Path,
        settings_snapshot: PrivacySettingsSnapshot,
        bearer_token: Option<String>,
    ) -> Result<()> {
        if path.exists() {
            let file = File::open(path)?;
            let records: Vec<TelemetryRecord> = serde_json::from_reader(file)?;
            // Never flush persisted UGC records even if a file was tampered with.
            let non_ugc_records: Vec<_> = records
                .into_iter()
                .filter(|record| !record.contains_ugc)
                .collect();
            if !non_ugc_records.is_empty() {
                self.send_records_to_first_party(
                    non_ugc_records,
                    0,
                    settings_snapshot,
                    bearer_token,
                )
                .await?;
                log::info!("Successfully flushed first-party telemetry events from disk");
            }
        }
        Ok(())
    }

    /// Flushes events directly to Rudder that were previously written into a file at `path`
    /// (likely via a call to `write_events_to_disk`).
    pub async fn flush_persisted_events_to_rudder(
        &self,
        path: &Path,
        settings_snapshot: PrivacySettingsSnapshot,
    ) -> Result<()> {
        if path.exists() {
            let file = File::open(path)?;
            let events: Vec<RudderBatchMessage> = serde_json::from_reader(file)?;
            if !events.is_empty() {
                let rudder_batch_messages = events
                    .into_iter()
                    .map(|message| RudderBatchMessageWithMetadata {
                        message,
                        // We don't persist any events that contain sensitive user data.
                        contains_ugc: false,
                    })
                    .collect();
                self.send_batch_messages_to_rudder(rudder_batch_messages, settings_snapshot)
                    .await?;
                log::info!("Successfully flushed events to rudder from disk");
            }
        }
        Ok(())
    }

    /// Writes the last `max_event_count` events into disk. This is useful for persisting events
    /// where we can't make a network call to Rudder (such as when the app quits). To flush these
    /// events to Rudder, call `flush_events_to_rudder_from_disk`.
    pub fn flush_and_persist_events(
        &self,
        max_event_count: usize,
        settings_snapshot: PrivacySettingsSnapshot,
    ) -> Result<()> {
        let path = if self.use_first_party_only() {
            first_party_event_file_path()
        } else {
            rudder_event_file_path()
        };
        self.flush_and_persist_events_at_path(max_event_count, settings_snapshot, path)
    }

    fn flush_and_persist_events_at_path(
        &self,
        max_event_count: usize,
        settings_snapshot: PrivacySettingsSnapshot,
        path: impl AsRef<Path>,
    ) -> Result<()> {
        if settings_snapshot.should_disable_telemetry() {
            log::info!("Not writing queued events to disk because telemetry is disabled.");
            return Result::Ok(());
        }
        log::info!("Writing queued events to disk because telemetry is enabled.");

        let file = File::create(path)?;

        let events = cognixui::telemetry::flush_events();
        if events.len() > max_event_count {
            log::error!("More telemetry events in queue than the limit to persist")
        }

        if self.use_first_party_only() {
            let records = filter_non_ugc_records(events, max_event_count);
            serde_json::to_writer(&file, &records)?;
        } else {
            self.persist_events_at_path(&file, max_event_count, events)?;
        }

        Ok(())
    }

    fn persist_events_at_path(
        &self,
        file: &File,
        max_event_count: usize,
        events: Vec<Event>,
    ) -> Result<()> {
        let rudder_events_to_persist: Vec<_> = events
            .into_iter()
            .rev()
            .take(max_event_count)
            .map(TelemetryExt::to_rudder_batch_message)
            .filter_map(|message| (!message.contains_ugc).then_some(message.message))
            .collect();
        serde_json::to_writer(file, &rudder_events_to_persist)?;
        Ok(())
    }

    #[cfg(not(target_family = "wasm"))]
    fn persist_events_to_telemetry_log_file(&self, events: Vec<Event>) -> Result<()> {
        let log_directory = cognix_logging::log_directory()?;
        let telemetry_file_path = log_directory.join(&*ChannelState::telemetry_file_name());

        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&telemetry_file_path)?;

        if self.use_first_party_only() {
            let records = filter_non_ugc_records(events, usize::MAX);
            serde_json::to_writer(&file, &records)?;
            Ok(())
        } else {
            self.persist_events_at_path(&file, events.len(), events)
        }
    }

    /// Sends a `TelemetryEvent` immediately using the active telemetry sink.
    pub async fn send_telemetry_event(
        &self,
        user_id: Option<UserUid>,
        anonymous_id: String,
        event: impl cognix_core::telemetry::TelemetryEvent,
        settings_snapshot: PrivacySettingsSnapshot,
        bearer_token: Option<String>,
    ) -> Result<()> {
        let event = cognixui::telemetry::create_event(
            user_id.map(|uid| uid.as_string()),
            anonymous_id,
            event.name().into(),
            event.payload(),
            event.contains_ugc(),
            cognixui::time::get_current_time(),
        );

        self.send_telemetry_event_internal(event, settings_snapshot, bearer_token)
            .await
    }

    /// Internal implementation for sending telemetry events. This reduces code size, since
    // we:
    // 1. Return a boxed future, so calling `async` functions don't need to inline this one.
    // 2. Don't have to monomorphize for each telemetry event implementation.
    fn send_telemetry_event_internal(
        &self,
        event: Event,
        settings_snapshot: PrivacySettingsSnapshot,
        bearer_token: Option<String>,
    ) -> impl Future<Output = Result<()>> + '_ {
        let work = async move {
            if settings_snapshot.should_disable_telemetry() {
                log::info!("Not sending telemetry event because telemetry is disabled.");
                return Result::Ok(());
            }

            #[cfg(not(target_family = "wasm"))]
            if FeatureFlag::SendTelemetryToFile.is_enabled() {
                self.persist_events_to_telemetry_log_file(vec![event.clone()])?;
            }

            if !(ChannelState::is_release_bundle()
                || FeatureFlag::WithSandboxTelemetry.is_enabled())
            {
                return Result::Ok(());
            }

            let result = self
                .dispatch_events(vec![event], 0, settings_snapshot, bearer_token)
                .await;

            // This is only conditionally compiled because `is_connect` is not
            // available on wasm.  If additional checks are made against the
            // `reqwest::Error`, this condition should be performed specifically
            // against `is_connect` and not the whole loop.
            #[cfg(not(target_family = "wasm"))]
            if let Err(error) = &result {
                for cause in error.chain() {
                    if let Some(telemetry_error) = cause.downcast_ref::<TelemetryError>()
                        && telemetry_error.is_connect()
                    {
                        log::warn!("Failed to send telemetry event: {error}");
                        return Ok(());
                    }
                    if let Some(err) = cause.downcast_ref::<reqwest::Error>()
                        && err.is_connect()
                    {
                        log::warn!("Failed to send telemetry event: {error}");
                        return Ok(());
                    }
                }
            }

            result
        };

        // On WASM, the work future is non-Send, because the HTTP request future contains a reference to a JS
        // value (which is fine, since our WASM executor is single-threaded). On all other platforms, we must
        // return a Send future in order to use the background executor.
        cfg_if::cfg_if! {
            if #[cfg(target_family = "wasm")] {
                work.boxed_local()
            } else {
                work.boxed()
            }
        }
    }

    /// Send a batch of RudderStack messages to their HTTP API.
    /// Note that the rudderanalytics SDK provides a client, but we don't
    /// use it for a few reasons:
    /// 1. It only supports a blocking HTTP client instead of an async one
    /// 2. We want to use our own HTTP client which has before/after request logging hooks
    #[cfg_attr(target_family = "wasm", allow(clippy::question_mark))]
    async fn send_batch_messages_to_rudder(
        &self,
        messages: Vec<RudderBatchMessageWithMetadata>,
        settings_snapshot: PrivacySettingsSnapshot,
    ) -> Result<()> {
        if messages.is_empty() {
            log::debug!("Dropping empty RudderStack telemetry batch");
            return Ok(());
        }

        if settings_snapshot.should_disable_telemetry() {
            log::info!("Not sending batched messages because telemetry is disabled.");
            return Ok(());
        }

        log::info!("Start to send telemetry events to RudderStack");

        let (mut messages_with_ugc, messages_without_ugc): (Vec<_>, Vec<_>) = messages
            .into_iter()
            .partition(|message| message.contains_ugc);

        // If we shouldn't collect UGC telemetry, forceably clear any messages with UGC before trying to send.
        if !settings_snapshot.should_collect_ai_ugc_telemetry() {
            messages_with_ugc.clear();
        }

        'destinations: for (messages, rudder_stack_destination) in [
            (
                messages_with_ugc,
                ChannelState::rudderstack_ugc_destination(),
            ),
            (
                messages_without_ugc,
                ChannelState::rudderstack_non_ugc_destination(),
            ),
        ] {
            if messages.is_empty() {
                continue;
            }

            // Note that timestamp and context are already included in the individual RudderBatchMessages
            // and these are the most important ones,
            // but we also add them to the RudderMessage::Batch wrapper.
            let rudder_message = RudderMessage::Batch(RudderBatch {
                batch: messages
                    .into_iter()
                    .map(|message| message.message)
                    .collect(),
                original_timestamp: Some(Utc::now()),
                ..Default::default()
            });
            if let Err(e) = self
                .send_rudder_request(rudder_message, rudder_stack_destination)
                .await
            {
                // Don't treat a connection issue as an error as these are outside of our control.
                //
                // This is only conditionally compiled because `is_connect` is not
                // available on wasm.  If additional checks are made against the
                // `reqwest::Error`, this condition should be performed specifically
                // against `is_connect` and not the whole loop.
                #[cfg(not(target_family = "wasm"))]
                for cause in e.chain() {
                    if let Some(err) = cause.downcast_ref::<reqwest::Error>()
                        && err.is_connect()
                    {
                        log::warn!("Failed to send event to RudderStack: {e}");
                        continue 'destinations;
                    }
                }
                return Err(e);
            }
        }
        Ok(())
    }

    /// Sends a POST request to the RudderStack HTTP API.
    async fn send_rudder_request(
        &self,
        mut msg: RudderMessage,
        rudder_stack_destination: RudderStackDestination,
    ) -> Result<()> {
        msg.attach_context();

        let path = match msg {
            RudderMessage::Identify(_) => "/v1/identify",
            RudderMessage::Track(_) => "/v1/track",
            RudderMessage::Page(_) => "/v1/page",
            RudderMessage::Screen(_) => "/v1/screen",
            RudderMessage::Group(_) => "/v1/group",
            RudderMessage::Alias(_) => "/v1/alias",
            RudderMessage::Batch(_) => "/v1/batch",
        };

        self.client
            .post(&format!("{}{}", rudder_stack_destination.root_url, path))
            .basic_auth(rudder_stack_destination.write_key, Some(""))
            .json(&msg)
            .send()
            .await?
            .error_for_status()?;

        Ok(())
    }
}

/// Filters and converts at most `max_event_count` most-recent events to
/// first-party [`TelemetryRecord`]s, excluding any events marked `contains_ugc`.
fn filter_non_ugc_records(events: Vec<Event>, max_event_count: usize) -> Vec<TelemetryRecord> {
    events
        .into_iter()
        .rev()
        .take(max_event_count)
        .filter(|event| !event.contains_ugc)
        .map(TelemetryExt::to_telemetry_record)
        .collect()
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
