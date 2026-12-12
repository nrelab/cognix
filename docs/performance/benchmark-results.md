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

---

## Phase 12 — CGU=256 end-to-end validation (2026-12-11)

Branch `perf/phase-12-llvm-optimization`. Candidate: `[profile.
release-lto-debug_assertions.package.cognix] codegen-units = 256`
(dogfood profile only; stable `release-lto` unchanged).

### Reproducible reference baseline (Phase 10/11, same host/features)

Host: 24 GB macOS, rustc 1.100.1, `MACOSX_DEPLOYMENT_TARGET=10.14`,
profile `release-lto-debug_assertions`, target `x86_64-apple-darwin`,
features `release_bundle,cocoa_sentry,extern_plist,agent_mode_debug,
jemalloc_pprof,heap_usage_tracking,gui,nld_improvements`.

| Stage | x86_64 baseline | aarch64 baseline |
|---|---|---|
| deps (warm-ish) | ~50–60 min | ~55 min |
| `cognix` lib rustc | ~55–74 min | ~53 min |
| `dev` bin rustc+link | ~1h55m–2h05m | ~3h35m (retry; first attempt jetsam-killed ~2h30m) |
| `dev` binary size | 413,153,032 B | (universal leg) |
| `dev.dSYM` | ~857 MB/arch → 1.5 GB universal | same |
| `CognixDev.dmg` | — | 307 MB |

Reproduce baseline: `./script/bundle` on main @ Phase-10 commits
(`6add1aa`, `75a3014`, `d25a833`) with `COGNIX_CHANNEL_CONFIG_DIR`
pointing at `../channel-configs`.

### Screen results (single-sample, not controlled)

| Experiment | Result | vs baseline |
|---|---|---|
| E4a bin-only `-C codegen-units=256` | 84m23s rustc+link; bin 412,638,672 B; dSYM 857 MB | ~−33% bin stage |
| E4b lib package-override CGU=256 | 46m25s rustc (real 47m47s); rlib 1.56 GB (+6%) | ~−16–37% lib stage |

### Bundle validation run (this run)

`./script/bundle` dev channel, launched ~00:37, watcher PID 7469
(`/tmp/bundle-stage-times.log`, `/tmp/bundle-rss-samples.log`,
`/tmp/rustc-cmdline-*-{arch}.txt`).

- **x86_64 leg: complete ~03:35.** `dev` rustc confirmed
  `-C codegen-units=256` in invocation. Binary 428,199,408 B
  (+3.8% vs E4a screen — unattributed; candidates: lib CGU=256 vs
  bin-only CGU=256 changes ThinLTO partitioning, or env/build-script
  differences; features verified identical).
- **Instrumentation gap**: watcher restarted at 03:47 wiped x86_64
  stage-transition log; x86_64 stage times are mtime-derived only
  (bin 03:22, dSYM ~03:26). Continuous RSS sampling covers aarch64
  onward only.
- **aarch64 leg: complete.** `cargo build` finished in **116m28s**.
  The final ARM `dev` rustc command used `-C codegen-units=256`;
  the architecture-specific app binary is **425,893,056 B** (~406 MiB).
  The ARM binary UUID is `5BA0D463-5CE3-3A6A-BD75-0CE1F7C1F18C`, and it
  matches its dSYM. This was a single production bundle run with a warm
  target directory; the aggregate Cargo duration includes whichever
  dependencies and workspace crates were rebuilt, so it is not a controlled
  stage-by-stage A/B against the old ARM baseline.
- The surviving stage watcher log records ARM app-crate compilation around
  03:59:55, the `dev` bin around 04:22:58, and no active crates around
  05:23:13. These transitions imply roughly **23 min** for the app-crate
  stage and **60 min** for the bin/link stage. The watcher sampled at
  intervals, and its log began after ARM dependency compilation was already
  underway, so treat these as approximate observations; they do not account
  for the full 116m28s Cargo duration or replace a controlled baseline.

### Universal package result

- The bundled `CognixDev.app/Contents/MacOS/dev` is a fat binary containing
  x86_64 and arm64. Its UUIDs match the universal `dev.dSYM` for both
  architectures: x86_64 `EF51C846-81D0-3978-850B-3FBD01E0933A`; arm64
  `5BA0D463-5CE3-3A6A-BD75-0CE1F7C1F18C`.
- Universal app binary: **815 MiB**. Universal dSYM: **1.6 GiB**.
- `CognixDev.dmg`: **327,976,042 B** (~313 MiB); `hdiutil verify` reports
  a valid checksum.
- Settings schema was generated (87,844 B). The third-party license
  generator logged three deprecated `GPL-2.0` identifier errors but
  continued, and the bundle script produced the app and DMG.
- The initial bundle run had no signing credentials and skipped code signing;
  that initial app was unsigned. The candidate app launched and remained
  running after startup. See the repeat-bundle result below for later local
  ad-hoc signing verification.

### Repeat-bundle and local signing validation

A `--skip-build --selfsign` rerun initially exposed a packaging bug:
`install_name_tool -add_rpath` failed when the framework rpath was already
present. `script/macos/bundle` now checks each executable's `LC_RPATH` before
adding the path. `bash -n script/macos/bundle` passed, and a second rerun with
`RUNNER_NAME=nsc-local` completed using the existing binaries. It skipped
Finder window styling, locally ad-hoc-signed the app, rebuilt the DMG, and did
not submit anything for notarization.

- `codesign --verify --deep --strict`: **PASS** on the app. Signature is
  ad-hoc with the runtime flag and has no Team ID; it is not a distribution
  signature.
- The rebuilt ad-hoc app launched successfully and its process remained
  running during the startup check; it was closed afterward. This confirms
  startup only, not interactive behavior in the optimized app.
- Universal binary and dSYM UUIDs still match for both architectures.
- Final DMG: **331,568,805 B** (~316 MiB). `hdiutil verify`: **VALID**.

### Integration smoke results

These checks used the existing `target/debug/integration` runner with
`COGNIXUI_USE_REAL_DISPLAY_IN_INTEGRATION_TESTS=1`; they are behavioral
cross-checks, not runtime measurements of the optimized release binary.

- `test_block_based_snackbar_scroll_to_top`: **PASS** (exit 0).
- `test_ctrl_r_multi_cursor`: **PASS** (exit 0; opens command search).
- `test_command_search_loads_history`: **FAIL**, test fixture migration
  `remove_cognix_drive_asset_width` refers to a missing SQLite column.
- `test_ask_cognix_ai_keybinding_for_selected_block`: **FAIL**, expected
  selected-block context was absent from the assistant editor. This test
  did not submit a model request.
- No live agent response was requested. Manual search/agent behavior in the
  candidate release app remains unverified.

### Optimized-profile integration attempt

The `release-lto-debug_assertions` integration runner was built so the app
crate used the CGU=256 package override. Cargo reported **101m34s** for this
test-enabled profile build. The first build attempt was interrupted by the
server restart; the resumed build needed elevated access because Metal shader
compilation writes Clang modules under `~/.cache/clang`.

`test_ctrl_r_multi_cursor` was then attempted with the normal command session
and with a PTY, both using
`COGNIXUI_USE_REAL_DISPLAY_IN_INTEGRATION_TESTS=1`. Both runs failed during
window setup before the test steps: the macOS integration delegate could not
get `NSPasteboard::generalPasteboard` (nil). The optimized test runner
therefore compiled, but this environment did not complete an optimized UI
smoke. A second smoke, `test_block_based_snackbar_scroll_to_top`, failed at
the same pasteboard setup point, showing this is not specific to command
search. No external agent request was sent.

### Pending gates

Distribution signing remains unavailable without credentials. The debug
runner's fixture/assertion failures and the optimized runner's pasteboard
setup failure are documented. Manual search and agent behavior in the
candidate release app remain unverified. Keep CGU=256 as a dogfood-profile
candidate until these remaining checks are complete; stable `release-lto` is
unchanged.
