# Rust Build Optimization Plan

Phased, evidence-gated plan. Each item lists bottleneck → baseline → change → validation → acceptance. Nothing here is applied blindly; items marked "needs benchmark" require an A/B run (see `script/bench-build.sh` and RUST-BUILD-BENCHMARKS.md) before merge.

## P0 — Done

### P0-1 Schema generator reuses bundle artifacts — IMPLEMENTED

- Bottleneck: B1 above (~92 min redundant dep rebuild on clean `make package`).
- Change: pass `app/Cargo.toml`, `--profile`, `--target`, `--features` from bundle scripts into `prepare_bundled_resources` (macOS/Linux/Windows).
- Validation: `bash -n script/prepare_bundled_resources`; run `make package BUNDLE_ARGS="--arch x86_64"` with `COGNIX_CHANNEL_CONFIG_DIR` set on a warm target dir and confirm the `Generating settings schema` step finishes in seconds and emits no `Compiling` lines for deps.
- Acceptance: schema step wall time < 2 min warm; no duplicate dep units in `target/<profile>`.

## P1 — High impact, limited risk (needs benchmark)

### P1-1 Reduce release DWARF: `debug = "line-tables-only"` or packed dSYM

- Bottleneck: B2. `debug = true` → `debuginfo = 2` for all ~1497 crates; 390 MB dev binary; large ThinLTO inputs.
- Experiment matrix (on `release-lto`, stable channel features, isolated `CARGO_TARGET_DIR`):
  1. baseline `debug = true`
  2. `debug = "line-tables-only"`
  3. `debug = 0` + confirm whether crash symbolication still works (bundle produces `.dSYM` via dsymutil — verify `script/macos/bundle` dsymutil step still yields usable symbols)
- Decision rule: keep whichever preserves required diagnostics with the largest compile+link+size win. Do NOT change the production `release-lto` profile until numbers exist; consider applying to `release-lto-debug_assertions` (dogfood dev channel) first since iteration matters more there.
- Acceptance: ≥15% reduction in release-lto wall time OR ≥30% binary size reduction, with symbolication verified.

### P1-2 Channel feature-set consistency for local dev

- Bottleneck: B4. Devs running `cargo build --workspace` then `make bundle` pay a second full dep compile.
- Change (docs/tooling only): document in AGENTS.md/README that `cargo bundle --bin <channel>` after `make build` is expected to rebuild deps; prefer building via `make bundle`/`make package` for release-profile work and `cargo build --workspace` for dev iteration (different profiles — `debug` vs `release-lto*` — so some duplication is unavoidable).
- Optional: add a `make build-bundle` note. No Cargo.toml change.

### P1-3 Toolchain pin enforcement

- Bottleneck: B6. Homebrew rust shadowing caused the aarch64 universal-build failure and means all local numbers may differ from CI.
- Change: none in repo (env fix); document required PATH (`~/.cargo/bin` before `/usr/local/bin`) in docs/performance + AGENTS.md. Optionally add a `script/check-toolchain` guard that warns when `rustc --version` ≠ `rust-toolchain.toml` channel.

## P2 — Structural, measure first

### P2-1 Duplicate dependency triage

- Run `cargo tree -d` (needs lock-free window), `cargo update --dry-run`-style review; dedupe where semver-compatible. Each removed duplicate removes a full compile per profile.
- Acceptance: ≥10% fewer compiled units on clean build, no API breakage.

### P2-2 `cognix` crate decomposition analysis

- Use `cargo +nightly build --profile release-lto -Z timings` (or `cargo llvm-lines`) to attribute the ~45–63 min lib compile to modules. Only split crates if a clean boundary exists (e.g. terminal view, workspace view are already huge single files — intra-crate, not crate boundaries).
- High risk: changes feature unification, LTO scope, and incremental behavior. Require dedicated benchmarking before any split.

### P2-3 `nld_onnx_model`/ML dep gating audit

- Verify which channels/features actually need `candle*`/`tokenizers`; if stable doesn't need it, ensure it's not in the stable feature closure (the stable build attempt compiled it — confirm whether via `nld_improvements` in base FEATURES or transitive). If wrongly included, gate it → potentially large dep-graph reduction.

## P3 — Experimental

### P3-1 Linker experiment: `ld64.lld` on macOS

- Rust nightly supports `-Zlinker-features=lld`; stable alternative `-C linker=<path-to-ld64.lld>` is fragile. Only pursue if P1-1 shows link time still dominates after debuginfo reduction. Requires LLVM lld installed; must not break codesigning/dSYM pipeline — test end-to-end `script/bundle`.

### P3-2 Incremental release for dogfood profile

- `release-lto-debug_assertions` is the dev-channel profile; enabling `incremental = true` there could speed repeated local package builds at cost of disk (~tens of GB target dir already 66 GB). Benchmark disk vs time before adopting.

### P3-3 sccache / CI cache audit

- Inspect `ci.yml` + `populate_build_cache.yml`: cache keys should include rustc version, target triple, profile, and feature hash; sccache helps dep crates but NOT the final LTO link of `cognix` bins (the dominant cost). Expect modest CI gains; document expected ceiling.

## Validation Gates (every change)

```
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace            # or targeted subset for script-only changes
# plus the exact packaging command used for the baseline
```

## Risks

- Debug-info reduction may degrade crash reports for dogfood/preview channels — verify Sentry symbolication path (`cocoa_sentry` feature) before shipping.
- Feature-gating ML deps could break channels that silently relied on them — check channel config JSONs in `~/Desktop/cognix/channel-configs` / repo equivalents.
- All profile changes must be benchmarked on the pinned toolchain (1.100.1 via rustup), not Homebrew 1.93.1, before being declared improvements.
