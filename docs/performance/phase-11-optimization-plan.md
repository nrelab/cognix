# Phase 11 — Optimization Plan (ranked)

Ranking: measured impact × confidence ÷ (effort × risk). Evidence refs:
phase-11-baseline / compiler-profile / lto-analysis / dependency-analysis
/ memory-analysis.

## Already implemented (Phase 10 + this phase)

| Change | Evidence |
|---|---|
| `debug = "line-tables-only"` on `release-lto-debug_assertions` | dSYM −57%, rlib −32%, ~59% debuginfo share of build (A/B) |
| `[profile.release.build-override] debug = "line-tables-only"` | host-only artifacts never ship |
| `rm -rf "$OUT_DIR/$COGNIX_BIN.dSYM"` in `script/macos/bundle` | fixed universal-bundle lipo failure (stale dir) |

## P0 — implemented / verified safe

None remaining that are both safe AND measurable this session — see
"Deferred" below.

## P1 — compiler-workload improvements (need product decision or A/B)

| # | Change | Expected impact | Risk | Status |
|---|---|---|---|---|
| P1-1 | `[profile.release-lto-debug_assertions.package."*"] debug = 0` — zero DWARF for non-workspace deps; app+workspace crates keep line tables | dep-stage debuginfo share (~15–25% of dep time est.) + smaller dSYM; dep frames lose file:line in traces | Med — degrades dep-frame symbolication; needs team sign-off + A/B (~1h dep rebuild to measure) | **Recommended experiment** |
| P1-2 | Optional-gate AWS SDK deps (`aws-config`, `aws-sdk-sts`, `aws-credential-types`, `aws-types`) behind a feature; sole consumer `app/src/ai/aws_credentials.rs` | removes ~20+ aws crates from dep graph for channels that don't need BYO-LLM creds | Low-Med — mechanical; only pays off if a shipped channel drops the feature | Needs product decision on which channels need it |
| P1-3 | `dep:tantivy` gating (`search/searcher.rs` is sole consumer area) | ~100MB rlib + transitive regex/stacker/etc. out of dep graph when off | Med — searcher.rs cfg work; `use_tantivy_search` is currently only a runtime flag | Needs design: is tantivy search always-on? |
| P1-4 | Re-evaluate always-on `nld_improvements`→`onnx_candle` (candle-core/nn/onnx + tokenizers ~200MB+ rlibs) per channel; alternatives `onnx_ort`/`fasttext` exist | large dep-stage + ThinLTO-reachable-code reduction for channels not needing ONNX NLD | Med — product/ML decision | Needs product decision |

## P2 — binary/LTO improvements

| # | Change | Expected impact | Risk | Status |
|---|---|---|---|---|
| P2-1 | `codegen-units` experiment on `release-lto-debug_assertions` (e.g. 64–256) | possibly faster ThinLTO backend + lower peak mem; runtime cost small for dogfood | Med — needs full ~4h A/B; invalidates all fingerprints | Experimental, deferred |
| P2-2 | Cap LLVM backend threads (`-C llvm-args=-threads=N`) for memory-constrained hosts | lower rustc peak RSS during ThinLTO | Low-Med — longer wall time; only if SIGKILL recurs | Documented trigger in memory-analysis |
| P2-3| Per-channel bin slimming | impossible — features are package-scoped; all bins reach whole app | — | Rejected without package split |

## P3 — architectural (proposal only, phase-11-architecture.md)

- `settings_view` (~64k LOC) extraction — lowest-coupling large subtree;
  modest clean-build win, better incremental win. Needs interface work.
- `persistence`/`cloud_object`/`server` plumbing → data crate — later.
- Do NOT split `terminal`/`ai`/`workspace` — coupling hubs.
- Compiler profile shows LLVM_passes ≈ 67% of lib time → splits mainly
  help *incremental* rebuilds (skip unchanged crates' LLVM entirely),
  which is the strongest argument for eventual extraction.

## Explicitly rejected

- `lto = "fat"`→`"thin"` already thin; `lto = false`/`opt-level` cuts —
  runtime perf regression, unjustified by build evidence alone.
- `generate_settings_schema` extraction — measured 4m54s link; ThinLTO
  dead-strips unreachable app. No action.
- Dep version dedup (65 dup names) — dominated by app-crate cost;
  revisit post-decomposition.
- `cargo llvm-lines`/`cargo-bloat` full runs — deferred; time-passes
  gave the needed stage attribution.

## Measurement commands (reproduce)

```bash
# instrumented lib profile (needs RUSTC_BOOTSTRAP on stable)
# (subshell so the later ./script/bundle still runs from the repo root;
#  channel-configs is the ../channel-configs sibling of the repo)
(cd app && RUSTC_BOOTSTRAP=1 COGNIX_CHANNEL_CONFIG_DIR=../../channel-configs \
  cargo rustc --lib --profile release-lto-debug_assertions \
  --target x86_64-apple-darwin --features "<bundle features>" -- \
  -Ztime-passes -Ztime-llvm-passes)

# dep duplicates
cargo tree -d

# bundle (production-equivalent)
./script/bundle
```
