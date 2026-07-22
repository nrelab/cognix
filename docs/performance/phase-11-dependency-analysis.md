# Phase 11E — Dependency Graph Analysis

Data: `cargo tree -d` (saved `/tmp/cargo-tree-d.txt`), `Cargo.toml` /
`Cargo.lock` inspection, rlib sizes in
`target/x86_64-apple-darwin/release-lto-debug_assertions/build/*/out/`
(size ≈ compile+LLVM cost proxy), feature flags from the dev-bin rustc
invocation (~277 `--cfg feature=`).

## Duplicate versions

`cargo tree -d`: **65 duplicated crate names / 145 version entries**.
Notable: `thiserror` ×3 (1.0.63, 2.0.17 + impls), `toml` ×3 (0.5.11,
0.8.23, 0.9.6), `toml_edit` ×2, `tokio-rustls` ×2, `h2` ×2 (0.3/0.4),
`hyper` ×2 (0.14/1.x), `rustls`-adjacent crates ×2, `generic-array` ×2,
`unindent` ×2, `unicode-width` ×2, `utf8parse` ×2 (one vendored),
`winnow` ×2. Most are transitive via `aws-sdk-*`, `git2`, `cynic`,
`clap`/`comfy-table`/`inquire` chains — consolidating means upstream
version alignment, not local `cargo update` (risky, low ROI vs the
app-crate bottleneck).

## Heavy always-on dependency chains (ranked by rlib size)

| Dep | rlib size | Gated? | Notes |
|---|---|---|---|
| `cognix` (app lib) | 1.4–2.0 GB | — | the bottleneck itself |
| `cognix_graphql` | 87–128 MB | workspace dep | cynic GraphQL codegen |
| `tantivy` | 66–107 MB | **NO — unconditional dep** | search backend; `use_tantivy_search` is only a runtime FeatureFlag |
| `input_classifier` | 102 MB | feature `nld_improvements`→`onnx_candle` | pulls candle-* + tokenizers |
| `candle-core` (+nn/onnx) | 65–99 MB ea | via `nld_onnx_model` | ML inference stack |
| `aws-smithy-http-client` (+aws-config/sdk-sts/credential-types/types) | ~65 MB+ | **NO — unconditional deps** | BYO-LLM credential loading |
| `objc2-foundation` | 53–63 MB | platform | macOS frameworks |
| `cognixui_core` | 59 MB | workspace | UI core |
| `ai` | 50 MB | workspace | agent logic |
| `cognix-cmdforge` | 53–65 MB | git dep | command forge |
| `git2`/`libgit2-sys` | (C build) | unconditional | repo ops |
| ~36 `arborium-*` grammar crates | many small | unconditional via `crates/languages`,`syntax_tree`,`ai` | syntax highlighting/parsing |

## Feature-gating findings

1. **`nld_improvements` → `nld_onnx_model` → `input_classifier/onnx_candle`**
   pulls `candle-core`, `candle-nn`, `candle-onnx`, `tokenizers`, `prost`.
   It IS feature-gated, but `nld_improvements` is **enabled in the dev
   bundle feature set** — so candle+tokenizers are always compiled for
   dogfood builds. Alternatives exist in-tree: `onnx_ort` (ORT runtime)
   and `fasttext` backends. Candle is the heaviest of the three.
   → Candidate: make the ONNX backend selectable per channel, or drop
   `nld_improvements` from channels that don't need NLD. Requires
   product decision — the feature presumably ships in dev/dogfood.

2. **`tantivy` is a hard dependency** of `cognix` (`tantivy = "0.26.0"`,
   no `optional = true`) used unconditionally in
   `app/src/search/searcher.rs`. `use_tantivy_search` only registers a
   runtime `FeatureFlag`. Gating would need `dep:tantivy` +
   `#[cfg(feature)]` in searcher — medium effort, real code change.
   tantivy+deps is ~100 MB rlib + its transitive tree (regex, stacker,
   etc.).

3. **AWS SDK chain unconditional**: `aws-config` (with
   `credentials-login`), `aws-sdk-sts`, `aws-credential-types`,
   `aws-types` are non-optional deps used only in
   `app/src/ai/aws_credentials.rs` (BYO-LLM credential loading).
   The aws-sdk tree is one of the largest transitive contributors
   (dozens of `aws-*`/`aws-smithy-*` crates in Cargo.lock).
   → Candidate for `optional = true` + feature gate; single consumer
   file makes the cfg surface small. Est. dep-compile saving: several
   minutes of the ~40–60min dep stage.

4. **Arborium**: ~36 grammar crates enabled unconditionally via
   `crates/languages`, `crates/syntax_tree`, `crates/ai`. Each grammar
   is a separate crate → parallel-friendly but adds ~36 compile units
   + their generated parsers. Feature-gating per-language is possible
   in principle but grammars are used pervasively; low ROI.

5. **Procedural macros / build deps**: cynic (GraphQL), serde_derive,
   prost-build chains, arborium build scripts — all host-compiled;
   Phase 10's `build-override` already cut their debuginfo cost.

## Recommendations (feed into 11H ranking)

- P0-ish/P2: make AWS SDK deps optional behind a feature (single
  consumer, mechanical change).
- P2: evaluate `dep:tantivy` gating (needs searcher cfg work).
- P2/product: reconsider always-on `nld_improvements` for channels
  that don't need ONNX NLD; candle stack is ~200+ MB of rlibs.
- P3: dep dedup is low-ROI — dominated by app-crate cost; revisit after
  crate decomposition.
