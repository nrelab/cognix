# Phase 12 — Controlled Build Optimization Experiments

Branch: `perf/phase-12-llvm-optimization` (created from `main` @ b0ad440,
Phase 10/11 work committed as 6add1aa, 75a3014, d25a833).

## Baseline (unchanged reference point)

Profile: `release-lto-debug_assertions` (`debug = "line-tables-only"`,
inherits `release-lto`, `debug-assertions = true`, `lto = "thin"`-family
settings — see root `Cargo.toml`).

Command equivalent to `./script/bundle` dev-channel x86_64 leg:

```bash
cd app
COGNIX_CHANNEL_CONFIG_DIR=../../channel-configs \
FRAMEWORK_OVERRIDE=dev HANDLE_MARKDOWN=1 \
cargo build --profile release-lto-debug_assertions \
  --bin dev --target x86_64-apple-darwin \
  --features "release_bundle,cocoa_sentry,extern_plist,agent_mode_debug,jemalloc_pprof,heap_usage_tracking,gui,nld_improvements"
```

(`script/macos/bundle` uses `cargo bundle` for the primary arch and
`cargo build` for the additional arch; rustc workload is identical.)

### Baseline measurements (Phase 10/11, same machine/features/target)

| Stage | Time |
|---|---:|
| deps (warm from prior) | ~40–60 min cold |
| `cognix` lib rustc | ~53–55 min |
| `dev` bin rustc (ThinLTO) | ~1h55m–2h |
| link + dsymutil | ~11 min |
| x86_64 leg total | ~3h08m |

`cognix` lib `-Ztime-passes` (instrumented, rustc total 5173s):
LLVM_passes 3479s (67%), codegen_to_LLVM_IR 941s, metadata 458s,
type_check 279s, borrowck 222s, mono-collect 215s, expand 202s.

## Experiment rules (per reviewer)

1. Unchanged baseline; one primary variable per experiment.
2. Identical target/features/toolchain.
3. Median of ≥3 where practical (builds are hours — ≥2 for expensive
   ones, documented as such).
4. Record: wall time per stage, peak RSS, binary size, dSYM size,
   runtime benchmark where codegen changes.
5. Explicit keep/reject decision per experiment.

## Experiment queue

| ID | Variable | Scope | Expected signal | Status |
|----|----------|-------|-----------------|--------|
| E1 | `-Ztime-passes -Ztime-llvm-passes -Zllvm-time-trace` on `dev` bin | lib rebuild (plain, ~75min) + instrumented bin | Which LLVM passes dominate ThinLTO backend | **done — killed at 4h03m during trace serialization** (see E1 results below) |
| E5 | Feature isolation analysis | analysis only | Dep-graph size per channel | **done** → `phase-12-feature-analysis.md`: no free wins; candle→ort/fasttext is the only real candidate (product-gated) |
| E2 | `opt-level` reduction for `cognix` package only (`[profile.*.package.cognix]`) | lib+bin (~3h) | Does per-package O2 cut lib LLVM time w/o runtime loss | queued (depends on E1) |
| E3 | dep debuginfo override `[profile.*.package."*"] debug=0` | deps+lib+bin (~3h) | Dep-stage time + rlib size delta | queued |
| E4 | `codegen-units=256` on `dev` **bin** via `cargo rustc -- -C codegen-units=256` (bin-only rebuild ~2h) | bin | ThinLTO partition granularity → wall-time/parallelism | **done — see E4 results** |

## Supplementary measurements (no build required)

- `nm` on `dev` bin (x86_64, Phase-10 artifact): **249,443 text
  symbols** — the mono-item scale LLVM optimized. Crate-name hits in
  mangled symbols: `cognix` ~21k, cognixui_core ~1.2k, cognix_cli ~1k,
  cognix_editor ~0.8k (rest spread across ~140 dep crates).
- Dep rlib sizes (x86_64 rltoda, incl. line-tables debuginfo):
  tantivy 106MB, candle_core 102MB, tokenizers 45MB, aws_config 35MB,
  aws_sdk_sts 29MB, aws_lc_sys 15MB, prost_reflect 19MB;
  `deps/` total 9.9GB.
- `cargo llvm-lines`/`cargo bloat` unavailable (not installed);
  cargo-bloat 0.12.1 installed but **not run** — it triggers a cargo
  build that would queue behind E1's target-dir lock and then rebuild
  the bin (~2h wasted). Revisit after E1 if per-function size data is
  still needed.

## Concrete experiment configurations

**E1 (running)** — instrumented `dev` bin, x86_64 only:

```bash
cd app && RUSTC_BOOTSTRAP=1 \
  COGNIX_CHANNEL_CONFIG_DIR=../../channel-configs \
  FRAMEWORK_OVERRIDE=dev HANDLE_MARKDOWN=1 \
  cargo rustc --profile release-lto-debug_assertions \
  --bin dev --target x86_64-apple-darwin \
  --features "release_bundle,cocoa_sentry,extern_plist,agent_mode_debug,jemalloc_pprof,heap_usage_tracking,gui,nld_improvements" \
  -- -Ztime-passes -Ztime-llvm-passes -Zllvm-time-trace
```

Log: `/tmp/dev-bin-time-passes.log`. Note: `cargo rustc` rebuilds the
`cognix` lib *without* the extra flags first (fingerprint mismatch vs
the earlier `cargo rustc --lib` run), then compiles `dev` with them.

**E2 (queued)** — per-package opt-level for app crate only:

```toml
[profile.release-lto-debug_assertions.package.cognix]
opt-level = 2
```

Deps stay O3; tests whether ThinLTO backend re-optimizes imported
bitcode (if bin time unchanged → possible free lib-compile win) or
whether runtime regresses (needs benchmark before keep).

**E3 (queued)** — strip dep debuginfo entirely:

```toml
[profile.release-lto-debug_assertions.package."*"]
debug = 0
```

Wildcard `"*"` matches non-workspace deps only; workspace crates keep
line-tables-only. Measures dep-stage time + rlib/dSYM size delta.
Sentry impact: dep frames lose file:line (function names remain).

**E4 (queued)** — CGU sensitivity, lib only:

```bash
for cgu in 8 32 256; do
  cargo rustc --lib --profile release-lto-debug_assertions \
    --target x86_64-apple-darwin --features "<same>" \
    -- -C codegen-units="$cgu"
done
```

Each ~55min; compare `LLVM_passes` query time vs baseline 3479s
(instrumented) / ~2350s est. production.

## E1 results (instrumented `dev` bin, x86_64)

**Run**: cargo PID 32896; lib rustc PID 33697 (plain rebuild, ~75min);
bin rustc PID 36797 started 17:37, cmdline saved to
`/tmp/dev-bin-rustc-cmdline.txt` (confirmed `-Ztime-passes
-Ztime-llvm-passes -Zllvm-time-trace`, `opt-level=3`, `lto=thin`,
no explicit `codegen-units` → rustc default 16).

**Outcome**: rustc killed at 4h03m elapsed during
`TimeTraceProfiler::write` — serializing a **1.5 GB**
`dev.llvm_timings.json` (Chrome-trace format, `traceEvents` array).
Process peak physical footprint **51.9 GB** on a 24 GB host →
jetsam/OOM kill; no `total` query line, no linked binary produced.
All ~3,260 ThinLTO `.o` files had already been emitted (18:49–21:34);
only trace serialization + final link were lost.

**Captured data**:

1. `-Ztime-passes` table for the `dev` bin crate (log:
   `/tmp/dev-bin-time-passes.log`): the bin's own frontend is trivial
   (type_check 0.59s, mono walk 7.5s) — it is a ~20-line wrapper.
   **`LLVM_thinlto` = 14,142.891s** — the query contains essentially
   the entire bin compile cost. (Units are thread-time summed across
   the ThinLTO worker pool; consistent with ~2h wall at baseline.)

2. `dev.llvm_timings.json` (1.5 GB, truncated ~22% coverage):
   **5,885,426 pass events, 3,106 thread-seconds** parsed
   (`/tmp/llvm-pass-totals-full.txt`). Dominant theme —
   **inlining + devirtualization (CGSCC pipeline)**:

   | Pass (scope) | Total | Invocations |
   |---|---:|---:|
   | DevirtSCCRepeatedPass | 346.9s | 20,588 |
   | CGSCC PassManager | 346.0s | 20,612 |
   | Function PassManager | 345.1s | 139,964 |
   | CGSCCToFunctionPassAdaptor | 274.6s | 41,224 |
   | OptModule | 259.7s | 1 |
   | OptFunction | 251.1s | 18,057 |
   | ModuleInlinerWrapperPass | 228.3s | 3 |
   | ModuleToPostOrderCGSCCPassAdaptor | 226.6s | 3 |
   | InstCombinePass | 76.0s | 139,507 |
   | InlinerPass | 46.2s | 20,633 |
   | GVNPass | 17.3s | 20,633 |
   | EarlyCSEPass | 15.8s | 21,090 |
   | JumpThreadingPass | 12.6s | 41,266 |

   **Caveat**: the trace was truncated (~22% event coverage) and the
   top entries are *nested* pass-manager scopes whose times overlap —
   they are **not additive** execution time. Leaf passes (InstCombine,
   InlinerPass, GVN, …) are the meaningful units; the ranking
   (inlining/devirt machinery dominates) is robust, absolute totals
   are partial.

**Conclusions**:

- The `dev` bin compile ≈ **100% ThinLTO backend**; frontend cost is
  noise. The ~2h bin step is LLVM -O3 whole-program optimization.
- Dominant passes = **inlining + devirtualization + instcombine** —
  the -O3 whole-program pipeline. This initially made opt-level look
  like the highest-leverage experiment; **E1b then deprioritized O2**
  (slower on the schema bin, though that does not prove O2
  universally ineffective at dev-bin scale).
- `-Zllvm-time-trace`/`-Ztime-llvm-passes` at this scale is
  **counterproductive**: +2h wall, +27GB peak footprint, 1.5GB output.
  Do not use on the full bin again; `-Ztime-passes` alone is cheap
  enough (lib run: +~30%).
- Only ~22% of ThinLTO events captured → for full pass coverage a
  rerun would need `-Ztime-passes` only (no llvm trace), ~2.5h.

## E1b — cheap opt-level probe (`generate_settings_schema` bin)

`generate_settings_schema` is the smallest LTO bin (~7MB output,
ThinLTO dead-strips nearly everything). Used as a fast A/B for
`-C opt-level` propagation into the ThinLTO backend:

| Build | Wall time |
|---|---:|
| O2 (`-C opt-level=2` appended) | 10m47s |
| O3 control (no extra flags) | **9m06s** |

**Result: O2 was ~17% SLOWER** on the schema bin (single sample each;
possibly noise, but no support for the hypothesis). Interpretation:
for a bin that imports almost nothing, ThinLTO time is dominated by
fixed overhead (index/module loading), not opt passes — opt-level is
not the lever *at small scale*. Whether it helps at `dev`-bin scale
(where ~250k symbols are optimized) remains unproven and would cost
~2h per sample.

**New hypothesis (weakened)**: the instrumented bin showed only
~1–2.2 cores average CPU — but that sample was contaminated by
`-Zllvm-time-trace` overhead (trace-vector contention), so baseline
parallelism is unknown. rustc's ThinLTO partition count plausibly
derives from `-C codegen-units` (default 16 → ~16 partitions seen as
`lto cgu.N` threads). More partitions → finer work units → better
core utilization *if* imbalance exists. Testing directly:

## E4 results — `codegen-units=256`

Two distinct measurements, do not conflate:

- **E4a (bin-only)**: `cargo rustc --bin dev -- -C codegen-units=256`
  — flag applied only to the `dev` bin rustc; lib/deps unchanged.
- **E4b (package-level)**: `[profile.release-lto-debug_assertions
  .package.cognix] codegen-units = 256` — applies to the `cognix`
  lib *and* all its bins; this is the promotable form.

**E4a command**: `cargo rustc --profile release-lto-debug_assertions
--bin dev --target x86_64-apple-darwin --features "<dev app features>"
-- -C codegen-units=256`. Log: `/tmp/dev-bin-cgu256.log`.

| Metric | Baseline (Phase 10/11) | CGU=256 | Δ |
|---|---:|---:|---:|
| `dev` bin rustc+link wall | ~1h55m–2h05m | **84m23s** (`time`: real 84m22.7s, user 112m26s, sys 12m21s) | **~−33% (~−42min)** |
| Binary size | 413,153,032 B | 412,638,672 B | −0.1% |
| dSYM size | ~857MB | 857MB | ~0% |

Single sample each, different days/machine states — this is a
**promising experimental result, not a controlled 33% guarantee**.
A same-session O3 control rerun (~2h) or the bundle A/B will firm it up.

**Mechanism**: `-C codegen-units` on the LTO bin controls ThinLTO
partition count → 256 finer partitions vs 16 → better load balance
across the 4-core host (observed sustained ~200-250% CPU bursts vs
serial stragglers). CPU profile still bursty/imbalanced — 256 may not
be optimal; 64/128 could be tested later.

**Correctness**: binary produced, dSYM regenerated (857MB), UUID
pairing intact by construction. Bare binary can't self-launch (needs
bundled Frameworks — expected). Codegen pipeline unchanged (-O3,
thin LTO) → runtime expected identical; formal runtime benchmark
still pending before promotion.

**Adoption problem**: Cargo has no per-bin-target profile override.
`[profile.release-lto-debug_assertions.package.cognix]
codegen-units = 256` (validated: `cargo metadata` accepts the key)
applies to lib AND all bins.

## E4b results — `cognix` lib @ codegen-units=256

**Command**: `cargo rustc --lib` with the package override active
(uncommitted Cargo.toml change). Log: `/tmp/lib-cgu256.log`.

| Metric | Baseline | CGU=256 | Δ |
|---|---:|---:|---:|
| lib rustc wall | ~74min (E1 same-day rebuild, CGU=16) / ~55min (Phase-10 leg) | **46m25s** (real 47m47s) | **−16% to −37%** |
| Peak RSS | ~7.7GB (instrumented baseline) | ~7.6GB | ~0% |
| libcognix.rlib | 1.47GB | 1.56GB | +6% (more CGU objects) |

**Verdict: retain as a dogfood-only candidate; release approval is pending.**
codegen-units=256 accelerates *both* app-crate stages on this
4-core host: lib −16–37%, dev bin −33%. Estimated x86_64 leg:
~190min vs ~230min baseline (~18%). Mechanism is identical for all
six channel bins (same ThinLTO scale) — expected to generalize, but
each bin should be spot-checked in a real `./script/bundle` run.

**Phase 12 end-to-end update (2026-12-11):** the pinned-toolchain universal
`./script/bundle` run completed. The aarch64 `cargo build` finished in
116m28s; its `dev` binary is 425,893,056 B and its rustc invocation used
`codegen-units=256`. The universal executable and dSYM contain matching
x86_64 and arm64 UUIDs; the DMG checksum verifies. The app launched and
remained running after startup. A repeated `--skip-build --selfsign` run
completed after making rpath insertion idempotent; local ad-hoc signing
verified successfully and a regenerated DMG checksum is valid. Distribution
credentials were unavailable, so this is not a release signature. See
`benchmark-results.md`; the aggregate ARM duration is not a controlled
baseline comparison because cache state and per-stage timings differ.

**Remaining checks before considering the candidate fully validated**:
1. The existing debug integration runner passed terminal scrolling and
   opening command search on a real display. The history-fixture search test
   failed because its SQLite fixture lacks a migrated column; the assistant
   panel test failed its selected-context assertion. Neither is a release
   profile check, and no live model request was sent. See `benchmark-results.md`.
2. The optimized-profile integration runner compiled (Cargo reported
   101m34s), but `test_ctrl_r_multi_cursor` could not start because the macOS
   integration delegate received nil from `NSPasteboard::generalPasteboard`
   in both non-PTY and PTY sessions. The terminal-scroll smoke failed at the
   same setup point, so the blocker is general to this runner environment.
   Retry on a desktop session with the pasteboard available. This did not
   verify optimized interactive behavior.
3. Run the signed distribution packaging path when signing credentials are
   available. Agent behavior in the optimized release app still needs
   verification.
4. Optionally sweep CGU=64/128 later. It is not required to validate the
   measured 256 candidate, but could show whether a lower setting balances
   wall time and artifact size better.

## Decision criteria (per engineering review)

- **E1**: identify expensive LLVM/ThinLTO stages; establish the
  hypothesis for the *next* experiment. Output is labeled
  **library baseline** (Phase-11 `-Ztime-passes`: LLVM_passes 3479s,
  lib-only, no new instrumented lib run in E1) vs **instrumented
  binary/ThinLTO trace** (this run). If `-Ztime-llvm-passes` emits no
  pass-level lines again, that is a tooling gap — use the
  `-Zllvm-time-trace` JSON events + `-Ztime-passes` aggregates, not
  "LLVM passes are insignificant".
- **E2 — O2**: trade-off experiment, not assumed free win. Keep only
  if *total* build improves AND runtime acceptable. Must independently
  record: lib rustc time, bin/ThinLTO time, total wall time, binary +
  dSYM sizes, launch/terminal/agent/search behavior. Verify via
  `cargo -vv`/rustc cmdline that `opt-level=2` hits `cognix` only.
- **E3 — dep debug=0**: debugging-quality trade-off. Keep only after:
  line-tables baseline artifact preserved for comparison; dep rlib +
  dSYM + build-time deltas measured; app-owned frames still resolve
  file:line; a real dep-originated crash symbolicates through staging
  Sentry; explicit approval for reduced dep-frame detail. Never
  promote to stable on size/build-time alone.
- **E4 — CGU sweep**: screening test on the lib only; a candidate must
  then survive a *complete* `dev` bin build (lib CGU layout changes
  downstream ThinLTO workload). Record the effective
  `codegen-units=` value from the rustc cmdline, not just the cargo
  flag.
- **E5 — backend alternatives** (candle→ort/fasttext): separate
  product/runtime evaluation; not a compile-only optimization.
- **Ordering rule**: no more permanent Cargo profile changes during
  E1; choose E2–E4 from E1's measured bottleneck, not from queue order.

## Runtime benchmark plan (for any kept codegen change)

App-launch smoke + representative workload timing is manual today.
Minimum bar before keeping an opt-level/CGU change: launch dev bundle,
exercise terminal scroll + agent response + search, compare against
baseline binary subjective/`sample` timings. Document honestly — no
automated runtime suite exists for this.

## Notes

- `cargo rustc -- <flags>` applies extra flags ONLY to the final crate —
  deps/lib fingerprints unchanged → cheap single-target experiments.
- Profile/package changes invalidate fingerprints → full rebuilds;
  batch decisions before committing machine-hours.
- `-Z` flags require `RUSTC_BOOTSTRAP=1` on pinned stable 1.100.1;
  instrumentation does not change codegen semantics.
