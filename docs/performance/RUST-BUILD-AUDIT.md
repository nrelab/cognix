# Rust Build Audit

Date: 2025-XX (audit performed on branch with uncommitted fixes; see Changed Files)

## Environment

| Item | Value |
|---|---|
| OS | macOS Darwin 22.6.0 (Intel Mac) |
| CPU | Intel Core i5-7500 @ 3.40GHz (4 cores / 4 threads) |
| RAM | 24 GB |
| rustc | 1.93.1 (Homebrew `/usr/local/bin`, **not** the pinned toolchain) |
| cargo | 1.93.1 |
| Target | x86_64-apple-darwin (single-arch; universal cross-build to aarch64 fails — see Decisions) |
| Linker | Apple `ld` (ld64) via rustc default |
| LTO | `lto = "thin"` (thin-LTO) |

**Toolchain caveat:** `rust-toolchain.toml` pins 1.100.1, but Homebrew Rust 1.93.1 at `/usr/local/bin` shadows the rustup proxies on this machine. All measurements below were taken with rustc 1.93.1 unless noted. This also caused the aarch64 half of universal `script/bundle` to fail (`can't find crate for core` — no aarch64 std in the Homebrew install). Fix PATH ordering or remove the Homebrew toolchain for reproducible builds.

## Repository Shape

- Workspace: root `Cargo.toml` with ~60 `crates/*` members + the `app` package; `default-members` excludes `serve-wasm` and `integration`.
- Application package: `app/` (crate name `cognix`), ~193 direct dependencies, ~900k LOC.
- Largest source files: `app/src/terminal/view.rs` (~26.6k lines), `app/src/workspace/view.rs` (~23k lines).
- `Cargo.lock`: ~1497 packages, ~141 duplicate crate names (e.g. `hashbrown` ×4, `itertools` ×4, `toml_edit` ×4, `windows-sys` ×4).
- Vendored deps: `.cargo/config.toml` replaces crates-io and several git deps with `../cognix-vendor/vendor`; `warpdotdev/workflows` intentionally not vendored.
- Profiles (root `Cargo.toml`): `release` (inherits with `debug = true`), `release-lto` (`lto = "thin"`), aliases `rlto`, `rltoda`, `release-lto-debug_assertions`, `release-wasm`.
- `app` crate has ~277 features; bundle builds use e.g. `release_bundle,cocoa_sentry,extern_plist` (+ `gui,nld_improvements` on dev/preview channels).
- Packaging: `make package` → `script/bundle` → per-OS `script/{macos,linux,windows}/bundle`. Dev channel uses profile `release-lto-debug_assertions`; stable uses `release-lto`.

## Measured Baselines (this machine)

| Metric | Value | Notes |
|---|---|---|
| Clean debug build (`make build` after `cargo clean`) | ~30+ min first attempt (interrupted at 338 crates), then 21m16s warm | incremental dev loop is fast once deps warm |
| `cargo bundle --bin cognix` (dev, fresh feature set) | **168m08s** | full dependency recompile under a different feature unification than `cargo build --workspace` |
| `make package` dev channel (`release-lto-debug_assertions`) | cargo build 45m08s + **schema-gen dep rebuild ~92m+** | schema step recompiled the entire dep graph — **fixed, see below** |
| `make package` stable channel (`release-lto`) | deps ~40min, `cognix` lib rustc ~63min, `stable` bin ThinLTO link >70min (terminated) | single rustc process dominated end-to-end |
| Final binary sizes | debug `cognix`/`dev` ≈ 682–685 MB; `release-lto-debug_assertions` `dev` = 390 MB; `CognixDev.dmg` = 162 MB | DWARF is embedded (`debug = true` in release profile) |
| Peak memory | rustc on `cognix` lib ~9 GB RSS during codegen; link phases several GB | watch on 16 GB machines / CI |
| Compiled crates (package dep graph) | ~1497 packages in lockfile | see dependency findings |

## Bottlenecks (ranked by measured impact)

### B1 — Settings-schema generator rebuilt the entire dependency graph (P0, FIXED)

`script/prepare_bundled_resources` ran:

```
cargo run --profile $CARGO_PROFILE --manifest-path $REPO_ROOT/Cargo.toml \
    --bin generate_settings_schema -- $SCHEMA_OUTPUT
```

The **virtual workspace root manifest** has no `[package]`; resolving `--bin generate_settings_schema` through it produced a *different* feature unification / package selection than the bundle build, and no `--features`/`--target` were passed. Result: every dependency was recompiled under `release-lto(-debug_assertions)` — observed as hundreds of `Compiling` lines for ~92+ minutes *after* the main binary had already finished. On a clean package this roughly **doubled total wall time**.

**Fix applied:** `prepare_bundled_resources` now accepts `[channel] [cargo_profile] [features] [target]`; the schema command uses `--manifest-path app/Cargo.toml`, `--bin generate_settings_schema`, and passes `--profile`, `--target`, `--features` through. `script/macos/bundle` and `script/linux/bundle` pass `"$FEATURES" "$DEFAULT_TARGET"`/`"$FEATURES"`; `script/windows/bundle.ps1` + `prepare_bundled_resources.ps1` gained `-Features`/`-Target`. The schema generator now shares the exact unit graph of the bundle build → deps are reused, only the tiny bin + lib metadata compile.

### B1b — Schema generator pays a full-app ThinLTO link (remaining cost after P0-1)

`app/src/bin/generate_settings_schema.rs` deliberately links the entire `cognix` lib (`ensure_settings_linked()` black-boxes `cognix::settings::RESTORE_SESSION` so `inventory::submit!` registrations across the app are included). Verified 2025-12-08: after deps are reused, the schema **bin's own rustc/link step took ~30 min** under `release-lto-debug_assertions` — essentially a second app-binary LTO link per package run. Options (P2, not implemented): move schema-relevant `inventory` submissions into a smaller crate the bin can link cheaply, or accept the cost since dep reuse already removed the dominant ~92 min. Note the link cost exists for EVERY channel bin anyway; schema adds one extra link per `make package`.

### B2 — `debug = true` in release profiles → full DWARF for ~1497 crates

`release` (and therefore `release-lto*`) sets `debug = true`, i.e. `debuginfo = 2` for **every** dependency. This inflates compile time, LLVM bitcode size, ThinLTO input, link time, and final binary (390 MB `dev` binary vs. a stripped/limited-debuginfo build that would be far smaller). Crash symbolication presumably relies on the `.dSYM` produced during bundling.

Candidates (need benchmark, see Plan): `debug = "line-tables-only"`, `split-debuginfo = "packed"` + dsymutil, or `debug = 0` for deps only (Cargo does not support per-dep debug; the profile-wide flag is the lever).

### B3 — The `cognix` app crate is a single ~900k-LOC compilation unit

`app` lib compile alone: ~45 min (`release-lto-debug_assertions`) to ~63 min (`release-lto`) of a single rustc process; each channel binary then pays a full ThinLTO link (>70 min observed for `stable` before termination). ~277 features make feature permutations expensive to reason about. Splitting the crate is high-risk/high-effort; deferred to P2/P3 pending measurement of which modules dominate via `-Z timings`/`cargo llvm-lines`.

### B4 — Feature-unification fragmentation across entry points

`cargo build --workspace`, `cargo bundle --bin cognix`, `make package`, and the schema generator each resolve different feature sets, so the same `target/` dir holds multiple full copies of the dep graph (observed: 168-min `cargo bundle` after a completed `make build`, plus the 92-min schema rebuild). The B1 fix removes the worst offender; remaining fragmentation is inherent to per-channel feature sets — document expected behavior and prefer `cargo build --workspace` + `make bundle` on the same feature set where possible.

### B5 — 141 duplicated dependency versions

`Cargo.lock` contains many duplicate major/minor versions (`hashbrown` ×4, `itertools` ×4, `toml_edit` ×4, `windows-sys` ×4, …). Each duplicate is compiled separately per feature set. `cargo update` dedup review + `cargo tree -d` triage is a P2 item; windows-only crates don't compile on macOS but still lengthen resolution.

### B6 — Environment/toolchain drift

Homebrew Rust shadows the pinned toolchain (see Environment). Any CI/dev machine without the same shadowing gets different rustc → different fingerprints → full rebuilds when switching. Also `git-fetch-with-cli = true` + vendored sources are fine, but `warpdotdev/workflows` git dep bypasses vendoring.

## Dependency Highlights

- `app` direct deps: 193; only 11 optional — most of the graph is unconditional.
- Heavy ML/NLP stack (`candle`, `candle-onnx`, `tokenizers`) is pulled via `nld_onnx_model` → `nld_improvements`. **Resolved (P2-3):** `nld_improvements` is *not* in `default` features; `script/macos/bundle` adds it for `ARTIFACT == app` (all GUI bundles incl. stable), while CLI/`standalone` artifacts exclude it. Gating is already correct — candle deps are intentionally in GUI app bundles. No change recommended unless product decides stable shouldn't ship NLD improvements.
- `cargo tree -d`/feature-edge analysis pending a lock-free window; the audit period overlapped heavy builds.

## Environment Notes (resolved)

- **Zip bump reverted:** a transient `zip` 2→9 bump broke vendored resolution; commit `5d8b1aa` reverted to `zip = "2.1"` matching the vendor snapshot. `cargo metadata --locked` resolves cleanly again.
- **Vendor-sync network stall (workaround found):** `cognix-vendor` runs cargo with cwd = `cognix-vendor/`, so `cognix/.cargo/config.toml` is NOT loaded → no source replacement AND no `git-fetch-with-cli`; cargo's libgit2 stalls on github fetches (>10 min at 0% CPU). Workaround that worked: `CARGO_NET_GIT_FETCH_WITH_CLI=true CARGO_HTTP_MULTIPLEXING=false` plus `GIT_CONFIG_*` `url.<local-path>.insteadOf` rewrites pointing nrelab git deps at the sibling local clones (with `uploadpack.allowAnySHA1InWant=true` set in those clones). **Recommendation:** document this or have cognix-vendor pass `--config net.git-fetch-with-cli=true`.

## What's NOT the bottleneck (checked)

- Build scripts: no pathological `rerun-if-changed` misuse found in the crates inspected; `app/build.rs` runs `cognix-channel-config` per channel and requires `COGNIX_CHANNEL_CONFIG_DIR` (documented env requirement, fails fast).
- Procedural macros: `asset_macro` and friends are small; no evidence of heavy macro expansion dominating.
- Linker: Apple `ld64` handled the ThinLTO link; the >70 min link is dominated by LTO/codegen input size (B2/B3), not the linker itself. `ld64.lld`/mold are Linux-oriented; on macOS the viable experiment is `-Zlinker-features=lld` (nightly) — P3.
- `panic`, `overflow-checks`, `codegen-units`: release-lto inherits sane defaults; `codegen-units` default (16) is reasonable for parallelism — `codegen-units = 1` would likely *increase* wall time on 4 cores.

## Changed Files (implemented fixes)

- `crates/prevent_sleep/Cargo.toml` — added `log.workspace = true` to macOS deps (fixes E0433 on macOS).
- `script/prepare_bundled_resources` — new optional args `[channel] [cargo_profile] [features] [target]`; schema-gen uses `app/Cargo.toml` + feature/target/profile pass-through.
- `script/macos/bundle` — passes `"$FEATURES" "$DEFAULT_TARGET"` to prepare_bundled_resources (2 call sites).
- `script/linux/bundle` — passes `"$FEATURES"`.
- `script/windows/prepare_bundled_resources.ps1` — added `-Features`, `-Target` params; manifest switched to `app\Cargo.toml`.
- `script/windows/bundle.ps1` — passes `-Features "$FEATURES" -Target "$PLATFORM_TARGET"`.
