# Cloud Development

Cognix supports a cloud-first development workflow built around GitHub Codespaces
for interactive work and dedicated external GitHub Actions runners for expensive
Linux builds. The existing CI workflow remains responsible for the Linux, macOS,
and Windows validation matrix.

## 1. GitHub Codespaces

1. Open the repository on GitHub.
2. Select **Code → Codespaces → Create codespace on master**.
3. Select a large machine (8–16 cores and 32–64 GiB RAM where available).
4. Wait for the Dev Container post-create bootstrap to finish.
5. Run `cargo check` before starting a full workspace build.

The Dev Container installs the Linux prerequisites and uses the repository's
pinned `rust-toolchain.toml`. It also checks out `nrelab/cognix-vendor` beside
the repository because `.cargo/config.toml` references
`../cognix-vendor/vendor`.

Do not replace the repository's `.cargo/config.toml` or
`rust-toolchain.toml` with generic workstation settings.

### Useful interactive commands

```bash
cargo check
cargo build
cargo build --workspace --locked
cargo fmt -- --check
cargo clippy --workspace --all-targets --locked
```

Use the repository's documented presubmit script before opening a pull request.

## 2. External large Linux build worker

Provision a persistent Linux x86_64 VM or autoscaled runner with:

- 16–32 vCPUs and 64–128 GiB RAM for release/LTO workloads.
- At least 150 GiB of fast SSD for source, Cargo caches, and build artifacts.
- Docker is not required for the Rust build job itself.
- Rustup and the pinned Rust toolchain from `rust-toolchain.toml` must be
  available to the runner; the cloud build workflow installs Rustup if
  Cargo is missing but retains the repository-pinned toolchain.
- Git, Git LFS, Corepack, and the system packages installed by
  `script/linux/install_build_deps`.
- A runner registered with the labels `self-hosted`, `linux`, `x64`,
  and `cognix-large`.

Keep the runner group restricted to trusted repository workflows. The cloud
build workflow is manually dispatched and must not be exposed to arbitrary fork
pull requests. Use ephemeral workers for untrusted CI where possible.

Run **Actions → Cognix Cloud Build → Run workflow** and choose the required
profile. The optional test run covers workspace unit tests and doctests; it
excludes integration tests because those require the display, shell, and
credential setup provided by the existing CI workflow. The release-LTO profile
is intentionally opt-in because Cognix's benchmark documentation warns that a
cold LTO build can require 50+ GB per profile directory.

## 3. Linux, macOS, and Windows

The repository's existing `.github/workflows/ci.yml` already defines a Linux,
macOS, and Windows test matrix. Keep that workflow as the cross-platform
compatibility gate. The new cloud-build workflow is a capacity lane for large
Linux builds, not a replacement for the three-platform CI matrix.

For macOS and Windows release validation, use the existing repository release
and CI workflows on appropriately provisioned runners. Do not attempt to
cross-link macOS or Windows binaries from the Linux worker.

## 4. Hybrid Cargo caching

Use two cache layers with distinct responsibilities:

1. Preserve Cargo registry and Git dependency caches across Codespaces sessions
   using the platform's persistent home storage.
2. Keep the external worker's Cargo home and target directory on persistent
   SSD when the worker is long-lived. For autoscaled workers, configure a
   remote sccache backend (for example, an organization-managed S3-compatible
   or GCS bucket) and set the repository variable
   `CARGO_RUSTC_WRAPPER=sccache` only after the runner has sccache installed
   and its backend credentials are configured.

Do not assume that a local sccache directory is a shared cache between
ephemeral machines. Protect cache buckets with least-privilege credentials and
separate cache namespaces by repository, toolchain, target triple, and build
profile. Never put cloud credentials in the Dev Container image or repository.

Rust incremental compilation and sccache solve different problems. Benchmark
both settings on representative builds before enabling sccache globally.

## 5. Resource and build policy

| Workload | Recommended starting point |
| --- | --- |
| Codespaces editing / `cargo check` | 4–8 cores, 16–32 GiB |
| Workspace builds and tests | 8–16 cores, 32–64 GiB |
| Release / release-LTO | 16–32 cores, 64–128 GiB |
| Disk for cold LTO | Keep at least 100–150 GiB free |

Start with a moderate job count rather than using every vCPU. Measure wall
time, peak memory, disk growth, and cache hit rate. Set
`CARGO_BUILD_JOBS` on the runner after benchmarking; avoid concurrent cold
LTO builds on the same volume.

## 6. Security and operations

- Use GitHub OIDC for cloud credentials where the provider supports it.
- Keep deployment and release credentials out of Codespaces secrets unless
  interactive development genuinely needs them.
- Use protected environments and required reviewers for production releases.
- Restrict self-hosted runner groups to trusted repositories and workflows.
- Rebuild the Dev Container when its Dockerfile or bootstrap scripts change.
- Monitor runner disk usage and clean only disposable target directories;
  preserve reusable Cargo registry and Git caches.
