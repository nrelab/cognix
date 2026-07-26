# Build Performance Guide

Practical guidance for working in this repo's build system.

## Toolchain (read first)

- Pinned toolchain: **rustup 1.100.1** (`rust-toolchain.toml`).
- Homebrew Rust (`/usr/local/bin`, currently 1.93.1) **shadows the rustup
  proxies** if it precedes `~/.cargo/bin` in PATH. Symptoms: wrong rustc
  version, `can't find crate for std`/`core` on `--target
  aarch64-apple-darwin`, and `./script/bundle` universal builds failing at
  the aarch64 link.
- Fix: `export PATH="$HOME/.cargo/bin:$PATH"` before building, or remove the
  Homebrew rust.
- Verify: `rustc --version` should print `1.100.1` inside the repo.

## Profiles — which to use

| Goal | Command / profile |
|---|---|
| Daily dev iteration | `cargo build --workspace` (dev profile, incremental) |
| Dev-channel app bundle (default) | `./script/bundle` → `release-lto-debug_assertions` |
| Single-arch quick bundle | `./script/bundle --arch x86_64` |
| Stable bundle | `./script/bundle --channel stable` → `release-lto` |
| No-debug benchmark | `cargo build --profile release-lto-nodebug` |

`release-lto-debug_assertions` now uses `debug = "line-tables-only"` —
expect substantially faster bundles than the old `debug = true` (~59% of
build time was debuginfo; see `rust-build-baseline.md`). Stable keeps full
DWARF for crash symbolication until line-tables-only dSYMs are validated
with Sentry.

## Packaging requirements

- `COGNIX_CHANNEL_CONFIG_DIR` must point at the channel-configs directory
  (the bundle script auto-detects `../channel-configs`; override with the
  env var).
- `make package`/`script/bundle` run `cargo bundle` + plist updates +
  lipo (universal) + dmg + codesign. Codesigning needs the keychain
  passwords (GCP Secret Manager or `--read-passwords-from-env`).
- `--check-only` runs `cargo check` for both arch targets without bundling;
  `--skip-build` reuses existing binaries; `--nosign` skips signing entirely,
  while `--selfsign` still signs — with a local Apple Development certificate,
  falling back to an ad-hoc signature when none is found.

## Dependency hygiene

- Deps are vendored via `../cognix-vendor/vendor` + `.cargo/config.toml`
  source replacement. Update through the vendor tool, not by editing
  Cargo.lock.
- `cargo tree -d` shows ~141 duplicate versions — dedup is planned work
  (see `optimization-plan.md` R3), not something to hand-fix.
- Every app bundle compiles the `nld_improvements` ML stack
  (`candle-*`, `tokenizers`) — it's required by all channels.

## Measuring builds

- `script/bench-build.sh [profiles...]` — isolated `target/perf-*` dirs,
  clean+incremental timings → `target/perf-results/`. Each benchmark cleans
  its own `target/perf-<label>` dir before the clean build, so repeated runs
  start cold; the incremental leg then reuses those artifacts.
- `cargo build --timings` produces `target/cargo-timing.html` for
  per-unit critical-path analysis (use on warm caches for incremental
  questions; cold release-lto runs take hours on 4-core machines).
- For A/B profile experiments always use isolated `CARGO_TARGET_DIR`s so
  artifacts don't contaminate each other.

## Known slow stages (don't be surprised)

- `cognix` lib rustc: ~45–95 min under release-lto* on this machine —
  single crate, ~900k LOC, cannot be parallelized.
- Channel bin ThinLTO link: tens of minutes to hours; scales with debuginfo
  (now reduced for the dev profile).
- First clean build of the dep graph: ~1.5h (C-building `-sys` crates +
  ~30 arborium tree-sitter grammars + candle/tokenizers).

## Compiler profile (Phase 11, measured)

`-Ztime-passes` on the `cognix` lib (rustc 1.100.1, rltoda profile,
bundle features): **LLVM_passes ≈ 67%** of rustc time; frontend
(typecheck 279s, borrowck 222s, expand 202s, mono-collect 215s,
metadata 458s) ≈ 30%. The app-crate cost is LLVM optimization over a
~900k-LOC mono-item set — crate splits mainly help *incremental*
rebuilds (unchanged crates skip LLVM entirely).

## Memory-pressure runbook (aarch64 SIGKILL, Phase 11G)

The `dev` bin rustc was jetsam-killed once at ~2.5h into ThinLTO on a
24GB host running heavy Electron/Safari apps; retry at stable ~2.5GB
RSS succeeded. Before `./script/bundle` on memory-constrained machines:

- Quit heavy apps (browsers, IDE language servers, VMs) — the compile
  itself only needs ~3–8GB but the system was already loaded.
- If kills recur, experiment with `-C codegen-units=256` or
  `-C llvm-args=-threads=2` on the profile (see
  `phase-11-optimization-plan.md` P2-1/P2-2) — measure first.
- `--skip-build` re-bundles without recompiling.

## Instrumented profiling recipe

```bash
cd app && RUSTC_BOOTSTRAP=1 \
  COGNIX_CHANNEL_CONFIG_DIR=../../channel-configs \
  cargo rustc --lib --profile release-lto-debug_assertions \
  --target x86_64-apple-darwin --features "<bundle features>" -- \
  -Ztime-passes -Ztime-llvm-passes
```

(`RUSTC_BOOTSTRAP=1` enables `-Z` flags on the pinned stable toolchain —
no nightly install needed. `COGNIX_CHANNEL_CONFIG_DIR` is required by
`app/build.rs`.)
