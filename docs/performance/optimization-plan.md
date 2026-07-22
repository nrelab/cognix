# Performance Optimization Implementation Plan

Updated: 2026-12-11. This is the execution plan for Rust build and packaging
performance work. It consolidates the findings in `RUST-BUILD-AUDIT.md`,
`RUST-BUILD-BENCHMARKS.md`, `rust-build-baseline.md`,
`bottleneck-analysis.md`, and Phase 11/12 analyses. Historical reports retain
their original measurements and caveats.

## Goal and decision rules

Reduce end-to-end bundle time while preserving shipped behavior, crash
diagnostics, and reproducible builds. Use the pinned Rust toolchain and the
same target, feature set, channel config, and packaging path for comparisons.
Treat one-off results as screening evidence; promote changes only after the
acceptance gates below. Do not start expensive experiments until the current
candidate's end-to-end result is recorded.

The current measured critical path is the app crate compile plus each
channel binary's ThinLTO backend. The settings-schema dependency rebuild has
already been fixed. The app feature analysis found no free app-channel
dependency removals: AWS credentials, Tantivy search, and the candle NLD
backend support shipped features.

## Implementation sequence

### 0. Close the CGU=256 dogfood-profile candidate (validation in progress)

**Change under evaluation:**
`[profile.release-lto-debug_assertions.package.cognix] codegen-units = 256`
in the root `Cargo.toml`. It affects the app library and its binaries only;
stable `release-lto` remains unchanged.

**Evidence:** Phase 12 E4a measured the dev-bin stage at 84m23s versus a
~1h55m–2h05m reference (single samples, about 33% faster). E4b measured the
app library at 46m25s versus ~55–74m (about 16–37% faster), with ~6% larger
rlib and similar peak RSS. A bundle run confirmed the x86_64 rustc invocation
used CGU=256. Results are promising, not a controlled guarantee. See
`phase-12-experiments.md` and `benchmark-results.md`.

**Acceptance:** successful universal package, matching per-arch dSYM UUIDs,
valid local or distribution codesign, successful app launch and smoke
scenarios, and no material runtime regression. The local ad-hoc signature
verifies, but distribution signing and full optimized-app behavior checks
remain open. Do not promote the setting to stable until those gates and a
separate stable-channel A/B pass. Report actual timings; do not present the
single-sample 33% as guaranteed.

**Execution update (2026-12-11):** the universal package has been produced.
The ARM `dev` Cargo build finished in 116m28s, and the final fat app binary
and universal dSYM contain matching UUIDs for x86_64 and arm64. The DMG
checksum verifies, and the app launched and remained running after startup.
The initial bundle had no distribution signing credentials. A repeat-package
run now succeeds with the rpath guard in `script/macos/bundle`; self-sign mode
produced an ad-hoc runtime signature and `codesign --verify --deep --strict`
passes. This is a local signature without a Team ID, not distribution
signing. The existing integration runner passed terminal scrolling and
opening command search. Its history-fixture test failed on a SQLite migration,
and the assistant-panel assertion failed before any model request. These
checks used the debug integration runner, not the optimized release binary.
No live agent request was sent. See `benchmark-results.md` for results and
measurement caveats. A test-enabled integration runner was later built under
the optimized profile (Cargo reported 101m34s), but its command-search smoke
failed during macOS window setup because the general pasteboard was nil,
including when run with a PTY. The optimized interactive behavior remains
unverified. A direct build retry waited on the target lock and was stopped;
the original bundle run completed packaging.

### 1. Improve CI/dev feedback from the known critical path

After step 0, capture comparable clean and warm package timings on the pinned
toolchain for the dev and stable channels. Keep the exact command, feature
closure, target(s), host, and cache state with the result. Use this as the
reference for future changes. `RUST-BUILD-BENCHMARKS.md` documents prior
measurements, many of which used a shadowing Homebrew Rust 1.93.1 and must not
be mixed with pinned-toolchain measurements.

**Acceptance:** reproducible per-stage timing and toolchain identity for the
same packaging path; no change to application code.

### 2. Keep release debuginfo decisions channel-specific

The dev profile already uses `debug = "line-tables-only"`; build scripts and
proc macros inherit a line-tables-only build override. The measured full-DWARF
versus no-debuginfo A/B showed a large build-time difference, but stable
release debuginfo supports crash diagnosis. Do not change `release-lto` until
Sentry symbolication has been exercised with a candidate stable artifact.

**Next experiment:** if stable build duration remains a priority, build a
stable candidate with line-tables-only in an isolated target directory, upload
symbols to staging, and verify app-originated and dependency-originated crash
frames before considering promotion. Record build time, binary/dSYM size, and
symbolication results.

**Acceptance:** stable-channel owner approves the diagnostic trade-off and
staging Sentry resolves required file/line information. No promotion on size
or compile time alone.

### 3. Screen dependency debuginfo reduction (optional, diagnostic trade-off)

Phase 12 E3 has not been run. A package override setting dependency debug
info to zero may reduce dependency build time and artifact size, while losing
file/line data for dependency frames. Run only after the baseline in step 1;
keep workspace crates' line tables. Test a real dependency-originated crash
through staging Sentry.

**Acceptance:** measured total build improvement, preserved app-owned frame
locations, understood dependency-frame degradation, and explicit diagnostic
owner approval. Otherwise reject and retain current settings.

### 4. Consider backend changes only with product/runtime ownership

The candle/tokenizers path is enabled for GUI app bundles and supports NLD.
`onnx_ort` and fastText are implemented alternatives, but change runtime
behavior. Do not change channel features as a build-only optimization. If the
product team wants to evaluate a backend, first measure per-backend build
cost, then compare model accuracy, latency, packaging, and runtime behavior.

Tantivy and the AWS SDK likewise support features used by app channels;
feature-gating them out has no current app-channel justification. Revisit
only if product scope changes (for example, a CLI artifact that does not need
palette search).

### 5. Defer structural and low-confidence work

- App crate decomposition: gather fresh module-level attribution first; a
  crate split changes feature unification, LTO scope, and incremental builds.
- Dependency version deduplication: use `cargo tree -d` to identify specific
  compatible upgrade paths; do not hand-edit `Cargo.lock` and do not expect
  this to beat app-crate/LTO work in impact.
- Linker experiments: revisit only if measured link time remains dominant
  after debuginfo and CGU work. Any linker change must pass the complete
  signing, dSYM, and universal packaging path.
- sccache: low expected return while the dominant app ThinLTO work is not
  cacheable; CI already has per-job build cache volumes.
- Do not repeat full-app `-Zllvm-time-trace` or `-Ztime-llvm-passes` on this
  24 GB host. Phase 12 measured a 51.9 GB peak footprint and OOM termination.

## Validation and reporting

For profile or packaging changes, run the packaging command that represents
the affected channel and architecture. Do not run workspace-wide test or lint
suites solely for profile-only changes; for source or feature changes, use
the repository's applicable checks. Keep build measurements separate from
runtime smoke results.

For each accepted or rejected candidate, record:

- commit/revision, toolchain, host, target, channel, profile, exact features;
- clean/warm cache state and command;
- dependency, app library, binary/link, packaging, and total wall time;
- peak memory when available, binary and dSYM sizes;
- packaging, symbolication, and runtime validation outcomes;
- sample count and known confounders.

## Current status

| Work item | Status |
|---|---|
| Reuse bundle dependency graph for settings schema | Implemented and verified; see `RUST-BUILD-BENCHMARKS.md` |
| Dev profile line-tables-only and host build override | Implemented; stable profile retains full debuginfo |
| CGU=256 dogfood profile | Universal build, dSYM UUIDs, local ad-hoc signature, DMG checksum, and app startup pass. Debug-runner terminal scroll and command search pass; the optimized test runner builds but its UI smoke is blocked by nil NSPasteboard during window setup. Distribution signing and full candidate-app behavior checks remain pending |
| Pinned dev/stable clean and warm package baseline | Partial: Phase 12 ARM watcher suggests ~23 min for the app crate and ~60 min for the dev binary/link; clean and stable-channel comparisons remain unmeasured |
| Stable line-tables-only | Deferred pending Sentry symbolication validation |
| Dependency debuginfo zeroing | Optional experiment, not started |
| ML backend swap or channel feature removal | Product/runtime decision; no change authorized by current evidence |
| Crate split, dependency dedup, linker, sccache | Deferred as described above |
