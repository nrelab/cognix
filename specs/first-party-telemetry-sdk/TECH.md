# First-Party Server Telemetry SDK (Replacing RudderStack) — Tech Spec

## Context

Cognix currently emits client telemetry to RudderStack's HTTP API (`/v1/batch`) without depending on the `rudder-sdk-rust` Cargo crate. Instead, the repo vendors RudderStack's message structs under an MIT license and sends JSON batches through `http_client::Client`. All 21 `register_telemetry_event!` registrations across 18 files and ~834 send-macro call sites are already decoupled from RudderStack behind `cognix_core::telemetry::TelemetryEvent` and `cognixui_core::telemetry::EventStore`.

This spec defines a first-party, shared workspace crate (`crates/cognix_telemetry_sdk`) and a bespoke ingestion contract (`POST /telemetry/v1/batch` on `platform.khulnasoft.com`) to replace RudderStack.

### Agreed Design Decisions

- **Endpoint & wire format:** Bespoke `POST /telemetry/v1/batch` on `platform.khulnasoft.com`; drop RudderStack/Segment message variants (`Page`, `Screen`, `Group`, `Alias`) and Amplitude-specific `integrations.Amplitude.session_id`.
- **Auth model:** Optional `Authorization: Bearer <token>` when signed in + channel write key (`X-Cognix-Telemetry-Key`) for anonymous/pre-login events and rate limiting.
- **Crate boundary:** Shared workspace crate `crates/cognix_telemetry_sdk` reusable by `app`, `cognix_tui`, and server/CLI consumers.
- **Downstream analytics:** Query our own warehouse directly; server owns ingestion, schema routing, and retention (UGC vs. non-UGC).

### Relevant Code

- [`crates/cognix_core/src/telemetry.rs (20-198) @ 6c68647`](https://github.com/iscexpo-dev/cognix/blob/6c686474bc6f6a83098a2ca6a4581e7b8ff2f121/crates/cognix_core/src/telemetry.rs#L20-L198) — `TelemetryEvent`, `TelemetryEventDesc`, `EnablementState`, `register_telemetry_event!`, and async send macros (unchanged).
- [`crates/cognixui_core/src/telemetry/event_store.rs (1-204) @ 6c68647`](https://github.com/iscexpo-dev/cognix/blob/6c686474bc6f6a83098a2ca6a4581e7b8ff2f121/crates/cognixui_core/src/telemetry/event_store.rs#L1-L204) — global `EventStore` (`MAX_BUFFER_SIZE = 1024`), 5-minute session boundary, `AppActive` collapsing.
- [`crates/cognix_core/src/channel/config.rs (75-109) @ 6c68647`](https://github.com/iscexpo-dev/cognix/blob/6c686474bc6f6a83098a2ca6a4581e7b8ff2f121/crates/cognix_core/src/channel/config.rs#L75-L109) — `TelemetryConfig`, `RudderStackConfig`, `RudderStackDestination`.
- [`crates/cognix_core/src/channel/state.rs (290-314) @ 6c68647`](https://github.com/iscexpo-dev/cognix/blob/6c686474bc6f6a83098a2ca6a4581e7b8ff2f121/crates/cognix_core/src/channel/state.rs#L290-L314) — `rudderstack_non_ugc_destination()` and `rudderstack_ugc_destination()`.
- [`app/src/server/telemetry/mod.rs (1-411) @ 6c68647`](https://github.com/iscexpo-dev/cognix/blob/6c686474bc6f6a83098a2ca6a4581e7b8ff2f121/app/src/server/telemetry/mod.rs#L1-L411) — `TelemetryApi`, HTTP client builder (`https_only`, 55s idle timeout, 10s connect timeout), batch partitioning, disk persistence.
- [`app/src/server/telemetry/rudder_message.rs (1-249) @ 6c68647`](https://github.com/iscexpo-dev/cognix/blob/6c686474bc6f6a83098a2ca6a4581e7b8ff2f121/app/src/server/telemetry/rudder_message.rs#L1-L249) — vendored Segment/Rudder wire types to retire.
- [`app/src/server/telemetry/collector.rs (1-229) @ 6c68647`](https://github.com/iscexpo-dev/cognix/blob/6c686474bc6f6a83098a2ca6a4581e7b8ff2f121/app/src/server/telemetry/collector.rs#L1-L229) — `TelemetryCollector` singleton (30s flush, 60s active-usage heartbeat, 5s shutdown timeout, disk drain on startup).
- [`app/src/server/telemetry/context.rs (1-99) @ 6c68647`](https://github.com/iscexpo-dev/cognix/blob/6c686474bc6f6a83098a2ca6a4581e7b8ff2f121/app/src/server/telemetry/context.rs#L1-L99) — static `TelemetryContext` (`os`, WASM `userAgent`).
- [`app/src/server/telemetry_ext.rs (1-127) @ 6c68647`](https://github.com/iscexpo-dev/cognix/blob/6c686474bc6f6a83098a2ca6a4581e7b8ff2f121/app/src/server/telemetry_ext.rs#L1-L127) — `Event` → Rudder batch conversion, unconditional UGC secret redaction, `release_mode` mapping, Amplitude `session_id` injection.
- [`app/src/server/server_api.rs (372-373) @ 6c68647`](https://github.com/iscexpo-dev/cognix/blob/6c686474bc6f6a83098a2ca6a4581e7b8ff2f121/app/src/server/server_api.rs#L372-L373) — existing TODO to decouple `TelemetryApi` from `ServerApi`.
- [`app/src/settings/privacy.rs (175-225) @ 6c68647`](https://github.com/iscexpo-dev/cognix/blob/6c686474bc6f6a83098a2ca6a4581e7b8ff2f121/app/src/settings/privacy.rs#L175-L225) — `PrivacySettingsSnapshot::should_disable_telemetry()` and `should_collect_ai_ugc_telemetry()`.
- [`app/src/auth/auth_manager.rs (455-488) @ 6c68647`](https://github.com/iscexpo-dev/cognix/blob/6c686474bc6f6a83098a2ca6a4581e7b8ff2f121/app/src/auth/auth_manager.rs#L455-L488) — immediate identify + login flush.
- [`app/src/system/info.rs (169-205) @ 6c68647`](https://github.com/iscexpo-dev/cognix/blob/6c686474bc6f6a83098a2ca6a4581e7b8ff2f121/app/src/system/info.rs#L169-L205) — `MemoryUsageHigh` continues reporting `rss` for dashboard continuity.
- [`crates/http_client/src/lib.rs (23-100) @ 6c68647`](https://github.com/iscexpo-dev/cognix/blob/6c686474bc6f6a83098a2ca6a4581e7b8ff2f121/crates/http_client/src/lib.rs#L23-L100) — shared async HTTP client with WASM support, request/response hooks, and `X-Cognix-*` headers.
- [`script/prepare_bundled_resources (101) @ 6c68647`](https://github.com/iscexpo-dev/cognix/blob/6c686474bc6f6a83098a2ca6a4581e7b8ff2f121/script/prepare_bundled_resources#L101) & [`script/windows/prepare_bundled_resources.ps1 (135) @ 6c68647`](https://github.com/iscexpo-dev/cognix/blob/6c686474bc6f6a83098a2ca6a4581e7b8ff2f121/script/windows/prepare_bundled_resources.ps1#L135) — vendored `rudder-sdk-rust` MIT license entries.

### Bugs Fixed as Part of Replacement

1. [`app/src/server/telemetry/mod.rs:365-370`](https://github.com/iscexpo-dev/cognix/blob/6c686474bc6f6a83098a2ca6a4581e7b8ff2f121/app/src/server/telemetry/mod.rs#L365-L370): An `is_connect()` error while sending the UGC batch returns `Ok(())` immediately, skipping the non-UGC batch.
2. [`app/src/server/telemetry/collector.rs:155-162`](https://github.com/iscexpo-dev/cognix/blob/6c686474bc6f6a83098a2ca6a4581e7b8ff2f121/app/src/server/telemetry/collector.rs#L155-L162): Persisted events on disk are deleted regardless of flush outcome, losing events on transient network failures.
3. [`app/src/server/telemetry/context.rs:62-77`](https://github.com/iscexpo-dev/cognix/blob/6c686474bc6f6a83098a2ca6a4581e7b8ff2f121/app/src/server/telemetry/context.rs#L62-L77): `attach_context()` overwrites existing context and duplicates `context` on both the outer `Batch` and each inner item.
4. [`crates/cognixui_core/src/telemetry/event_store.rs:9-21`](https://github.com/iscexpo-dev/cognix/blob/6c686474bc6f6a83098a2ca6a4581e7b8ff2f121/crates/cognixui_core/src/telemetry/event_store.rs#L9-L21): `BoundedVecDeque(1024)` silently drops older events with no counter.

## Proposed Changes

### 1. Wire Protocol (`POST /telemetry/v1/batch`)

Headers:
- `Content-Type: application/json`
- `X-Cognix-Telemetry-Key: <channel write key>` (required for channel scoping and anonymous rate limiting)
- `Authorization: Bearer <access token>` (optional; included when signed in so the server can cross-check `user_id`)
- Standard `X-Cognix-Client-Version`, `X-Cognix-OS-*`, and `X-Cognix-Client-ID` headers added automatically by `http_client::Client`

Request body (`schema_version = 1`):

```json
{
  "schema_version": 1,
  "batch_id": "550e8400-e29b-41d4-a716-446655440000",
  "sent_at": "2026-12-26T00:00:00Z",
  "client_context": {
    "os": { "category": "macos", "name": "macOS", "version": "15.2" },
    "user_agent": null,
    "release_mode": "stable_release",
    "app_version": "0.1.0",
    "client_id": "desktop"
  },
  "dropped_event_count": 0,
  "events": [
    {
      "event_id": "6ba7b810-9dad-11d1-80b4-00c04fd430c8",
      "kind": "track",
      "event_name": "Feature.Action.Completed",
      "user_id": "uid_123",
      "anonymous_id": "anon_456",
      "session_id": 1766707200,
      "occurred_at": "2026-12-26T00:00:00Z",
      "contains_ugc": false,
      "payload": { "success": true }
    },
    {
      "event_id": "6ba7b811-9dad-11d1-80b4-00c04fd430c8",
      "kind": "identify",
      "user_id": "uid_123",
      "anonymous_id": "anon_456",
      "session_id": 1766707200,
      "occurred_at": "2026-12-26T00:00:00Z",
      "contains_ugc": false
    }
  ]
}
```

Key properties:
- `batch_id` and per-event `event_id` (UUID v4) enable server-side idempotent deduplication across retries.
- `client_context` is attached **once** per batch instead of repeated on every event.
- `contains_ugc` is a first-class boolean field; the server routes UGC and non-UGC events to separate storage/retention tables without needing two client write keys.
- `session_id` replaces `integrations.Amplitude.session_id` (Unix timestamp derived from `Event::session_created_at`).
- `dropped_event_count` reports ring-buffer evictions since the previous successful flush.

HTTP status classification:
- `2xx` → success (`Ok(())`)
- `408`, `429`, `5xx` → retryable (honor `Retry-After` if present, up to `max_retries` with bounded exponential backoff)
- Other `4xx` → permanent failure (log and drop; do not retain on disk)
- Connection error (`reqwest::Error::is_connect()` on native) → retryable / warn without crashing or short-circuiting other batches

### 2. Shared Workspace Crate: `crates/cognix_telemetry_sdk`

Core crate stays **free of `cognix_*` and `cognixui_*` dependencies** so server/CLI/TUI consumers don't pull in UI/OS crates. Optional Cargo feature `cognix-http-client` enables the adapter over `http_client::Client` for `app` and `cognix_tui`.

Modules:
- `schema.rs` — `SCHEMA_VERSION`, `BatchRequest`, `TelemetryRecord`, `RecordKind` (`Identify` | `Track`), `ClientContext`, `OsContext`.
- `config.rs` — `TelemetrySdkConfig` (endpoint URL, write key, `max_batch_events`, `max_batch_bytes`, `max_retries`, `initial_backoff`, `max_backoff`), `TelemetryAuth`.
- `error.rs` — `TelemetryError` (`Retryable`, `Permanent`, `Serialization`, `InvalidConfig`, `Transport`) with `is_retryable()` helper.
- `batching.rs` — `chunk_events()` splitting records by count and approximate serialized JSON byte size; `classify_status()` mapping HTTP codes to retryability.
- `sink.rs` — WASM-safe `TelemetrySink` trait (boxed `Send` future on native, `LocalBoxFuture` on WASM), `NoopSink`, `FanoutSink` (for dual-write rollout).
- `retry.rs` — `RetryPolicy` (bounded exponential backoff + `Retry-After` parsing) independent of any specific async sleep timer so callers supply their runtime's timer.
- `http_client_sink.rs` *(feature `cognix-http-client`)* — `CognixHttpSink` wrapping `http_client::Client`, attaching `X-Cognix-Telemetry-Key` and optional `Authorization: Bearer ...`, and exposing `default_http_client()` (`https_only(true)`, 55s idle timeout, 10s connect timeout).

### 3. Config & Client Integration (Implemented Behind Flags)

1. **Channel config (`crates/cognix_core/src/channel/config.rs`, `state.rs`)**:
   - Added `pub first_party_config: Option<FirstPartyTelemetryConfig>` with `#[serde(default)]` alongside `rudderstack_config`:
     - `endpoint_url: Cow<'static, str>` (e.g. `https://platform.khulnasoft.com/telemetry/v1/batch`)
     - `write_key: Cow<'static, str>`
   - Added `ChannelState::first_party_telemetry_config()`.
   - Kept `rudderstack_config` optional until dual-write completes.
2. **Event store & auth (`crates/cognixui_core/src/telemetry/`, `app/src/auth/auth_state.rs`)**:
   - Added `dropped_event_count` tracking to `EventStore` and exposed `flush_events_with_stats()` (preserving `flush_events()`).
   - Added `AuthState::cached_bearer_token()` so telemetry attaches `Authorization: Bearer ...` when already signed in without triggering a token refresh.
3. **Client adapter (`app/src/server/telemetry/`, `app/src/server/telemetry_ext.rs`, `app/src/server/server_api.rs`)**:
   - Added `TelemetryExt::to_telemetry_record()` (running `secret_redaction::redact_secrets_in_value()` unconditionally when `contains_ugc == true`) and `first_party_client_context()`.
   - `TelemetryApi::new()` now constructs its client via `cognix_telemetry_sdk::default_http_client()` stored as `Arc<http_client::Client>`.
   - `dispatch_events()` routes via `FirstPartyTelemetryOnly`, `FirstPartyTelemetryDualWrite` (RudderStack primary, first-party shadow), or legacy RudderStack.
   - `send_records_to_first_party()` enforces `should_disable_telemetry()` and `should_collect_ai_ugc_telemetry()`, chunks via `chunk_events()`, and sends `dropped_event_count` on the first chunk.
   - Fixed the RudderStack UGC `is_connect()` early-return bug with a labeled loop (`'destinations:`) so a connect error on the UGC batch still attempts the non-UGC batch.
   - Added `cognix_telemetry_events.json` spool path and `filter_non_ugc_records()` so `contains_ugc == true` records are never persisted to disk.
   - Added `should_delete_persisted_file()` and updated `TelemetryCollector::flush_persisted_events_from_disk()` to drain both `cognix_telemetry_events.json` and legacy `rudder_telemetry_events.json`, retaining spool files on retryable/connect/timeout errors.
4. **Feature flags (`crates/cognix_features/src/lib.rs`, `app/Cargo.toml`, `app/src/lib.rs`)**:
   - Added `FirstPartyTelemetryDualWrite` (`first_party_telemetry_dual_write`) and `FirstPartyTelemetryOnly` (`first_party_telemetry_only`).
   - **Rollout status (Stage 1 — Dogfood):** `FeatureFlag::FirstPartyTelemetryDualWrite` is enabled in `DOGFOOD_FLAGS`. Activation remains safely gated on `ChannelState::first_party_telemetry_config().is_some()`, so Dogfood builds dual-write only after `first_party_config` is populated in the channel config. `FirstPartyTelemetryOnly` remains off until parity is verified.

Moving sink ownership off `ServerApi` into `TelemetryCollector` / a dedicated singleton provider (the `TODO(jeff)` in `app/src/server/server_api.rs:372`) is deferred to a follow-up cleanup PR so all existing `ServerApi` callers remain unchanged during rollout.

### Tradeoffs Considered

- **Pure core crate + optional `cognix-http-client` feature** vs. always depending on `http_client`: Keeping the core pure avoids dragging `cognix_core`/`cognixui_core` into headless server/CLI consumers while still letting `app` reuse `http_client::Client` hooks and automatic `X-Cognix-*` headers.
- **Single endpoint with `contains_ugc` flag** vs. two endpoints/write keys: A single endpoint simplifies client batching, removes the UGC early-return bug, and keeps retention enforcement centralized on the server where policy updates don't require client releases.
- **Caller-provided timer for retries** vs. hardcoding `tokio::time::sleep`: Keeps `crates/cognix_telemetry_sdk` compatible with both WASM and Cognix's custom `cognixui::r#async::Timer` executor.

## End-to-End Flow

```mermaid
flowchart LR
    Events["21 TelemetryEvent enums (~834 call sites)"] --> Store["EventStore (ring buffer + drop counter)"]
    Store --> Redact["UGC filter + unconditional secret redaction"]
    Redact --> Convert["Convert to TelemetryRecord (UUID event_id)"]
    Convert --> Chunk["cognix_telemetry_sdk::chunk_events"]
    Chunk --> Flag{"Rollout FeatureFlag"}
    Flag -->|"Legacy"| Rudder["RudderStackSink (/v1/batch)"]
    Flag -->|"Dual-write"| Fanout["FanoutSink (primary + shadow)"]
    Flag -->|"Cutover"| FirstParty["CognixHttpSink (/telemetry/v1/batch)"]
    Fanout --> Rudder
    Fanout --> FirstParty
    FirstParty --> Server["platform.khulnasoft.com ingest (dedupe by event_id, route UGC vs non-UGC)"]
```

## Testing and Validation

- **SDK unit tests (`crates/cognix_telemetry_sdk`)** — in separate `*_tests.rs` files per repo convention:
  - `schema_tests.rs`: JSON serialization shape matches `/telemetry/v1/batch` contract; `None` optional fields omitted; `schema_version == 1`; round-trip deserialize.
  - `batching_tests.rs`: chunking respects `max_batch_events`, `max_batch_bytes`, oversized single events (emitted solo rather than dropped/infinite loop), and empty inputs.
  - `retry_tests.rs`: status classification (`2xx`, `408`, `429`, `5xx`, `4xx`), `Retry-After` parsing (integer seconds), exponential backoff cap, `max_retries` enforcement.
  - `sink_tests.rs`: `FanoutSink` invokes all sinks even when one fails; `NoopSink` succeeds; `CognixHttpSink` header/auth behavior verified with `mockito` (feature-gated native tests).
- **WASM build check:** `cargo check -p cognix_telemetry_sdk --target wasm32-unknown-unknown` ensures no blocking or native-only leaks enter the core crate.
- **App integration & parity checks (follow-up PR):**
  - Verify UGC redaction runs identically on the new `TelemetryRecord` conversion path.
  - Verify `contains_ugc == true` records are never persisted to disk.
  - Verify failed flush retains the disk spool file and succeeds on next startup.
  - Verify dual-write parity across `Dogfood`/`Preview`: event counts, `user_id`/`anonymous_id` join rates, `session_id` continuity, and `dropped_event_count`.

## Parallelization

Once `crates/cognix_telemetry_sdk` (wire schema + trait) lands, the remaining work splits cleanly into independent tracks:

```mermaid
flowchart LR
    SDK["1. crates/cognix_telemetry_sdk (schema + traits + tests)"] --> Server["2a. Server ingest: POST /telemetry/v1/batch"]
    SDK --> Client["2b. Client integration: app/ + channel config + dual-write"]
    SDK --> Web["2c. Web SPA: src/telemetry/analytics.ts + CSP"]
    Server --> Rollout["3. Dogfood dual-write parity validation"]
    Client --> Rollout
    Rollout --> Cleanup["4. Remove RudderStack types, license, config"]
```

| Track | Owns | Execution mode | Branch / Coordination |
|---|---|---|---|
| **SDK core (this change)** | `crates/cognix_telemetry_sdk/`, `Cargo.toml`, `specs/first-party-telemetry-sdk/TECH.md` | Local | Single PR; freezes `schema_version = 1` contract first. |
| **Server ingest** | `platform.khulnasoft.com` `/telemetry/v1/batch` handler, warehouse tables, dedupe by `event_id`, UGC retention split | External server repo | Starts after schema freeze; validates against `schema_tests.rs` fixtures. |
| **Client integration** | `crates/cognix_core/src/channel/`, `app/src/server/telemetry/`, `app/src/server/telemetry_ext.rs`, rollout feature flags | Local worktree | Depends on SDK crate merged; owns dual-write + spool retention fixes. |
| **Web SPA parity** | `src/telemetry/analytics.ts` and hosting CSP `connect-src` (`docs/web-app/PLAN.md`) | Local or separate repo | Independent after endpoint contract freeze. |

## Risks and Mitigations

- **Anonymous endpoint abuse / spam:** Require `X-Cognix-Telemetry-Key` and apply IP/key rate limits on the server; reject malformed or oversized payloads (`413`) as non-retryable.
- **Event loss during cutover:** Run `FanoutSink` dual-write across `Dogfood` and `Preview` before switching default; drain legacy `rudder_telemetry_events.json` for one release after cutover.
- **UGC leakage via disk spool or unredacted fields:** Retain unconditional `secret_redaction::redact_secrets_in_value()` and enforce `contains_ugc == false` filter inside the persistence helper (covered by unit test).
- **Clock skew / duplicate retries:** Server stores both `occurred_at` (client) and `received_at` (server), and deduplicates by `event_id` within a bounded window.
- **Dashboard breakage:** Preserve `release_mode` enum strings, `tag`/`app_version`, `client_id`, `session_id`, and `rss` reporting in `MemoryUsageHigh`.

## Follow-ups

- **Rollout runbook:** See [ROLLOUT.md](./ROLLOUT.md) for exact verification commands, channel config JSON patch, `cognix-server` launch flags, parity exit criteria, and staged promotion/cleanup steps.
- **Server ingest:** See [SERVER_INGEST.md](./SERVER_INGEST.md) for the complete `POST /telemetry/v1/batch` backend specification (auth fallback rules for expired cached tokens, validation limits, deduplication, UGC table split, and status contract).
- Remove `app/src/server/telemetry/rudder_message.rs`, `LICENSE-RUDDER-SDK-RUST.txt`, and entries in `script/prepare_bundled_resources` and `script/windows/prepare_bundled_resources.ps1` after cutover.
- Remove `RudderStackConfig` / `RudderStackDestination` and legacy `rudder_telemetry_events.json` drain after one stable release.
- Replace manual `record_identify_user_event` + `flush_telemetry_events` in `app/src/auth/auth_manager.rs:458-486` with a `flush_soon()` notify signal on `TelemetryCollector`.
- Consider adding native `gzip` request body compression if average batch sizes warrant it.
