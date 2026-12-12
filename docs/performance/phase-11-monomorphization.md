# Phase 11C — Monomorphization & Code-Volume Analysis

## Volume vs generics

Static scan of the largest app files (generic-signature heuristic:
`impl<`, `fn x<`, `struct/enum X<`):

| File | LOC | generic sigs | derive-heavy lines |
|---|---|---|---|
| `terminal/view.rs` | 26,537 | 23 | 39 |
| `workspace/view.rs` | 23,006 | 6 | 13 |
| `terminal/input.rs` | 14,421 | 5 | 22 |
| `editor/view/mod.rs` | 8,761 | 24 | 20 |
| `settings_view/features_page.rs` | 7,261 | 4 | 54 |

Generic *signatures* are sparse. The compile cost is dominated by raw
volume: ~898k LOC → tens of thousands of MIR bodies → mono items from
async state machines, closures, trait objects, and derive-generated
impls (serde, schemars, clap, cynic, inventory). `features_page.rs`'s
54 derive-heavy lines reflect the settings-widget macro pattern — each
widget generates schema+serde+render impls.

## Structural monomorphization multipliers

1. **`inventory::submit!` + `cognix::run()` reachability** — the whole
   app is reachable from each channel bin (proven: schema-gen links in
   5 min because it reaches almost nothing; `dev` pays ~2h because it
   reaches everything). ThinLTO must optimize ~all mono items.
2. **Async everywhere** — tokio/agent/terminal futures produce large
   state machines; each `async fn` is a unique type → unique mono item.
3. **UI component generics** — `cognixui` view/render traits are
   generic over context/widget types; 26k-line view files contain
   hundreds of widget impls.
4. **GraphQL (cynic)** — `cognix_graphql` rlib is 87–128 MB; cynic
   generates per-query types + fragments → heavy mono items in the
   128 MB rlib alone.
5. **Serde/schemars on settings** — hundreds of `Setting` types each
   derive Serialize/Deserialize/JsonSchema → triple impl per type.

## Tooling status

- `cargo llvm-lines` / `cargo-bloat`: **not installed**; installing +
  running requires another full instrumented build (~1h+). Deferred —
  `-Ztime-passes` (running) gives pass-level attribution which is the
  higher-value signal for *where* time goes (frontend vs LLVM vs
  ThinLTO backend).
- `-Zprint-mono-items=count` could quantify mono items per crate —
  noted as follow-up.

## Interim conclusions (to be confirmed by time-passes)

- Expect LLVM optimization + ThinLTO backend to dominate the lib+bin
  time (consistent with prior audit: ~63 min lib, >70 min bin).
- Frontend (parse/expand/typecheck/borrowck) on 898k LOC is likely
  10–25 min of the ~55 min lib compile.
- Reducing mono items meaningfully requires either (a) fewer reachable
  features per channel (product decision) or (b) crate splits so
  unchanged crates skip re-codegen on incremental builds — the
  incremental-build argument for extraction is stronger than the
  clean-build argument.
