# Phase 11F — Architecture Analysis & Proposal

## Module mass inside `cognix` (app/src, ~898k LOC)

| Module | LOC | External coupling (`use crate::X` hotspots) |
|---|---|---|
| `terminal/` | 214,230 | self 1214; →ai 391, →search 103, →server 84 |
| `ai/` | 177,895 | self 876; →terminal 274, →server 178, →ui_components 92 |
| `settings_view/` | 64,190 | →ui_components 50, →server 48, →ai 48 |
| `workspace/` | 52,477 | →ai 83, →terminal 70, →ui_components 38 |
| `editor/` | 42,669 | →ui_components 12, →util 7, →workspace 5, →server 5 — **lowest coupling** |
| `server/` | 37,605 | →ai 61, →cloud_object 35 |
| `search/` | 32,167 | self 432; →appearance 58, →server 52 |
| `drive/` | 22,274 | →cloud_object 58, →server 52 |
| `code_review/` | 21,547 | →code 32, →ui_components 14 |
| `pane_group/` | 20,371 | →ai 62, →terminal 42 |
| `persistence/` | 5,197 | →ai 15, →terminal 9 — small, moderate coupling |

## Precedent

Extraction already happens: `cognix_editor` (52.7k LOC crate) backs
`app/src/editor` (42.7k LOC view layer) — `app/src/editor/mod.rs`
re-exports `view::*` and exposes only `init(app)`. Same pattern for
`cognix_terminal`, `cognixui`, `cognixui_core`, `cognix_completer`,
`cognix_core`, `repo_metadata`, `cognix_files`, etc. The workspace is
already a partially-decomposed monorepo; the remaining mass is the
app-shell/UI layer that is inherently cross-cutting.

## Coupling reality

The app crate is **not** cleanly partitionable today:

- `terminal` ↔ `ai` is the dominant edge (391 + 274 refs) — agent
  features are woven through the terminal UI.
- Nearly every module references `server`, `cloud_object`,
  `ui_components`, `app_state` — shared infrastructure with no stable
  boundary.
- `settings_view` (64k) is mostly independent settings widgets — the
  most extractable large subtree, but it still touches
  `server`/`ai`/`appearance` pervasively.

## Proposal (evidence-gated, NOT implemented this phase)

Per the mission rules — no speculative crate boundaries — the ranked
candidates for *future* extraction, each requiring a dedicated PR with
`-Ztime-passes`/per-module attribution first:

1. **`settings_view` → `cognix_settings_view` crate** (~64k LOC).
   Lowest-risk large subtree: leaf-ish UI, but inbound deps go beyond
   `lib.rs` registration — `workspace/view.rs` imports
   `settings_view` page/manager types (`SettingsView`,
   `SettingsPaneManager`, `EnvironmentsPage`, …) and
   `server/server_api.rs` calls `settings_view::handle_experiment_change`.
   Est. parallel-compile win: removes ~7% of
   app LOC from the critical crate; enables independent iteration.
   Risk: medium — 48+ refs to `server`/`ai` types would need those
   types exposed via stable interfaces or the crate depending back on
   thin facade crates.

2. **`persistence` + `cloud_object` + `server/graphql` plumbing →
   `cognix_data` crate** (~40k+ LOC). Backend-ish, fewer UI deps.
   Higher coupling to `ai`/`terminal` though — needs interface design.

3. **`terminal/` is NOT a candidate** — 214k LOC with deepest coupling;
   would need the ai/agent interface stabilized first. Defer.

4. **Do NOT split `ai/` or `workspace/`** — they are the coupling hubs;
   extracting them first inverts the dependency graph incorrectly.

## What actually reduces the critical path (cheaper than splits)

- The lib compile is ~55–63 min of *one* rustc process — crate splits
  help parallelism only if the extracted crates are on the critical
  path AND have stable interfaces. Given coupling, expected win from
  (1) alone is modest (~5–10% of lib time) for medium effort/risk.
- Bigger lever remains **dep-graph reduction** (11E: AWS SDK optional,
  tantivy gating, candle feature scoping) — cuts the ~40–60min dep
  stage which is fully parallel and thus directly on the critical path
  when it exceeds lib time on warm caches.
- ~~`generate_settings_schema` extraction~~ — **disproven by
  measurement**: it links in 4m54s because ThinLTO dead-strips the
  unreachable app (see 11D). No action.

## Decision

No crate splits implemented in Phase 11. Rationale: coupling analysis
shows the mass is in cross-cutting UI/agent code; the measured
critical path is (a) dep stage and (b) single-crate lib+bin LTO — both
addressable without restructuring. Revisit `settings_view` extraction
only after `-Ztime-passes` module attribution confirms it dominates.
