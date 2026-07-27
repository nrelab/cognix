# Rust Build Baseline

Date: 2026-12-09. Supersedes/extends `RUST-BUILD-AUDIT.md` and
`RUST-BUILD-BENCHMARKS.md` (which remain valid; this file consolidates the
numbers used for the current optimization pass).

## Environment

| Item | Value |
|---|---|
| OS | macOS Darwin 22.6.0 (Intel) |
| CPU | Intel Core i5-7500 @ 3.40GHz (4 cores / 4 threads) |
| RAM | 24 GB |
| rustc/cargo | 1.93.1 (Homebrew, `/usr/local/bin`) for the A/B runs; pinned toolchain is 1.100.1 via rustup (`~/.cargo/bin` must precede `/usr/local/bin` in PATH — Homebrew rust shadows the rustup proxies and lacks the aarch64 std) |
| Targets | x86_64-apple-darwin (host), aarch64-apple-darwin (universal-binary cross) |
| Linker | Apple `ld` (ld64) via `cc` |
| LTO | `lto = "thin"` (release-lto*) |
| Vendored deps | `.cargo/config.toml` source-replaces crates-io + git deps with `../cognix-vendor/vendor` |

## Workspace shape

- ~65 workspace member crates under `crates/*` + the `app` package.
- `app` (`cognix`): ~898k LOC across ~1,947 `.rs` files, ~193 direct
  dependencies, ~277 features, 6 bin targets (`cognix-oss`, `cognix`,
  `stable`, `dev`, `preview`, `generate_settings_schema`) + 1 lib.
- Largest files: `app/src/terminal/view.rs` (26.5k lines),
  `app/src/workspace/view.rs` (23k lines), `app/src/terminal/input.rs`
  (14.4k lines).
- `Cargo.lock`: ~1,497 packages; ~141 duplicated crate names
  (`cargo tree -d`).
- Heavy optional dep tree: `nld_improvements` → `input_classifier/onnx_candle`
  → `candle-core/nn/onnx` + `tokenizers` (enabled for **every** app bundle on
  every channel via `script/*/bundle`).

## Profiles (root `Cargo.toml`)

| Profile | inherits | lto | debug | notes |
|---|---|---|---|---|
| `dev` | — | off | `line-tables-only` | incremental on (default) |
| `release` | — | off | `true` (full DWARF) | `split-debuginfo = "packed"` |
| `release-lto` | release | thin | `true` | stable channel |
| `release-lto-debug_assertions` | release-lto | thin | `true` → **`line-tables-only` (this change)** | dev channel, `debug-assertions = true` |
| `release-lto-nodebug` | release-lto | thin | `0` | benchmark-only profile |
| `rlto` / `rltoda` | — | — | — | name-length shims (Windows path limit) |

Bundle channel → profile mapping (`script/macos/bundle`):
`dev` → `release-lto-debug_assertions` (default `./script/bundle`),
`preview`/`stable` → `release-lto`. Features for app artifact:
`release_bundle,cocoa_sentry,extern_plist,gui,nld_improvements`
(+ `agent_mode_debug,jemalloc_pprof,heap_usage_tracking` on dev/preview,
+ `preview_channel` on preview).

## Measured baselines

### A/B: debuginfo cost (existing run, `target/perf-results/lto-ab-20261207-232422.log`)

Same machine, same feature set
(`release_bundle,cocoa_sentry,extern_plist,gui,nld_improvements`),
x86_64-apple-darwin, isolated `CARGO_TARGET_DIR`s:

| Build | Wall time | Binary size |
|---|---|---|
| `release-lto` (`debug = true`) | **245m 11s** | 386,552,848 B (~369 MB) |
| `release-lto-nodebug` (`debug = 0`) | **99m 46s** | 366,160,692 B (~349 MB) |
| **Delta attributable to debuginfo** | **~145 min (59% of total)** | ~20 MB |

`cargo` reported `Finished` for the whole app package (lib + bin + deps).
The `cognix` lib rustc alone was previously observed at ~45–63 min and the
channel bin's ThinLTO link >70 min under `debug = true`.

### Universal-binary cross-build (aarch64-apple-darwin, `release-lto-debug_assertions`)

Measured 2026-12-09 on the same machine (rustc 1.100.1 via rustup,
cold `target/aarch64-apple-darwin`):

| Stage | Wall time |
|---|---|
| Dependency graph (~1,500 crates incl. all `arborium-*` C grammars, aws-lc-sys, ring, candle, tokenizers) | ~1h 20m |
| `cognix` lib rustc (opt-level 3, thin-LTO bitcode, `debug = true`) | ~1h 35m (peak RSS ~9 GB) |
| `dev` bin rustc + ThinLTO link + dsymutil | ~1h 35m |
| **Total `cargo build` (Finished)** | **288m 24s** |

Output: `dev` = 390 MB Mach-O arm64 + `dev.dSYM`. Note: aarch64 builds pay
the same debuginfo penalty measured in the x86_64 A/B — O1 applies here too
once the dev-channel profile is used for the ARM half of universal bundles.

### Dev iteration (debug profile, warm deps)

`cargo build --workspace`: ~21 min warm (see RUST-BUILD-BENCHMARKS.md).

## Critical path (evidence-based)

1. `cognix` lib crate compile — single rustc process, ~900k LOC, opt-level 3
   + ThinLTO bitcode + full DWARF. Cannot be parallelized within one crate.
2. Channel bin rustc — ThinLTO link of the entire app; DWARF volume dominates
   link/dsymutil time (the 145-min A/B delta).
3. Dependency graph — ~1,497 packages; mostly parallel, bounded by the slowest
   C-building `-sys` crates (aws-lc-sys, ring) and proc-macro chains.
4. `generate_settings_schema` bin — links the whole `cognix` lib, but
   Phase 11 measured its rustc+link at only **4m54s** (ThinLTO dead-strips
   the unreachable app; see `phase-11-benchmark-results.md`), correcting the
   earlier ~30–60 min app-scale-link estimate (audit B1b; dep-graph
   duplication already fixed).
