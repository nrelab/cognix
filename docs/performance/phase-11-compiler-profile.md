# Phase 11B — Rust Compiler Profile (`cognix` lib)

## Method

`RUSTC_BOOTSTRAP=1` (no nightly install needed; pinned rustc 1.100.1)
+ `cargo rustc --lib --profile release-lto-debug_assertions
--target x86_64-apple-darwin --features <bundle features> --
-Ztime-passes -Ztime-llvm-passes`, with
`COGNIX_CHANNEL_CONFIG_DIR` set as `script/macos/bundle` does.
Instrumented run: **103m10s total cargo** (dep rebuilds included);
rustc `total` pass time for `cognix` lib = **5173s ≈ 86 min**
(production uninstrumented lib ≈ ~55 min — instrumentation overhead
~50%, but phase proportions are representative).
Log: `/tmp/cognix-time-passes.log`.

## Headline attribution

| Phase | Seconds | % of 5173s |
|---|---:|---:|
| **`LLVM_passes`** (LLVM opt pipeline over all CGUs) | **3479.0** | **67.3%** |
| `codegen_to_LLVM_IR` (mono items → IR lowering) | 941.4 | 18.2% |
| `generate_crate_metadata` (mono partitioning/collect finalize) | 457.7 | 8.8% |
| `type_check_crate` | 278.9 | 5.4% |
| `MIR_borrow_checking` | 221.7 | 4.3% |
| `monomorphization_collector_graph_walk` | 214.9 | 4.2% |
| `macro_expand_crate`/`expand_crate` | 202.4 | 3.9% |
| `resolve_crate` + `late_resolve_crate` | 61.3 | 1.2% |
| `partition_and_assert_distinct_symbols` | 40.9 | 0.8% |
| link/rlib write + misc | ~50 | ~1% |

(Nesting note: `codegen_crate` 3416s wraps `codegen_to_LLVM_IR` +
`LLVM_passes`; percentages vs `total` overlap — treat LLVM_passes ≈
two-thirds of all rustc time as the robust figure.)

## Interpretation

1. **~2/3 of `cognix` lib compile is LLVM optimization**, not Rust
   frontend work. Type-check + borrowck + expansion + mono collection
   together ≈ ~20–25 min of the ~86 min instrumented run (~30%).
2. Peak RSS during codegen: ~7.7 GB (`LLVM_passes` start) → consistent
   with the ~9 GB audit peak; `line-tables-only` did not inflate it.
3. The frontend is *not* the bottleneck — monomorphization *collection*
   (215s) and metadata generation (458s) are moderate; it's the
   per-CGU LLVM opt over a gigantic mono-item set.
4. For the **bin** targets the same LLVM_passes dominance applies, plus
   ThinLTO backend cross-crate inlining — matching the observed
   ~2h `dev` bin rustc.

## Consequences for optimization

- Crate splitting helps *incremental* builds (unchanged crates skip
  LLVM_passes entirely) more than clean builds — the parallelism
  argument, not the "smaller crate compiles faster" argument.
- `codegen-units` directly partitions LLVM_passes work: default 16.
  More CGUs → more parallel LLVM opt on 4 cores is already saturated;
  fewer CGUs → longer serial opt. Not an obvious win; experimental.
- `opt-level` reduction is the only direct lever on LLVM_passes —
  rejected (runtime perf).
- `-Ztime-llvm-passes` per-pass detail was requested but produced no
  per-pass lines in this run (flag may need `-Cllvm-args=-time-passes`
  on this toolchain) — follow-up if finer attribution needed.
- `-Zself-profile` (query-level) remains the next instrumentation step
  for frontend internals; deferred — frontend is only ~30% and already
  well-understood (type_check 279s, borrowck 222s, expand 202s).
