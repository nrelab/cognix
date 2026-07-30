#!/usr/bin/env bash
set -Eeuo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

echo "Cognix development environment"
echo "Rust:   $(rustc --version 2>/dev/null || echo not installed)"
echo "Cargo:  $(cargo --version 2>/dev/null || echo not installed)"
echo "CPU:    $(nproc 2>/dev/null || echo unknown)"
if [[ -r /proc/meminfo ]]; then
  awk '/MemTotal:/ { printf "Memory: %.1f GiB\n", $2 / 1048576 }' /proc/meminfo
fi
if command -v sccache >/dev/null 2>&1; then
  sccache --show-stats || true
fi
