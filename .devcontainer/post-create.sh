#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

echo "==> Preparing Cognix development workspace"

# Cargo source replacement points to ../cognix-vendor/vendor.
# Keep the checkout beside the repository; do not rewrite .cargo/config.toml.
VENDOR_DIR="$(dirname "$ROOT")/cognix-vendor"
if [[ -d "$VENDOR_DIR/.git" ]]; then
  echo "Using existing cognix-vendor checkout: $VENDOR_DIR"
elif [[ -e "$VENDOR_DIR" ]]; then
  echo "error: $VENDOR_DIR exists but is not a git checkout" >&2
  exit 1
else
  git clone --depth 1 --branch develop \
    https://github.com/nrelab/cognix-vendor.git "$VENDOR_DIR"
fi

git lfs install --local
git lfs pull || echo "warning: git lfs pull failed; continuing" >&2

# Reuse repository Linux bootstrap. GITHUB_ACTIONS=true avoids local-only
# Diesel CLI install; install_channel_config is best-effort in script/run.
GITHUB_ACTIONS=true ./script/linux/install_build_deps

rustup component add rustfmt clippy
rustup show
cargo --version
rustc --version

echo "==> Cognix workspace is ready."
echo "Run: cargo check"
echo "Run: cargo build --workspace --locked"
