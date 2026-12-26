# `cognix_telemetry_sdk`

First-party telemetry SDK replacing the vendored RudderStack message structs with a typed, versioned contract targeting `POST /telemetry/v1/batch`.

The core crate has no `cognix_*` or `cognixui_*` dependencies and compiles for both native and `wasm32-unknown-unknown`.

## Features

- *(default)*: wire schema (`BatchRequest`, `TelemetryRecord`, `ClientContext`, `OsContext`), config validation, chunking, HTTP status classification, runtime-agnostic `RetryPolicy`, and `TelemetrySink` (`NoopSink`, `FanoutSink`).
- `cognix-http-client`: enables `CognixHttpSink` and `default_http_client()` over the workspace `http_client::Client` (request/response hooks and automatic `X-Cognix-*` headers).
- `test-util`: forwards `test-util` to `http_client` so `default_http_client()` builds a test client without loading TLS certificates or system proxies.

## Ingest Contract (`schema_version = 1`)

- Endpoint: `POST /telemetry/v1/batch`
- Headers:
  - `Content-Type: application/json`
  - `X-Cognix-Telemetry-Key: <channel write key>`
  - `Authorization: Bearer <access token>` *(optional; attached when signed in)*
- Semantics:
  - `batch_id` and per-event `event_id` (UUID v4) support server-side idempotency on retry.
  - `client_context` is sent once per batch.
  - `contains_ugc` is a first-class boolean field; the server routes UGC vs. non-UGC retention.
  - `2xx` succeeds; `408`, `429`, and `5xx` are retryable (honoring integer `Retry-After`); other `4xx` are permanent.

See [TECH.md](../../specs/first-party-telemetry-sdk/TECH.md) for the client design, [SERVER_INGEST.md](../../specs/first-party-telemetry-sdk/SERVER_INGEST.md) for the backend endpoint specification, and [ROLLOUT.md](../../specs/first-party-telemetry-sdk/ROLLOUT.md) for the staged rollout runbook.
