# Benchmark Results

## Existing A/B (measured, this repo)

Source: `target/perf-results/lto-ab-20261207-232422.log(.build)` —
Intel i5-7500, rustc 1.93.1, x86_64-apple-darwin, features
`release_bundle,cocoa_sentry,extern_plist,gui,nld_improvements`,
isolated `CARGO_TARGET_DIR`s (`target/perf-release-lto*`).

| Metric | `release-lto` (debug=true) | `release-lto-nodebug` (debug=0) | Δ |
|---|---|---|---|
| Total wall time | 245m 11s | 99m 46s | **−145m 25s (−59%)** |
| Binary size | 386,552,848 B | 366,160,692 B | −20.4 MB (−5%) |

Interpretation: debuginfo generation + ThinLTO/debug-info merging +
dsymutil/link of DWARF is the single largest measured cost. `debug =
"line-tables-only"` (O1) sits between the two; expected to recover most of
the time delta while retaining file:line symbolication.

## Incremental / warm rebuilds

- Dev profile (`cargo build --workspace`, warm deps): ~21 min (prior audit).
- Warm release rebuild after touching `app/src`: dominated by `cognix` lib +
  bin ThinLTO link — expected ~1.5–3h under `debug = true`; O1 targets this.
- `generate_settings_schema` after P0-1 fix: reuses dep artifacts; remaining
  cost is one app-scale LTO link (see R2).

## Cross-compile (aarch64) — observed 2026-12-09

`release-lto-debug_assertions`, rustc 1.100.1:

- deps: ~1h 20m; `cognix` lib: ~1h 35m; `dev` bin rustc+link: >2h 10m
  (in progress at time of writing — consistent with B1+B2 dominance).

## Post-change verification — Phase 10 (2026-12-10, x86_64)

Command: `./script/bundle` (dev channel), which runs
`cargo build --target=x86_64-apple-darwin --profile
release-lto-debug_assertions --bin=dev --features
release_bundle,cocoa_sentry,extern_plist,agent_mode_debug,jemalloc_pprof,heap_usage_tracking,gui,nld_improvements`.

rustc 1.100.1, Intel i5-7500 host. Verified `-C
debuginfo=line-tables-only` present in the `cognix` lib and `dev` bin
rustc invocations.

### Measured timeline (artifact mtimes + process elapsed)

| Stage | Window | Duration |
|---|---|---|
| deps + build scripts | 00:14 → ~00:5x | ~40–60 min (est.) |
| `cognix` lib rustc (ThinLTO codegen) | → 01:15 | ~20–55 min |
| `dev` bin rustc (codegen+ThinLTO) | ~01:1x → 03:10 | ~1h 55m |
| ld64 link | ~03:10 → ~03:14 | ~4 min |
| dsymutil | ~03:14 → ~03:21 | ~7 min |
| bundle (.app assemble) | → 03:22 | <1 min |
| **Total x86_64 leg** | 00:14 → 03:22 | **~3h 08m** |

### Artifact sizes (new profile vs previous `debug = true` build)

| Artifact | `line-tables-only` (new) | `debug = true` (old) | Δ |
|---|---|---|---|
| `dev` binary | 413,153,032 B (394 MiB) | 408,565,216 B (390 MiB)* | +4.5 MB (~noise; different hash set) |
| `dev.dSYM` | **857 MB** | **2.0 GB** | **−57%** |
| `libcognix` rlib | 1,465,612,344 B | 2,148,365,568 B | −32% |

\* old binary is `deps/dev-d838c80895e0d241` from the Dec 7 full-debug
build; not a perfectly matched A/B (different dep hash set) but same
profile/features/target.

### Debug-artifact validation

- `file dev`: Mach-O 64-bit executable x86_64 ✓
- `dwarfdump --uuid dev` == `dwarfdump --uuid dev.dSYM/.../DWARF/dev`:
  `E8B76DFD-06DD-3A33-9473-29A5D770F659` — **UUIDs match** ✓
- dSYM `__debug_*` sections present: `__debug_line`, `__debug_info`,
  `__debug_abbrev`, `__debug_str`, `__debug_aranges`, `__debug_ranges`,
  `__debug_loc` — file:line line-tables retained ✓
- Symbols (`nm` T/t entries) intact — not stripped ✓

### Comparison vs baselines (caveats apply)

- vs aarch64 `debug = true` full build (288 min, different arch): the
  x86_64 `line-tables-only` leg at ~3h08m is directionally consistent
  with a large debuginfo win, but arch and warm-cache state differ —
  **do not quote as a percentage**.
- vs `release-lto` A/B (245 min debug=true / 100 min debug=0, different
  profile + feature set): `line-tables-only` expected between the two;
  the measured dSYM −57% and rlib −32% corroborate that most DWARF bulk
  was eliminated.

### aarch64 leg — completed on retry (2026-12-10)

- Deps: ~55 min (vs ~1h20m under `debug = true` — dep debuginfo also
  reduced).
- `cognix` lib rustc: ~53 min (vs ~1h35m under `debug = true`).
- `dev` bin rustc attempt 1: **SIGKILL at ~2h30m** during ThinLTO
  codegen — `signal: 9`, consistent with macOS jetsam memory pressure
  on this 24 GB host. Not a compile error; transient.
- `dev` bin rustc attempt 2: **~3h35m** (slower than x86_64's ~2h —
  cross-compile ThinLTO backend), RSS stable ~2.5 GB, completed
  cleanly, then ld64 + dsymutil.
- Found + fixed a latent bundle-script bug (see below).

### Final artifacts (universal bundle)

| Artifact | Value |
|---|---|
| `CognixDev.app/.../dev` | Mach-O universal (x86_64 + arm64), ~790 MB fat |
| `dev.dSYM` (lipo'd universal DWARF) | 1.5 GB |
| `CognixDev.dmg` | 307 MB |
| Per-arch UUID match binary↔dSYM | x86_64 `E8B76DFD-…`, arm64 `9B31D87B-…` ✓ |

### Bundle-script fix (script/macos/bundle)

`lipo -create -output "$OUT_DIR/$COGNIX_BIN.dSYM"` failed with
"can't move temporary file … (Is a directory)" because a stale
`dev.dSYM/` **directory** (dated Dec 7, leftover from an earlier run)
occupied the output path — lipo writes a `*.lipo` temp file then
renames it, which cannot replace a directory. The merged 1.5 GB
universal DWARF had already been produced; only the rename failed.

Fix: `rm -rf "$OUT_DIR/$COGNIX_BIN.dSYM"` added to the existing
outdir cleanup alongside the `.app`/`.dmg` removals. Re-running
`./script/bundle` then completed end-to-end: warm x86_64 leg ~1 min,
aarch64 fully cached, lipo → bundled resources → DMG → done.

### Warm/incremental observation

Re-running `./script/bundle` immediately after a successful x86_64 leg:
cargo `Finished` in **1m 12s** — fingerprint checking + bundling only,
zero recompilation. Confirms profile changes invalidate correctly and
warm builds are cheap when nothing changed.

### Validation status

- `atos` file:line spot-check: **PASS** —
  `atos -o dev -l 0x100000000 0x105b5cbd0` resolved a prost
  `merge_repeated` frame to `encoding.rs:839` — file:line resolution
  works for dependency frames under `line-tables-only`. (Tool is slow
  to start on the ~400 MB binary but produces correct results.)
- Universal binary ↔ dSYM UUIDs match per-arch (x86_64 + arm64) —
  required pairing for symbolication ✓
- Sentry end-to-end symbolication of a real crash report still pending
  (needs staging upload) — but the underlying DWARF line-table data it
  consumes is verified present and resolvable on both arches.
- No application behavior change expected: profile-only debuginfo
  change; `debug-assertions`/`overflow-checks` untouched.
