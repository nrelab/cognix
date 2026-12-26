# First-Party Telemetry SDK — Rollout Runbook

Paired with [TECH.md](./TECH.md) and [SERVER_INGEST.md](./SERVER_INGEST.md).

## Current Stage

- **Stage 1 — Dogfood Dual-Write:** **Enabled in code** (`FeatureFlag::FirstPartyTelemetryDualWrite` is in `DOGFOOD_FLAGS` at `crates/cognix_features/src/lib.rs`).
- **Safety gate:** dual-write only activates when `telemetry_config.first_party_config` is present in the channel config manifest. RudderStack remains the primary sink and `FirstPartyTelemetryOnly` stays off.

---

## Step 1: Verify Client Build & Tests (`cognix`)

Restore the missing sibling package (`/Users/khulnasoft/cognix-vendor/vendor/block-0.1.6`) via `cognix-vendor sync`, then run:

```bash
cargo nextest run -p cognix_telemetry_sdk
cargo nextest run -p cognixui_core -E 'test(event_store)'
cargo nextest run -p cognix -E 'test(telemetry)'
cargo clippy -p cognix_telemetry_sdk --all-targets --all-features -- -D warnings
cargo clippy -p cognix --features first_party_telemetry_dual_write,first_party_telemetry_only --tests -- -D warnings
cargo check -p cognix_telemetry_sdk --target wasm32-unknown-unknown
```

---

## Step 2: Configure Channel Manifests & Start `cognix-server`

Operational channel manifests live outside this repository (`COGNIX_CHANNEL_CONFIG_DIR`, or `../channel-configs` per `script/macos/bundle:60-68`). The generator binary is pinned in `script/install_channel_config` (`nrelab/cognix-channel-config@9d937444`).

Add `first_party_config` inside `telemetry_config` for `local` and `dev` first (then `preview` and `stable` in later stages):

```json
{
  "telemetry_config": {
    "telemetry_file_name": "cognix-telemetry.log",
    "rudderstack_config": { "...": "keep existing during dual-write" },
    "first_party_config": {
      "endpoint_url": "https://platform.khulnasoft.com/telemetry/v1/batch",
      "write_key": "<channel-write-key>"
    }
  }
}
```

Start `cognix-server` with explicit keys, durable partitioned JSONL output, and rate limiting:

```bash
COGNIX_SERVER_ADDR=0.0.0.0:8080 \
COGNIX_SERVER_DEV_TOKEN=<ops-token> \
COGNIX_SERVER_TELEMETRY_KEYS=<local-key>,<dev-key> \
COGNIX_SERVER_TELEMETRY_DIR=/var/lib/cognix/telemetry \
COGNIX_SERVER_TELEMETRY_RATE_LIMIT=120 \
./target/release/cognix-server
```

Verify ingestion and monitor parity metrics:

```bash
curl -fsS https://platform.khulnasoft.com/telemetry/v1/stats \
  -H "Authorization: Bearer <ops-token>" | jq .
```

### Dogfood Parity Exit Criteria

Before promoting to Stage 2, confirm:
- `sink_write_errors == 0`
- `non_ugc.jsonl` and `ugc.jsonl` are strictly separated (`contains_ugc == false` vs `true`)
- Event volume matches RudderStack within expected tolerance (including `Identify`, `Active App Usage`, and `MemoryUsageHigh.payload.rss`)
- `invalid_auth_fallback` and `rate_limited` rates are within normal bounds
- `dropped_event_count` stays near zero during normal sessions

---

## Step 3: Stage 2 — Preview Dual-Write

1. Populate `first_party_config` in the `preview` channel manifest (and add its write key to `COGNIX_SERVER_TELEMETRY_KEYS`).
2. Move `FeatureFlag::FirstPartyTelemetryDualWrite` from `DOGFOOD_FLAGS` to `PREVIEW_FLAGS` in `crates/cognix_features/src/lib.rs` (Preview flags are automatically included in Dogfood builds).
3. Repeat parity verification across Preview traffic.

---

## Step 4: Stage 3 — Cutover (`FirstPartyTelemetryOnly`)

1. Add `FeatureFlag::FirstPartyTelemetryOnly` to `DOGFOOD_FLAGS` → verify → move to `PREVIEW_FLAGS` → verify.
2. Promote to Stable in three files (per `promote-feature` skill):
   - Add `"first_party_telemetry_only"` to `default = [...]` in `app/Cargo.toml`.
   - Keep `#[cfg(feature = "first_party_telemetry_only")] FeatureFlag::FirstPartyTelemetryOnly` in `app/src/lib.rs` (already wired).
   - Remove `FeatureFlag::FirstPartyTelemetryOnly` from `PREVIEW_FLAGS` / `DOGFOOD_FLAGS` in `crates/cognix_features/src/lib.rs`.
3. Keep the legacy `rudder_telemetry_events.json` startup drain for **one stable release** so final-session events from upgraded clients are not lost.

---

## Step 5: Cleanup PR (After 1–2 Stable Releases)

- Delete `app/src/server/telemetry/rudder_message.rs` and `app/src/server/telemetry/LICENSE-RUDDER-SDK-RUST.txt`.
- Remove `rudder-sdk-rust` entries from `script/prepare_bundled_resources` and `script/windows/prepare_bundled_resources.ps1`.
- Remove `RudderStackConfig`, `RudderStackDestination`, `rudderstack_config`, and legacy RudderStack helpers in `crates/cognix_core/src/channel/` and `app/src/server/telemetry/`.
- Remove `FirstPartyTelemetryDualWrite` and `FirstPartyTelemetryOnly` using the `remove-feature-flag` skill.
- Optionally decouple `TelemetryApi` off `ServerApi` (`app/src/server/server_api.rs:372`).
