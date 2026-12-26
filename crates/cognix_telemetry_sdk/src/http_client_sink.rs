use std::sync::Arc;

use crate::batching::classify_status;
use crate::config::{TELEMETRY_KEY_HEADER, TelemetryAuth, TelemetrySdkConfig};
use crate::error::TelemetryError;
use crate::schema::BatchRequest;
use crate::sink::{SinkFuture, TelemetrySink, box_sink_future};

/// Builds the recommended `http_client::Client` for sending telemetry batches.
pub fn default_http_client() -> http_client::Client {
    cfg_if::cfg_if! {
        if #[cfg(feature = "test-util")] {
            http_client::Client::new_for_test()
        } else if #[cfg(target_family = "wasm")] {
            http_client::Client::default()
        } else {
            use std::time::Duration;

            /// Idle pool timeout kept below the typical 60s ALB timeout.
            const POOL_IDLE_TIMEOUT: Duration = Duration::from_secs(55);
            /// TCP/TLS connect timeout for outbound telemetry requests.
            const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

            http_client::Client::from_client_builder(
                reqwest::Client::builder()
                    .https_only(true)
                    .pool_idle_timeout(POOL_IDLE_TIMEOUT)
                    .connect_timeout(CONNECT_TIMEOUT),
            )
            .expect("telemetry http_client should construct cleanly")
        }
    }
}

/// [`TelemetrySink`] backed by the workspace `http_client::Client`.
pub struct CognixHttpSink {
    client: Arc<http_client::Client>,
    config: TelemetrySdkConfig,
}

impl CognixHttpSink {
    /// Creates a new sink after validating `config`.
    pub fn new(
        client: Arc<http_client::Client>,
        config: TelemetrySdkConfig,
    ) -> Result<Self, TelemetryError> {
        config.validate()?;
        Ok(Self { client, config })
    }

    pub fn config(&self) -> &TelemetrySdkConfig {
        &self.config
    }
}

impl TelemetrySink for CognixHttpSink {
    fn send_batch<'a>(
        &'a self,
        batch: &'a BatchRequest,
        auth: &'a TelemetryAuth,
    ) -> SinkFuture<'a, Result<(), TelemetryError>> {
        box_sink_future(async move {
            let mut request = self
                .client
                .post(&self.config.endpoint_url)
                .header(TELEMETRY_KEY_HEADER, &self.config.write_key)
                .json(batch);

            if let Some(token) = auth.bearer_token.as_deref() {
                request = request.bearer_auth(token);
            }

            let response = request.send().await.map_err(map_reqwest_error)?;
            classify_status(response.status(), response.headers())
        })
    }
}

fn map_reqwest_error(err: reqwest::Error) -> TelemetryError {
    #[cfg(not(target_family = "wasm"))]
    if err.is_connect() {
        return TelemetryError::Connect(err.to_string());
    }
    TelemetryError::Transport(err.to_string())
}
