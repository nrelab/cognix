# Phase 11G — Memory-Aware Build Analysis (aarch64 SIGKILL)

## Incident recap (Phase 10, 2026-12-10)

`./script/bundle` aarch64 leg: `dev` bin rustc received **SIGKILL
(`signal: 9`) at ~2h30m** into ThinLTO codegen on a 24 GB Intel i5-7500
Mac also running Windsurf (2 language_server processes ~1–1.7 GB RSS
each), Safari WebContent (~0.6–1.2 GB ×several), and other Electron
apps. macOS jetsam kills the largest/pressured process — rustc's ThinLTO
backend was the biggest single consumer. Retry with identical inputs
succeeded at stable ~2.5 GB RSS → **transient memory pressure, not a
deterministic OOM in the compile itself**.

## Memory profile of the pipeline (observed RSS)

| Stage | Peak RSS observed |
|---|---|
| dep rustc (typical) | 0.5–4 GB each; ~4–8 concurrent under `CARGO_BUILD_JOBS=4` (4-core i5-7500) |
| `cognix` lib rustc | ~6–9.7 GB (prior audit peak ~9 GB) |
| `dev`/`stable` bin rustc (ThinLTO backend) | ~2.5–5 GB typical; spikes higher during LTO unit merge + object write |
| ld64 (final link) | ~0.5–2 GB |
| dsymutil | ~1–3 GB on ~400 MB binary |
| `lipo` universal DWARF | ~1.5 GB file I/O, modest RSS |

Prior audit recorded rustc peak ~9 GB — consistent with `cognix` lib +
ThinLTO bin under `debug = true`. `line-tables-only` reduced dSYM/rlib
size ~32–57% and likely shaves some backend memory, but ThinLTO's
in-memory module graph is unchanged.

## Contributors to the kill

1. **Concurrent heavy processes** — Windsurf language servers + Safari
   + Docker/VMs can hold 6–10 GB; leaves <14 GB for the build.
2. **rustc ThinLTO backend parallelism** — LLVM ThinLTO backend runs
   codegen for many units in parallel *within one rustc process*;
   peak ≈ Σ concurrent unit working sets. `codegen-units` (default 16)
   bounds this indirectly.
3. **Cargo jobserver** — `CARGO_BUILD_JOBS` unset → defaults to
   `nproc` = 4 on this i5-7500. During the dep stage 4 rustc × ~2–4 GB
   ≈ 8–16 GB — already near the edge *before* the app crate stages.
4. **Cross vs native** — aarch64 codegen isn't inherently heavier, but
   it ran while the x86_64 leg artifacts + Windsurf were resident;
   also cross-LTO may serialize differently.
5. **No swap headroom tuning** — macOS dynamic pager handled it, but
   jetsam acted first.

## Options evaluated

| Lever | Effect | Verdict |
|---|---|---|
| `CARGO_BUILD_JOBS=2` during dep stage | halves concurrent rustc RSS (~4–8 GB saved) | slows dep stage ~2×; only helps if deps are the pressure point — they weren't (kill was in bin rustc) |
| `-C codegen-units` ↑ (e.g. 256) | smaller per-unit LLVM working sets; ThinLTO backend peak ↓ | experimental; may *increase* total CPU (more units) and slightly hurt runtime; needs A/B |
| `-C codegen-units` ↓ | fewer, larger units → higher peak | wrong direction |
| Sequential arch builds (already sequential in script) | — | already the case; `cargo build` per-arch is serial in `script/macos/bundle` |
| `CARGO_BUILD_JOBS` for the single-crate stages | not a no-op — Cargo's jobserver tokens can also cap parallel LLVM/codegen work inside a single rustc process, so lowering jobs may reduce peak RSS (and lengthen the stage) | unmeasured — treat as an experiment alongside `-C codegen-units` |
| Free memory before bundle (quit apps) | removes the transient cause | operational, zero code risk — **recommended runbook note** |
| `--skip-build` + pre-warmed caches | avoids re-running the risky stage | already possible via script flag |
| Reduce debug info further (`debug=0`) | smaller DWARF → less dsymutil/link memory, but loses line tables | rejected — defeats Phase 10 purpose |
| `llvm-args=-threads=N` / ThinLTO thread cap | cap LLVM backend threads → lower peak, longer wall time | possible via RUSTFLAGS; unmeasured |

## Conclusion

The SIGKILL was **environmental memory pressure during a ~2.5–3.5h
single-process ThinLTO compile**, not a systematic leak. The compile's
own RSS (~2.5–5 GB observed on retry) is well within 24 GB *if* the
rest of the system isn't holding 10+ GB. Recommendations:

1. Document "close heavy apps before `./script/bundle`" in the build
   guide (done in `build-performance-guide.md`).
2. Keep `CARGO_BUILD_JOBS` default (4) — dep-stage parallelism is a
   feature; the kill wasn't there.
3. If kills recur on CI/self-hosted runners, experiment with
   `-C codegen-units=256` or `-C llvm-args=-threads=2` for the
   `release-lto-debug_assertions` profile — measure wall-time and peak
   RSS before adopting.
4. Consider `--skip-build` workflows for re-bundling.

## Addendum (Phase 12 E1): instrumentation memory blowup

The `-Ztime-passes -Ztime-llvm-passes -Zllvm-time-trace` instrumented
`dev` bin build peaked at **51.9 GB physical footprint** (sample(1))
and was killed at 4h03m during `TimeTraceProfiler::write` — the
`-Zllvm-time-trace`/`-Ztime-llvm-passes` event vector grows
unboundedly across ~16 ThinLTO partitions × millions of pass events,
then serializes a 1.5 GB JSON. On a 24 GB host this is fatal.

**Rule**: never combine `-Zllvm-time-trace`/`-Ztime-llvm-passes` with
a full-app ThinLTO build on this machine. `-Ztime-passes` alone is
acceptable (~+30% wall, bounded memory). For per-pass attribution use
the truncated trace's early events or smaller-scope builds.
