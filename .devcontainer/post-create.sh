#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

echo "==> Preparing Cognix cloud workspace"

# Cargo's source replacement points to ../cognix-vendor/vendor. Keep the
# checkout beside the repository; do not rewrite the project's .cargo config.
VENDOR_DIR="$(dirname "$ROOT")/cognix-vendor"
if [[ ! -d "$VENDOR_DIR/.git" ]]; then
  git clone --depth 1 --branch develop \
    https://github.com/nrelab/cognix-vendor.git "$VENDOR_DIR"
else
  echo "Using existing cognix-vendor checkout: $VENDOR_DIR"
fi

git lfs install --local
git lfs pull

# Reuse the repository's Linux dependency/bootstrap logic. Mark this as a
# CI-style install so install_cargo_build_deps does not install the local-only
# Diesel CLI. Internal channel configuration is allowed to fail gracefully.
sudo apt-get update -y
GITHUB_ACTIONS=true ./script/linux/install_build_deps

# The command-signatures JavaScript workspace uses Yarn 4 via Corepack.
sudo corepack enable

rustup component add rustfmt clippy
rustup show
cargo --version
rustc --version

echo "==> Cognix Codespace is ready."
echo "Run: cargo check"
echo "Run: cargo build --workspace --locked"
