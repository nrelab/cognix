# Phase 11D — ThinLTO & Binary-Target Analysis

## Structure

All six bins are thin channel wrappers (~20–270 lines) that set
`ChannelState` and call `cognix::run()`. None contains app logic.
Cargo features are **package-scoped**: every bin of package `cognix`
compiles with the *same* feature set and the *same* dependency graph.
There is no per-bin feature isolation today — `dev`, `stable`,
`preview`, `local`, `oss` differ only in the `channel_config!` JSON
they embed and a handful of `#[cfg(feature)]` channel gates already
unified at the package level.

## Per-target cost model

For each `cargo build --bin <name> --profile release-lto-debug_assertions`:

1. `cognix` **lib** compiles once per profile+feature-set+target —
   shared across all bins (cached rlib, ~1.5 GB).
2. Each **bin** then runs its own rustc session: parse its tiny main,
   monomorphize/collect the *entire* reachable app graph, run ThinLTO
   backend over ~1,500 crates' bitcode, link ~400 MB Mach-O, run
   dsymutil. Observed: `dev` bin rustc ≈ **1h55m (x86_64)** /
   **~3h35m (aarch64 cross)** — this dominates everything else.

So N bins ≈ N × (bin rustc + link + dsymutil). The lib cost is paid once;
the per-bin cost is roughly the *entire* remaining build time.

## Which bins actually get built

| Context | Bins built |
|---|---|
| `./script/bundle` (local universal) | `dev` only, both arches |
| `create_release.yml` CI | one channel bin per arch matrix leg (`--arch`), e.g. `stable` on arm64+x86_64 legs separately, plus a separate `release_macos_universal` job that runs `script/bundle --skip-build` **without** `--arch` and performs the macOS `lipo` merge |
| `generate_settings_schema` | built during bundle for `settings_schema.json` (small bin; measured 4m54s — ThinLTO dead-strips the unreachable app, so not an app-scale link) |
| `preview`/`local`/`oss`/`cognix` bins | on demand / other release channels |

CI already emits `target/cargo-timings/cargo-timing.html`
(`ci.yml` ~line 293) — per-crate timing data exists in CI artifacts.

## Findings

1. **Repeated app-scale ThinLTO is the #2 cost after the lib compile.**
   Each additional bin ≈ +2–3.5h on this machine. Building all 5 channel
   bins locally would be ~10–17h of link time.
2. **Bins cannot share LTO output** — rustc has no mechanism to reuse a
   ThinLTO backend result across crate-type=bin units. A shared
   `cdylib`/`staticlib` boundary would change linkage semantics
   (plugins, panic runtime, dead-code elimination) — high risk, not
   recommended without strong evidence.
3. **`generate_settings_schema` does NOT pay an app-scale link** —
   measured: its rustc+link finished in **4m54s** during the Phase 10
   bundle re-run (log line: `Finished ... in 4m 54s`). Although it lives
   in package `cognix` and force-links the lib via
   `black_box(cognix::settings::RESTORE_SESSION)`, ThinLTO internalizes
   the rest of the app as unreachable → only the settings-registration
   subgraph is optimized. **Correction to earlier hypothesis**: the
   per-bin cost scales with *reachable* code, not package membership.
   The channel bins (`dev`/`stable`/`preview`/`local`/`oss`) all call
   `cognix::run()` → reach effectively the entire app → each pays the
   full ~2h ThinLTO. Schema-gen is a non-issue; no action needed.
4. **Feature unification is all-or-nothing per package.** Channel
   differences are already runtime (`ChannelState`), not compile-time —
   so there is *no* dead code to strip per bin today; each bin genuinely
   needs the whole app. The only lever is *not building bins you don't
   need* (already true: bundle builds one).
5. **ThinLTO vs fat/no-LTO trade-off**: `lto = "thin"` was chosen for
   runtime perf. Dropping LTO for bins would cut link time dramatically
   but changes runtime perf — requires benchmarking; not justified by
   build-time evidence alone (rule: don't weaken runtime opts without
   measurement).
6. **`codegen-units`**: not overridden → default 16. ThinLTO backend
   parallelism scales with CGUs; raising CGUs can reduce per-unit peak
   memory (relevant to the aarch64 SIGKILL, see 11G) at some runtime
   cost. Experimental only.

## Recommendations (ranked in 11H plan)

- R1 (P3, experimental): the only way to cut per-channel-bin link cost
  is reducing *reachable* code — i.e., feature-gate whole subsystems
  (ML/NLD, AWS creds, tantivy) so ThinLTO has less to optimize. Same
  levers as 11E dep analysis; measured benefit would show up in both
  dep stage AND bin ThinLTO stage.
- R2 (P3): per-channel feature slimming does not require a package
  split — each `script/bundle` invocation already passes a different
  `--features` list (e.g. the macOS preview build adds
  `preview_channel,jemalloc_pprof,heap_usage_tracking`, the cli
  artifact adds `standalone` instead of `gui,nld_improvements`), so
  optional deps gated behind those features can be excluded per
  artifact. Caveat: features enabled via `default-features` or
  unconditional deps may still require `Cargo.toml` manifest changes
  before a channel can drop them.
- R3: keep `lto = "thin"`; do not change without runtime benchmarks.
- R4: `generate_settings_schema` — no action (measured cheap).
