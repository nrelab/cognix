# Rust Build Benchmarks

All numbers measured on the audit machine during real packaging runs (not synthetic micro-benchmarks). Runs used different feature sets/profiles, so they are **not** strictly comparable to each other — they establish order-of-magnitude baselines per pipeline stage.

## Environment

- macOS Darwin 22.6.0, Intel Core i5-7500 @ 3.40GHz (4C/4T), 24 GB RAM
- rustc/cargo **1.93.1** (Homebrew `/usr/local/bin`; pinned `rust-toolchain.toml` = 1.100.1 was shadowed — see Decisions)
- Target: `x86_64-apple-darwin`; linker: Apple `ld64`; LTO: `thin`
- `COGNIX_CHANNEL_CONFIG_DIR=/Users/khulnasoft/Desktop/cognix/channel-configs` required for packaging
- `BUNDLE_ARGS="--arch x86_64"` used (universal aarch64 cross-build unavailable under Homebrew rust)

## Baseline Runs

### Dev channel package — `release-lto-debug_assertions`

Command:

```
COGNIX_CHANNEL_CONFIG_DIR=~/Desktop/cognix/channel-configs \
  make package BUNDLE_ARGS="--arch x86_64"
```

| Stage | Wall time | Evidence |
|---|---|---|
| `cargo build` deps+bins (profile `release-lto-debug_assertions`, target `x86_64-apple-darwin`) | 45m08s | cargo output |
| Bundle/app assembly | ~minutes | plist, resources, licenses |
| Settings-schema generation (`cargo run --bin generate_settings_schema`) | **~92m+ (still running when observed; would have recompiled all ~1497 deps)** | hundreds of `Compiling` lines post-binary |
| `hdiutil` DMG | completed | `CognixDev.dmg` = 162 MB |

Artifact sizes: `dev` binary 390 MB; `CognixDev.dmg` 162 MB.

### Stable channel package — `release-lto`

Command:

```
./script/bundle --channel stable --arch x86_64
```

| Stage | Wall time | Evidence |
|---|---|---|
| Dependency graph compile | ~40 min (to reach `cognix` crate) | cargo progress |
| `cognix` lib rustc (single process) | ~63 min | `rustc --crate-name cognix` elapsed |
| `stable` bin rustc (ThinLTO link+codegen) | >70 min — **terminated** before completion | rustc elapsed 01:10:28+ |

Peak rustc RSS observed ~9 GB on the `cognix` lib.

### Dev iteration

| Command | Time |
|---|---|
| `make build` (`cargo build --workspace`, debug) — warm deps | 21m16s |
| `cargo bundle --bin cognix` (dev features, fresh unification) | 168m08s |
| Debug binaries `cognix`/`dev` | ~682–685 MB each |

## Post-Fix Verification (P0-1) — CONFIRMED

Commit `5b394ad` landed the schema-generator fix. Verified by running the exact schema command against the warm `target/x86_64-apple-darwin/release-lto-debug_assertions` dir with the **full dev-channel feature set** (base + `agent_mode_debug,jemalloc_pprof,heap_usage_tracking` + `gui,nld_improvements` — an earlier run with an incomplete feature list recompiled registry deps, confirming feature sets must match exactly):

```
cargo run --profile release-lto-debug_assertions --target x86_64-apple-darwin \
  --manifest-path app/Cargo.toml --bin generate_settings_schema \
  --features release_bundle,cocoa_sentry,extern_plist,agent_mode_debug,jemalloc_pprof,heap_usage_tracking,gui,nld_improvements \
  -- --channel dev /tmp/settings_schema_test.json
```

Result: **19 units compiled, all workspace crates** (invalidated by the rustfmt commit + lockfile churn) — **zero registry-dependency recompiles** out of ~1497 packages. Previously this step recompiled the entire dep graph (~92+ min). Remaining compile time is the `cognix` lib + workspace crates, shared with the main bundle build (not schema-specific overhead).

| Metric | Before | After | Δ |
|---|---|---|---|
| Schema step dep recompiles (warm) | ~all ~1497 packages | 19 units (0 registry) | ~99% fewer units |
| Schema step wall time (warm, unchanged tree) | ~92m+ | seconds–minutes (bin only) | ~95%+ (est.) |

Note: an intervening `style: apply rustfmt` commit invalidated workspace crates, so absolute wall time included a `cognix` lib rebuild — that cost is shared with any build and not attributable to the schema step.

## Methodology Notes

- Timings taken from cargo/rustc elapsed output and shell logs; ±few % noise from concurrent load (the machine was also running other builds during parts of the audit — treat small deltas cautiously).
- "Warm" = same profile+features+target previously built in the same `CARGO_TARGET_DIR`.
- For future A/B profile experiments use isolated dirs:

  ```
  CARGO_TARGET_DIR=target/perf-<label> cargo build --profile <profile> \
      --manifest-path app/Cargo.toml --features <same-as-bundle>
  ```

- `script/bench-build.sh` automates clean/incremental timing for debug, release, and release-lto into `target/perf-results/`.
