use std::sync::Arc;

use cfg_if::cfg_if;
use futures::FutureExt;
#[cfg(target_family = "wasm")]
use futures::future::LocalBoxFuture;
#[cfg(not(target_family = "wasm"))]
use futures::future::BoxFuture;

use crate::config::TelemetryAuth;
use crate::error::TelemetryError;
use crate::schema::BatchRequest;

cfg_if! {
    if #[cfg(target_family = "wasm")] {
        /// Platform-appropriate boxed future (`LocalBoxFuture` on WASM, `BoxFuture` elsewhere).
        pub type SinkFuture<'a, T> = LocalBoxFuture<'a, T>;
    } else {
        /// Platform-appropriate boxed future (`LocalBoxFuture` on WASM, `BoxFuture` elsewhere).
        pub type SinkFuture<'a, T> = BoxFuture<'a, T>;
    }
}

/// Destination capable of receiving a [`BatchRequest`].
///
/// Implementations stay object-safe by returning [`SinkFuture`].
#[cfg(target_family = "wasm")]
pub trait TelemetrySink {
    fn send_batch<'a>(
        &'a self,
        batch: &'a BatchRequest,
        auth: &'a TelemetryAuth,
    ) -> SinkFuture<'a, Result<(), TelemetryError>>;
}

/// Destination capable of receiving a [`BatchRequest`].
///
/// Implementations stay object-safe by returning [`SinkFuture`].
#[cfg(not(target_family = "wasm"))]
pub trait TelemetrySink: Send + Sync {
    fn send_batch<'a>(
        &'a self,
        batch: &'a BatchRequest,
        auth: &'a TelemetryAuth,
    ) -> SinkFuture<'a, Result<(), TelemetryError>>;
}

/// Sink that discards every batch and reports success.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoopSink;

impl TelemetrySink for NoopSink {
    fn send_batch<'a>(
        &'a self,
        _batch: &'a BatchRequest,
        _auth: &'a TelemetryAuth,
    ) -> SinkFuture<'a, Result<(), TelemetryError>> {
        box_sink_future(async { Ok(()) })
    }
}

/// Dual-write sink used during rollout to send each batch to a primary and
/// shadow destination.
///
/// Always invokes the shadow sink even when the primary fails, and returns the
/// primary sink's outcome while logging shadow errors.
pub struct FanoutSink {
    primary: Arc<dyn TelemetrySink>,
    shadow: Arc<dyn TelemetrySink>,
}

impl FanoutSink {
    pub fn new(primary: Arc<dyn TelemetrySink>, shadow: Arc<dyn TelemetrySink>) -> Self {
        Self { primary, shadow }
    }
}

impl TelemetrySink for FanoutSink {
    fn send_batch<'a>(
        &'a self,
        batch: &'a BatchRequest,
        auth: &'a TelemetryAuth,
    ) -> SinkFuture<'a, Result<(), TelemetryError>> {
        box_sink_future(async move {
            let primary_result = self.primary.send_batch(batch, auth).await;
            if let Err(err) = self.shadow.send_batch(batch, auth).await {
                log::warn!("Shadow telemetry sink failed: {err}");
            }
            primary_result
        })
    }
}

#[cfg(target_family = "wasm")]
pub(crate) fn box_sink_future<'a, F, T>(fut: F) -> SinkFuture<'a, T>
where
    F: std::future::Future<Output = T> + 'a,
{
    fut.boxed_local()
}

#[cfg(not(target_family = "wasm"))]
pub(crate) fn box_sink_future<'a, F, T>(fut: F) -> SinkFuture<'a, T>
where
    F: std::future::Future<Output = T> + Send + 'a,
{
    fut.boxed()
}

#[cfg(test)]
#[path = "sink_tests.rs"]
mod tests;
