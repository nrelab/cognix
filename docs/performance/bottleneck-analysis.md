# Bottleneck Analysis

Evidence sources: `target/perf-results/lto-ab-*.log(.build)`,
`docs/performance/RUST-BUILD-AUDIT.md`, live `ps`/`lsof` observation of
in-flight builds, `cargo tree -d`, manifest/profile inspection.

## B1 — `debug = true` in release profiles (dominant, measured)

`[profile.release]` sets `debug = true` → `debuginfo = 2` for **all ~1,497
dependency crates and the ~900k-LOC app crate**. Consequences:

- LLVM emits full DWARF (locals, types, lexical blocks) for every codegen
  unit of every crate.
- ThinLTO carries that debug info through bitcode into the final link.
- `dsymutil`/link processes a ~370–390 MB debug-laden binary.

Measured A/B on this repo (same features/target/machine):
`debug = true` → 245 min; `debug = 0` → 100 min. **~59% of release build
time is debuginfo overhead.**

## B2 — The `cognix` crate is a single ~900k-LOC compilation unit

`app/src/lib.rs` pulls in ~898k LOC / ~1,947 files behind ~150 enabled
features. Largest modules (`terminal/view.rs` 26.5k lines,
`workspace/view.rs` 23k lines) are intra-crate, so they cannot be parallelized
by Cargo. rustc compiles it as ONE crate: one LLVM module set, one ThinLTO
partition stream. Observed lib rustc times: ~45–63 min (x86_64,
release-lto), ~95 min (aarch64, release-lto-debug_assertions, loaded machine).

The bin target then pays a second app-scale cost: ThinLTO link + codegen of
the final binary (>70 min observed; >2h under cross-compile + system load).

## B3 — Every channel bin pays a full app LTO link (`generate_settings_schema` does not)

Six `[[bin]]` targets share the `cognix` lib. Bundle scripts correctly build
only `--bin <channel>`, and each channel bin reaches effectively the whole app
via `cognix::run()` → one full app-scale LTO link per bin. The earlier audit
estimate of ~30–60 min per extra link (B1b) predates the Phase 11
measurement: `generate_settings_schema` — which force-links the lib for
`inventory` registrations — finished its rustc+link in **4m54s** because
ThinLTO dead-strips the unreachable app subgraph
(`phase-11-benchmark-results.md`). So the schema bin is *not* an app-scale
link; the per-channel bins still are. `cargo build`/`cargo test` without
`--bin` builds all bins — each a full link under release profiles.

## B4 — Feature unification differs between common dev commands and bundle builds

`cargo build --workspace`/`cargo check` (dev profile, default features) vs
`cargo bundle --bin dev --features release_bundle,cocoa_sentry,extern_plist,
gui,nld_improvements,...` (release-lto-debug_assertions, different feature
set) → different unit graphs → deps compile twice across the two workflows.
Unavoidable across profiles, but worth documenting (done in baseline).

## B5 — Duplicate dependency versions

`cargo tree -d`: ~141 duplicated crate names in Cargo.lock
(`darling` ×3, `derive_more` ×2, `clap`/`base64`/`bitflags`/`core-graphics`
×2, `hashbrown`/`itertools`/`toml_edit`/`windows-sys` ×4 per earlier audit).
Each duplicate compiles separately per profile. Real but modest: most dups are
small utility crates; dedup requires `cargo update`/manifest surgery — high
effort, moderate risk, low ROI relative to B1/B2.

## B6 — Heavy always-on dependency trees

- `nld_improvements` → `input_classifier/onnx_candle` → `candle-core`,
  `candle-nn`, `candle-onnx`, `tokenizers` — large ML stack compiled into
  **every** channel bundle (feature added unconditionally in all three
  `script/*/bundle` files). Candle is notoriously slow to compile. Product
  requirement — cannot remove, but it inflates every clean build.
- `arborium` with ~30 language features → ~30 `arborium-*` crates each
  compiling tree-sitter C grammars via `cc` (visible as ~30 `-L .../arborium-*`
  entries in link lines). Parallel, cached after first build.
- `aws-lc-sys` + `ring` (C/asm builds), `tikv-jemalloc-sys`, `libgit2-sys`,
  `libsqlite3-sys`, `zstd/lzma/bzip2-sys` — the slowest dep units; they gate
  the start of the app-crate compile on clean builds.

## B7 — Proc macros and build scripts inherit `debug = true`

Under release profiles, proc-macro crates (serde_derive, cynic-codegen,
strum_macros, bon-macros, ~50+ derive crates) and build scripts compile with
`debuginfo = 2`. Their DWARF is never shipped — pure waste. Fixed via
`[profile.release.build-override]` (see optimization-plan).

## Non-bottlenecks (checked, rejected)

- **`codegen-units`**: default 16 is reasonable on 4 cores; raising it adds
  merge overhead without proportional wall-time gain under ThinLTO.
- **`lto = "fat"`**: strictly worse than thin for build time.
- **`panic = "abort"`**: would change unwinding semantics in a GUI app; rejected.
- **Crate splitting of `cognix`**: real but high-risk (feature unification,
  LTO scope, incremental behavior); deferred pending `-Z timings` attribution.
- **sccache**: cannot cache the final ThinLTO link (dominant cost); CI already
  uses Namespace cache volumes with per-job tags.
- **Linker swap (ld64.lld)**: link time is dominated by input size
  (DWARF + ThinLTO bitcode), not ld64 throughput; revisit only after
  debuginfo reduction if link still dominates.
