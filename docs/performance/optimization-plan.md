# Optimization Plan & Results

Ranked by expected impact / confidence / risk. "Implemented" items are in this
changeset; the rest are documented recommendations.

## Implemented

### O1 — `debug = "line-tables-only"` for `release-lto-debug_assertions` (dev channel)

- **Problem**: B1/B2 — full DWARF roughly doubles release build time.
- **Change**: `Cargo.toml` `[profile.release-lto-debug_assertions]` →
  `debug = "line-tables-only"`.
- **Expected impact**: recovers most of the measured ~145 min A/B delta for
  the dev-channel profile (the default `./script/bundle` path). Estimate,
  bounded by the `debug = 0` measurement; line-tables-only keeps file:line
  info so the win should be close to the nodebug number.
- **Risk**: low-medium. Crash stack traces still symbolicate (dSYM retains
  line tables); local-variable/type info in crash dumps is lost. Dev channel
  only — stable (`release-lto`) unchanged pending Sentry validation.
- **Validation**: `cargo metadata` parses; `cargo check --profile
  release-lto-debug_assertions` passes; measure next `./script/bundle` run
  against the 245-min baseline. Rollback = delete one line.
- **Trade-off**: reduced debug fidelity for dogfood crash reports.

### O2 — `[profile.release.build-override] debug = "line-tables-only"`

- **Problem**: B7 — proc macros and build scripts (~50+ crates) compile full
  DWARF that is never shipped.
- **Change**: new `[profile.release.build-override]` table; inherited by
  `release-lto`, `release-lto-debug_assertions`, `release-wasm`,
  `release-lto-nodebug`.
- **Expected impact**: modest (proc-macro/build-script crates are mid-size);
  strictly positive, zero product risk — host artifacts only.
- **Risk**: low. Line tables kept so build-script panics still trace.
- **Validation**: profile parses; next clean build shows proc-macro crates
  compiling without full debuginfo.

## Recommended (not implemented — need product/CI decisions or large effort)

### R1 — Extend debuginfo reduction to `release-lto` (stable)

Same one-line change on `[profile.release-lto]` (or `[profile.release]`)
after validating Sentry symbolication of a line-tables-only dSYM. Expected:
stable release builds ~4h → ~1.5–2h. **This is the single largest remaining
lever.** Do not ship without crash-report validation.

### R2 — `generate_settings_schema` link cost (audit B1b)

The schema bin links the entire `cognix` lib for `inventory` registrations →
one extra app-scale LTO link per package run. Options: move schema-relevant
`inventory::submit!` calls into a smaller crate, or generate the schema at a
different layer. Medium effort, ~30–60 min saved per package.

### R3 — Dependency dedup (`cargo update` / manifest alignment)

~141 duplicate versions in Cargo.lock. Audit which are semver-compatible
(`darling` ×3, `derive_more` ×2, `clap` ×2, `base64` ×2, `bitflags` ×2,
`hashbrown`/`itertools`/`toml_edit`/`windows-sys` ×4). Each removed dup saves
one crate compile per profile. Requires lockfile-wide review; do NOT hand-edit
Cargo.lock.

### R4 — `cognix` crate decomposition (audit P2-2)

~900k LOC in one crate is the structural bottleneck. Requires
`cargo +nightly build -Z timings` / `cargo llvm-lines` attribution first, then
splitting along stable module boundaries (e.g. terminal view, workspace view).
High risk: feature unification, LTO scope, incremental behavior all change.
Only pursue with dedicated benchmarking.

### R5 — `nld_onnx_model` backend choice audit

`input_classifier` supports `onnx_candle` (current) and `onnx_ort`
(ONNX Runtime). If `ort` is viable it may compile faster/lighter — verify
runtime parity before switching; candle is a large dep tree in every bundle.

### R6 — Linker experiment: `ld64.lld`

Only if, after O1/R1, link time still dominates. Requires LLVM lld install +
end-to-end `script/bundle` validation (codesign/dSYM pipeline). Nightly
`-Zlinker-features=lld` or a `cc` wrapper; fragile on stable.

### R7 — sccache / CI cache

Low ROI: dep crates are cacheable but the dominant `cognix` ThinLTO link is
not. CI already uses per-job Namespace cache volumes. Skip unless dep-graph
size grows further.

## Validation gates (run for any future change)

```
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace            # targeted subset for profile-only changes
# plus the exact packaging command used for the baseline
COGNIX_CHANNEL_CONFIG_DIR=~/Desktop/cognix/channel-configs ./script/bundle --arch x86_64
```

Note: benchmark on the pinned toolchain (rustup 1.100.1). Homebrew rust
(`/usr/local/bin`) shadows rustup proxies and lacks the aarch64 std —
ensure `~/.cargo/bin` precedes `/usr/local/bin` in PATH.
