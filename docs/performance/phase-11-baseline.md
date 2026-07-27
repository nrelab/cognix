# Phase 11A — Build Baseline

Date: 2026-12-10. Host: Intel i5-7500, 24 GB RAM, macOS 13 (Darwin 22.6.0),
rustc/cargo 1.100.1 (rustup pinned via `rust-toolchain.toml`), LLVM 23.1.5.
NOTE: `/usr/local/bin` Homebrew Rust 1.93.1 can shadow rustup — always put
`~/.cargo/bin` first in `PATH`.

## Toolchain / config inventory

- Workspace: root `Cargo.toml` + `app/` package `cognix` (lib + 6 bins) +
  ~40 crates under `crates/`.
- Profiles (root `Cargo.toml`):
  - `dev`: `debug = "line-tables-only"`, `split-debuginfo = "unpacked"`.
  - `release`: `debug = true`, `split-debuginfo = "packed"`.
  - `release-lto` (inherits release): `lto = "thin"`.
  - `release-lto-debug_assertions` / `rltoda`: + `debug-assertions = true`,
    `debug = "line-tables-only"` (Phase 10 change).
  - `release-lto-nodebug`: benchmark-only, `debug = 0`.
  - `[profile.release.build-override] debug = "line-tables-only"`.
- `.cargo/config.toml`: vendored sources (`../cognix-vendor/vendor`),
  `symbol-mangling-version=v0`, `link-args=-Wl,-headerpad_max_install_names`,
  `MACOSX_DEPLOYMENT_TARGET=10.14`, wasm `web_sys_unstable_apis`.
- `script/bundle` → `script/macos/bundle`: dev channel builds
  `cargo bundle --profile release-lto-debug_assertions --bin dev
  --target x86_64-apple-darwin` then `cargo build` same profile for
  `aarch64-apple-darwin`, then `lipo` universal binary + dSYM, DMG.
  Features: `release_bundle,cocoa_sentry,extern_plist,agent_mode_debug,
  jemalloc_pprof,heap_usage_tracking,gui,nld_improvements`.
- Channel config: `COGNIX_CHANNEL_CONFIG_DIR` pointing at a channel-configs
  directory (e.g. the `../channel-configs` sibling of the repo; `script/bundle`
  auto-detects it — required by `app/build.rs` config generator).

## App crate shape

- `app/src`: **898,212 LOC across 1,947 .rs files** (lib.rs itself only
  2,779 lines — cost is in the module tree).
- Largest files: `terminal/view.rs` 26,537; `workspace/view.rs` 23,006;
  `terminal/input.rs` 14,421; `editor/view/mod.rs` 8,761;
  `code_review/code_review_view.rs` 7,784; `settings_view/features_page.rs`
  7,261; `server/telemetry/events.rs` 6,984; `pane_group/mod.rs` 6,969.
- Test code is inline (`*_tests.rs`, `*_test.rs` modules) — counts toward
  LOC but is `#[cfg(test)]`-gated for normal builds.
- Workspace crates by size (src LOC): cognix_tui 94.6k, cognixui_core
  69.6k, editor 52.7k, cognixui 26.0k, ai 22.3k, cognix_completer 17.8k.

## Binary targets (all thin wrappers over `cognix::run()`)

| Bin | Lines | Role |
|---|---|---|
| `dev` | 22 | dev channel (bundle target) |
| `stable` | 19 | stable channel |
| `preview` | 21 | preview channel |
| `local` | 61 | local channel |
| `oss` | 67 | OSS channel |
| `generate_settings_schema` | 267 | schema gen (build-time tool) |

Every bin links the entire `cognix` lib → each pays an app-scale ThinLTO
link when built (see 11D).

## Dependency graph

- `cargo tree -d`: **65 duplicated crate names / 145 version entries**
  (e.g. thiserror ×3, toml ×3, tokio-rustls ×2, h2 ×2, hyper ×2).
  Full output: `/tmp/cargo-tree-d.txt` (regenerate with
  `cargo tree -d`). Most dups are transitive (aws-sdk, git2, cynic, …).
- Feature count on `cognix`: ~277 `--cfg feature=` flags in the dev bin
  rustc invocation (observed in build log).

## Measured build times (this machine)

From Phase 10 runs (profile `release-lto-debug_assertions`,
`debug = "line-tables-only"`):

| Stage | x86_64 native | aarch64 cross |
|---|---|---|
| deps + build scripts | ~40–60 min | ~55 min |
| `cognix` lib rustc | ~55 min | ~53 min |
| `dev` bin rustc (ThinLTO) | ~1h55m | ~3h35m (retry; 1st attempt SIGKILL @2h30m) |
| ld64 link | ~4 min | included above |
| dsymutil | ~7 min | ~10 min |
| **Total leg** | **~3h08m** | **~4h50m** (incl. OOM retry) |

Prior `debug = true` measurements (same repo, `target/perf-results/`):
`release-lto` clean = 245m11s; `release-lto-nodebug` = 99m46s;
aarch64 full-debug bundle = 288 min.

Warm no-op `./script/bundle` re-run: x86_64 leg `Finished` in **1m12s**.

## Artifact sizes (universal bundle, line-tables-only)

- `dev` per-arch: ~390–394 MB; fat binary ~790 MB.
- `dev.dSYM` (lipo'd universal DWARF): 1.5 GB (vs ~2 GB+ per-arch before).
- `CognixDev.dmg`: 307 MB.
- Per-arch binary↔dSYM UUIDs match (verified via `dwarfdump --uuid`).

## Reproduce

```bash
export PATH="$HOME/.cargo/bin:$PATH"
# ./script/bundle auto-detects ../channel-configs; set COGNIX_CHANNEL_CONFIG_DIR
# to your own channel-config directory to override.
./script/bundle   # universal dev bundle, profile release-lto-debug_assertions
```

Isolated perf dirs: `script/bench-build.sh` → `target/perf-*`,
logs in `target/perf-results/`.
