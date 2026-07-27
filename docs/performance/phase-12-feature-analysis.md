# Phase 12C — Channel/Feature Isolation Analysis

Goal: find subsystems compiled into every bundle that some channel
binary doesn't need. Evidence: `app/Cargo.toml` features,
`script/macos/bundle` feature assembly, dep usage in `app/src/`.

## Feature assembly per artifact (`script/macos/bundle`)

| Channel/artifact | Extra features beyond `release_bundle,cocoa_sentry,extern_plist` |
|---|---|
| dev app | `agent_mode_debug, jemalloc_pprof, heap_usage_tracking, gui, nld_improvements` |
| local app | `agent_mode_debug, gui, nld_improvements` |
| preview app | `preview_channel, jemalloc_pprof, heap_usage_tracking, gui, nld_improvements` |
| stable app | `gui, nld_improvements` (+ channel defaults) |
| **cli artifact (any channel)** | channel features (e.g. `preview_channel`, `agent_mode_debug`) **+ `standalone`** — `gui`/`nld_improvements` are app-only and not added for cli |

So the ML stack (`nld_improvements → nld_onnx_model →
input_classifier/onnx_candle → candle-core/nn/onnx + tokenizers`) is
already excluded from `--artifact cli` builds. All *app* channels get it.

## Candidate subsystems

### 1. tantivy (~106 MB rlib + columnar/tokenizer deps)

- `tantivy = "0.26.0"` unconditional dep (`app/Cargo.toml:311`).
- Used by `src/search/searcher.rs` + `src/search/command_search/**`
  data sources — this is the **live improved-palette-search path**.
- `use_tantivy_search` feature only gates the `FeatureFlag` enum entry
  (`src/lib.rs:2456`) and is force-enabled at runtime when
  `ImprovedPaletteSearch::improved_search_enabled(ctx)`
  (`src/lib.rs:948`). The dep itself is compiled regardless.
- **Verdict: cannot remove per-channel without removing the improved
  search feature.** Making it a real cargo feature enabled on all app
  channels = zero compile win. Only win would be if `cli/standalone`
  artifact could drop palette search — needs product confirmation that
  CLI has no command palette. *Low priority, product-gated.*

### 2. AWS SDK stack (~20+ crates: aws-config, sdk-sts, sdk-sso,
   sdk-ssooidc, sdk-signin, smithy-runtime×2, aws-lc-sys, …)

- Sole consumer: `src/ai/aws_credentials.rs` (Bedrock/STS credential
  chain), `pub mod` unconditional in `src/ai/mod.rs:17`.
- 74 references to `aws_credentials`/`AwsCredentials` across `app/src` —
  deeply wired into AI provider auth.
- **Verdict: needed by every channel that ships Bedrock support —
  i.e., all of them.** Feature-gating would remove product
  functionality. *Reject as compile optimization.*

### 3. candle + tokenizers (~130 MB candle rlibs + 45 MB tokenizers)

- Chain: `nld_improvements` (app artifact, all app channels) →
  `nld_onnx_model` → `input_classifier/onnx_candle` →
  `candle-core 0.9.2`, `candle-nn`, `candle-onnx`, `tokenizers 0.21.4`.
- `input_classifier` has **alternative backends already implemented**:
  `onnx_ort` (ort/ONNX Runtime) and `fasttext`, plus `HeuristicClassifier`
  fallback (`app/src/input_classifier.rs`). App currently enables only
  the candle path; `nld_fasttext_model` exists but is not in
  `nld_improvements`.
- **Verdict: real candidate but a product/runtime decision.** Switching
  `onnx_candle`→`onnx_ort` or `fasttext` changes NLD model runtime
  behavior (accuracy, latency, binary size). Quantify compile delta
  first (E5 build), then escalate to product. *Medium priority.*

### 4. arborium grammars (~30 tree-sitter C grammars)

- Always-on syntax highlighting dep; no feature gate exists.
- Per-grammar crates are small; aggregate cost is real but each is
  cheap. *Low priority.*

### 5. Duplicate dep versions (65 duplicated crate names / 141
   duplicated version-entries — two counting methods, keep labeled)

- Compilation cost ∝ unique crate compilations; duplicates mean the
  same crate compiles 2-3×. But upgrading/dedup risks breakage.
- *Deferred:* only pursue where `cargo tree -i` shows a cheap
  version-alignment path. Not a Phase-12 quick win.

## Conclusion

**No free feature-isolation wins exist for app channels** — the heavy
deps (tantivy, AWS, candle) all back shipped features in every app
channel. The honest levers remain:

1. LLVM/codegen configuration (E1–E4) — pure build-time, zero product
   risk if runtime benchmarks pass.
2. Dep debuginfo override (E3) — trades dep-frame line info for
   compile time; Sentry impact assessable.
3. Product-gated backend swaps (candle→ort/fasttext) — needs owner
   sign-off; prepare the compile-delta measurement.
