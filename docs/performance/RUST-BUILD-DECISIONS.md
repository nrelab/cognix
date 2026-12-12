# Rust Build Decisions

Trade-offs and rationale for build-system decisions in this repo. Update when a decision changes.

## Toolchain

- **Pinned toolchain vs. Homebrew shadowing.** `rust-toolchain.toml` pins 1.100.1, but Homebrew Rust (`/usr/local/bin/rustc`, 1.93.1) shadows rustup proxies when `~/.cargo/bin` isn't first in PATH. Consequences observed: all local builds used 1.93.1 (different fingerprints than CI → cache misses when switching), and aarch64 cross-compile failed (`can't find crate for core`). **Decision:** treat the pinned toolchain as canonical; fix PATH or remove Homebrew rust on dev machines. Do not "fix" by editing `rust-toolchain.toml`.

## Profiles

- **`release-lto` uses `lto = "thin"`, not fat LTO.** ThinLTO gives most of the runtime win at a fraction of fat-LTO link cost. On this 4-core machine the ThinLTO link of a channel bin still exceeded 70 min — dominated by the ~900k-LOC `cognix` crate's bitcode, not the LTO mode itself. Fat LTO (`lto = true`) is expected to be strictly slower to build; only reconsider with per-module profiling (P2-2).
- **`debug = true` in release profiles is deliberate** (full DWARF → `.dSYM` for crash symbolication of dogfood/preview builds). It is also the single largest *reversible* compile-time cost (B2). Any reduction (`line-tables-only`, packed dSYM, or `debug = 0`) must be validated against Sentry symbolication before changing production profiles. Dev-channel profile `release-lto-debug_assertions` is the safest first candidate.
- **CGU=256 is isolated to the dogfood app crate profile as a Phase 12 candidate.** A full dev universal build completed on the pinned toolchain; the ARM Cargo build took 116m28s and both binary architectures have matching dSYM UUIDs. ThinLTO output and binary sizes are recorded in `benchmark-results.md`. The universal app launched; a repeat bundle run passed local ad-hoc code-sign verification, but no distribution credentials or Team ID were available. Existing debug integration tests passed terminal scrolling and opening command search; history fixture and assistant panel checks failed for recorded reasons, and no live agent request was sent. Keep the setting limited to `release-lto-debug_assertions.package.cognix` until release signing and candidate-app interactive behavior are validated; stable `release-lto` retains the default 16.
- **`panic`, `overflow-checks`, `incremental` unchanged.** `panic = "abort"` would break unwinding-dependent error paths in a GUI app; `incremental` stays off for release (disk cost ~tens of GB; revisit only for the dogfood profile, P3-2).

## Linker (macOS)

- **Apple `ld64` retained.** The link phase is slow because of input size (debug info + ThinLTO bitcode), not the linker. `ld64.lld` via `-Zlinker-features=lld` is nightly-only and risks breaking the codesign/dSYM pipeline; revisit only if P1-1 shows linking still dominates. No Linux linkers (mold/lld) apply to macOS.

## Packaging pipeline

- **Schema generator now shares bundle artifacts (implemented).** Previously it resolved through the virtual workspace manifest with no features/target → full dep recompile (~92 min). Now `script/prepare_bundled_resources` accepts `[channel] [cargo_profile] [features] [target]` and uses `app/Cargo.toml` + the bundle's exact `--features`/`--target`/`--profile`, so `generate_settings_schema` reuses the same unit graph. Channel configs still require `COGNIX_CHANNEL_CONFIG_DIR`.
- **Universal binaries are opt-in via toolchain.** `script/bundle` defaults to universal; on machines where rustup's pinned toolchain (with both std targets) is shadowed, use `--arch x86_64` (or `--nouniversal`). CI/release machines must run the pinned toolchain.

## Dependencies

- **Vendored sources stay.** `.cargo/config.toml` source replacement gives reproducible offline-ish builds; keep `cognix-vendor sync` as the update path.
- **141 duplicate versions in Cargo.lock** are a known cost (each compiles separately). Dedup is P2-1 — only via `cargo update`/manifest changes, never by editing Cargo.lock by hand.
- **ML stack (`candle`, `tokenizers`)** is feature-gated behind `nld_onnx_model`/`nld_improvements`; verify per-channel necessity before gating further (P2-3). Do not remove unconditionally — channels may depend on it.

## Workspace architecture

- **No crate splits performed.** The `cognix` crate's size is a real cost (~45–63 min lib compile + >70 min bin LTO link) but splitting a ~900k-LOC crate with 277 features is high-risk; deferred behind `-Z timings`/`llvm-lines` attribution (P2-2). Crate boundaries that already exist (e.g. `cognix_util`, `cognixui_core`) are kept.

## CI / caching

- Not yet modified. sccache-style caching can dedupe dependency crates but cannot cache the final `cognix` ThinLTO link — the dominant cost — so expected CI gains are bounded. Audit `ci.yml`/`populate_build_cache.yml` keys (rustc version, target, profile, features) before enabling (P3-3).
