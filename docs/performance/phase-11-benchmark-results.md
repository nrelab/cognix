# Phase 11 — Benchmark Results

## What changed in Phase 11

- **No compile-time-affecting changes.** All Phase 11 deliverables are
  analysis + one robustness fix (`script/macos/bundle` stale-dSYM
  cleanup). `Cargo.toml` is unchanged since Phase 10.
- Therefore build-time metrics are identical to the Phase 10 baseline;
  this doc records the *new attribution data* instead of A/B deltas.

## New measured data (this phase)

### `cognix` lib compiler profile (instrumented, `-Ztime-passes`)

rustc total = 5173s (86min, ~50% instrumentation overhead vs ~55min
production). Attribution:

| Stage | Time | Share |
|---|---:|---:|
| LLVM_passes | 3479s | ~67% |
| codegen_to_LLVM_IR | 941s | ~18% |
| generate_crate_metadata | 458s | ~9% |
| type_check_crate | 279s | ~5% |
| MIR_borrow_checking | 222s | ~4% |
| mono collector graph walk | 215s | ~4% |
| macro expansion | 202s | ~4% |
| everything else (resolve/lints/link/misc) | <100s | <2% |

→ **LLVM optimization is ~2/3 of app-crate compile**; frontend
(typecheck/borrowck/expand/mono-collect) ≈ 30%.

### Per-stage wall times (Phase 10 bundle, unchanged)

| Metric | x86_64 | aarch64 |
|---|---|---|
| deps | ~40–60min | ~55min |
| cognix lib | ~55min | ~53min |
| dev bin (ThinLTO) | ~1h55m | ~3h35m |
| link+dsymutil | ~11min | ~15min |
| **leg total** | **~3h08m** | **~4h50m** (incl. OOM retry) |

### Incremental / warm

- Warm `./script/bundle` no-op: **1m12s** (x86_64 leg).
- `generate_settings_schema` bin: **4m54s** (ThinLTO dead-strips
  unreachable app — measured, corrects earlier hypothesis).

### Artifacts (unchanged from Phase 10)

- fat `dev` ~790MB; `dev.dSYM` 1.5GB; `CognixDev.dmg` 307MB;
  per-arch UUIDs match.

## Regression validation

- `bash -n script/macos/bundle` — syntax OK.
- Universal bundle built successfully WITH the script fix (Phase 10
  rerun): x86_64+arm64 lipo, dSYM lipo, DMG — all verified.
- No Rust source changed → `cargo fmt/check/test/clippy` unaffected
  (last full validation was Phase 10's `cargo check -p cognixui` +
  profile metadata parse; no new code to lint).
- Application behavior: unchanged (docs + shell-script-only diff).

## Before/after summary

| Metric | Before Phase 10 | After Phase 10+11 | Δ |
|---|---|---|---|
| dSYM size (per-arch) | ~2.0GB | 857MB (x86_64) | −57% |
| libcognix rlib | 2.15GB | 1.47GB | −32% |
| dep-stage debuginfo | full DWARF | line-tables | (part of above) |
| Universal bundle | failed at dSYM lipo | **succeeds end-to-end** | fixed |
| aarch64 dev bin | SIGKILL once, retry OK | same (environmental) | documented |

## Honest gaps

- No new A/B benchmark was run for Phase 11 because no perf-affecting
  change was implemented — running multi-hour builds to measure
  unchanged code would be waste.
- The highest-value *next* measurements (dep `debug=0` override,
  `codegen-units` sweep, AWS/tantivy/candle feature gating) each need
  dedicated ~1–4h build cycles — specified in phase-11-optimization-plan.md.
