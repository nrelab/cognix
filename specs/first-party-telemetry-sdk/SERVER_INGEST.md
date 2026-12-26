# Server Ingest Contract — `POST /telemetry/v1/batch`

Backend specification paired with [TECH.md](./TECH.md) and [`crates/cognix_telemetry_sdk`](../../crates/cognix_telemetry_sdk/src/schema.rs).
The client SDK freezes `schema_version = 1`; the server at `platform.khulnasoft.com` implements this endpoint so clients can migrate off RudderStack without changing event call sites.

## Endpoint & Headers

- **Method & path:** `POST /telemetry/v1/batch`
- **Transport:** HTTPS only
- **Request headers:**
  - `Content-Type: application/json` (required)
  - `X-Cognix-Telemetry-Key: <channel_write_key>` (required; identifies the channel/app and scopes rate limiting for anonymous traffic)
  - `Authorization: Bearer <access_token>` (optional; sent when signed in without triggering a token refresh)
  - Standard client headers added automatically by `http_client::Client`: `X-Cognix-Client-Version`, `X-Cognix-OS-Category`, `X-Cognix-OS-Name`, `X-Cognix-OS-Version`, `X-Cognix-OS-Linux-Kernel-Version`, `X-Cognix-Client-ID`

## Authentication & Authorization Rules

1. Reject missing or unknown `X-Cognix-Telemetry-Key` with `401 Unauthorized` (client treats as permanent and will not retry).
2. If `Authorization: Bearer <token>` is present:
   - Verify the token.
   - If valid, attach the verified `auth_user_id` to ingested rows and flag mismatches against event-level `user_id` (prefer verified `auth_user_id` in trusted analytics views; do not trust spoofed `user_id` from unauthenticated requests).
   - If the token is expired/invalid, **accept the batch as anonymous** (or emit a `token_expired` metric) rather than returning `401`, because the client sends telemetry with a cached non-refreshed token and treats `401` as a permanent drop.
3. Rate limit anonymous requests by `(write_key, client_ip)` and authenticated requests by `(write_key, auth_user_id)`. Return `429 Too Many Requests` with an integer `Retry-After` header in seconds when throttled.

## Request Payload (`schema_version = 1`)

Matches [`BatchRequest`](../../crates/cognix_telemetry_sdk/src/schema.rs) verbatim:

```json
{
  "schema_version": 1,
  "batch_id": "550e8400-e29b-41d4-a716-446655440000",
  "sent_at": "2026-12-26T00:00:00Z",
  "client_context": {
    "os": {
      "category": "macos",
      "name": "macOS",
      "version": "15.2"
    },
    "release_mode": "stable_release",
    "app_version": "0.1.0",
    "client_id": "desktop"
  },
  "dropped_event_count": 2,
  "events": [
    {
      "event_id": "6ba7b810-9dad-11d1-80b4-00c04fd430c8",
      "kind": "identify",
      "user_id": "uid_1",
      "anonymous_id": "anon_1",
      "session_id": 100,
      "occurred_at": "2026-12-26T00:00:00Z",
      "contains_ugc": false
    },
    {
      "event_id": "6ba7b811-9dad-11d1-80b4-00c04fd430c8",
      "kind": "track",
      "event_name": "Feature.Action.Completed",
      "user_id": "uid_1",
      "anonymous_id": "anon_1",
      "session_id": 100,
      "occurred_at": "2026-12-26T00:00:00Z",
      "contains_ugc": true,
      "payload": {
        "success": true
      }
    }
  ]
}
```

### Field Validation

| Field | Required | Constraints |
|---|---|---|
| `schema_version` | Yes | Must be `1`; return `400` or `422` for unsupported versions. |
| `batch_id` | Yes | UUID v4 string. |
| `sent_at` | Yes | RFC 3339 UTC timestamp. |
| `client_context` | Yes | Object with required `release_mode`; optional `os`, `user_agent`, `app_version`, `client_id`. |
| `client_context.release_mode` | Yes | One of `stable_release`, `preview_release`, `local`, `integration_test`, `dev_release`, `oss_release`. |
| `dropped_event_count` | No | Unsigned integer (`0` if omitted). Record as a pipeline health metric. |
| `events` | Yes | Array of `TelemetryRecord` (recommended server max: 500 events / 2 MiB uncompressed; return `413` above limit). |
| `events[].event_id` | Yes | UUID v4 string; deduplication key. |
| `events[].kind` | Yes | `"identify"` or `"track"`. |
| `events[].event_name` | Conditional | Required for `"track"`; omitted for `"identify"`. |
| `events[].user_id` | No | Optional string UID. |
| `events[].anonymous_id` | Yes | Non-empty string. |
| `events[].session_id` | Yes | Unix timestamp in seconds (`i64`). |
| `events[].occurred_at` | Yes | RFC 3339 UTC timestamp. |
| `events[].contains_ugc` | Yes | Boolean; drives storage/retention routing. |
| `events[].payload` | No | Arbitrary JSON object/value; omitted on `"identify"`. |

## Processing & Storage Semantics

1. **Idempotency:** Deduplicate events by `event_id` (within at least a 24h–7d ingestion window) so client retries after timeouts/5xx/startup spool drains never double-count rows.
2. **Server timestamps:** Always store both `occurred_at` (client clock) and `received_at` (server clock) to handle client clock skew.
3. **UGC vs. non-UGC routing:**
   - Partition ingested events by `contains_ugc`.
   - Route `contains_ugc == false` to the standard product telemetry table/retention policy.
   - Route `contains_ugc == true` to the isolated UGC table/bucket with stricter access controls and shorter retention.
   - Treat client-side secret redaction as defense-in-depth; optionally run a server-side redaction sweep before writing UGC payloads to the warehouse.
4. **Suggested response body on success (`202 Accepted` or `200 OK`):**
   ```json
   {
     "accepted": 2,
     "deduplicated": 0
   }
   ```
   The client only checks HTTP status (`2xx` = success) and `Retry-After` on retryable errors.

## HTTP Status Contract

| Status | Client behavior | When to return |
|---|---|---|
| `200 OK` / `202 Accepted` | Success; deletes spool file | Batch validated and durably accepted/enqueued |
| `400 Bad Request` / `422 Unprocessable Entity` | Permanent; drops batch | Invalid JSON, unsupported `schema_version`, missing required fields |
| `401 Unauthorized` | Permanent; drops batch | Missing or invalid `X-Cognix-Telemetry-Key` |
| `413 Payload Too Large` | Permanent; drops batch | Exceeds server body size or event count limit |
| `408 Request Timeout` | Retryable; retains spool file | Request body timed out |
| `429 Too Many Requests` | Retryable; honors integer `Retry-After` | Rate limit exceeded |
| `5xx Server Error` | Retryable; retains spool file | Temporary ingest/queue/storage failure |

## Implementation Status (`cognix-server`)

Implemented in `/Users/khulnasoft/cognix-server/`:
- `POST /telemetry/v1/batch` — schema validation, `event_id` deduplication, `contains_ugc` partitioning, anonymous fallback on invalid/expired Bearer tokens, bounded fixed-window rate limiting (`429` + `Retry-After`), and optional partitioned JSONL output (`non_ugc.jsonl`, `ugc.jsonl`).
- `GET /telemetry/v1/stats` — authenticated aggregate metrics endpoint for dual-write parity checks.
- Config flags / env vars: `--telemetry-keys` (`COGNIX_SERVER_TELEMETRY_KEYS`), `--telemetry-dir` (`COGNIX_SERVER_TELEMETRY_DIR`), `--telemetry-rate-limit` (`COGNIX_SERVER_TELEMETRY_RATE_LIMIT`).
- Verified via live HTTP smoke test (`POST /telemetry/v1/batch` → `202`, retry dedupe → `202` with `deduplicated: 2`, `GET /telemetry/v1/stats` → `200`, `non_ugc.jsonl` = 1 line, `ugc.jsonl` = 1 line).

## Rollout Checklist (Server)

1. Provision staging and production `write_key`s and populate `first_party_config` in channel configs.
2. Deploy `POST /telemetry/v1/batch` with `event_id` deduplication, `contains_ugc` split, and metrics for `accepted`, `deduplicated`, `dropped_event_count`, `invalid_auth_fallback`, and `429`/`5xx` rates.
3. Enable `FirstPartyTelemetryDualWrite` for Dogfood/Preview and verify parity against RudderStack (event counts, `user_id`/`anonymous_id` join rates, `session_id` continuity, `MemoryUsageHigh.payload.rss`).
4. Flip `FirstPartyTelemetryOnly` for progressive rollout, then retire RudderStack credentials and tables after the transition window.
