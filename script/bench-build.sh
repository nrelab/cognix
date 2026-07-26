#!/usr/bin/env bash
# bench-build.sh — reproducible build-time benchmarks for the cognix workspace.
#
# Measures clean + incremental build times for debug, release, and release-lto
# using ISOLATED target dirs under target/perf-* so developer artifacts and the
# shared cargo cache are never destroyed. Results append to
# target/perf-results/bench-<timestamp>.log and a summary is printed at the end.
#
# Usage:
#   script/bench-build.sh [profile ...]        # default: debug release release-lto
#   BENCH_FEATURES="release_bundle,cocoa_sentry" script/bench-build.sh
#
# Notes:
#   - Profiles must exist in the root Cargo.toml ([profile.*]).
#   - release-lto benchmarks build the `cognix` app package only
#     (--manifest-path app/Cargo.toml) to mirror the bundle pipeline; other
#     profiles build --workspace.
#   - Set CARGO_BUILD_JOBS to override parallelism. Requires ~50+ GB free disk
#     per profile for cold release-lto dirs.

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

PROFILES=("$@")
if [[ ${#PROFILES[@]} -eq 0 ]]; then
    PROFILES=(debug release release-lto)
fi

FEATURES="${BENCH_FEATURES:-}"
RESULTS_DIR="$REPO_ROOT/target/perf-results"
STAMP="$(date +%Y%m%d-%H%M%S)"
LOG="$RESULTS_DIR/bench-$STAMP.log"
mkdir -p "$RESULTS_DIR"

ENV_INFO=$(cat <<EOF
# bench-build $STAMP
rustc: $(rustc --version --verbose | tr '\n' ' ')
cargo: $(cargo --version)
host:  $(rustc -vV | awk '/^host:/{print $2}')
cpu:   $(sysctl -n machdep.cpu.brand_string 2>/dev/null || grep -m1 'model name' /proc/cpuinfo | cut -d: -f2 || echo unknown)
mem:   $(sysctl -n hw.memsize 2>/dev/null || free -g | awk '/Mem:/{print $2" GB"}' || echo unknown)
jobs:  ${CARGO_BUILD_JOBS:-$(sysctl -n hw.ncpu 2>/dev/null || nproc)}
features: ${FEATURES:-<default>}
EOF
)

echo "$ENV_INFO" | tee "$LOG"

run_bench() {
    local label="$1"; shift
    local target_dir="$REPO_ROOT/target/perf-$label"
    local cmd=("$@")
    local start end secs
    echo "=== $label ===" | tee -a "$LOG"
    start=$(date +%s)
    CARGO_TARGET_DIR="$target_dir" "${cmd[@]}" 2>&1 | tee -a "$LOG.build" | tail -5
    end=$(date +%s)
    secs=$((end - start))
    echo "$label wall_time: ${secs}s" | tee -a "$LOG"
    echo >> "$LOG"
}

case "${PROFILES[*]}" in
    *debug*)
        run_bench debug-clean env CARGO_TARGET_DIR="$REPO_ROOT/target/perf-debug" \
            cargo clean --manifest-path Cargo.toml >/dev/null 2>&1 || true
        run_bench debug-build env CARGO_TARGET_DIR="$REPO_ROOT/target/perf-debug" \
            cargo build --workspace
        # incremental: touch one leaf crate file, rebuild
        touch crates/cognix_util/src/lib.rs 2>/dev/null || true
        run_bench debug-incremental env CARGO_TARGET_DIR="$REPO_ROOT/target/perf-debug" \
            cargo build --workspace
        ;;
esac

for profile in "${PROFILES[@]}"; do
    [[ "$profile" == "debug" ]] && continue
    extra=()
    manifest=(--manifest-path app/Cargo.toml)
    if [[ "$profile" == "release-lto" || "$profile" == release* ]]; then
        manifest=(--manifest-path app/Cargo.toml)
    else
        manifest=(--workspace)
    fi
    feat=()
    [[ -n "$FEATURES" ]] && feat=(--features "$FEATURES")
    run_bench "$profile-clean" env CARGO_TARGET_DIR="$REPO_ROOT/target/perf-$profile" \
        cargo clean --manifest-path "${manifest[1]}" >/dev/null 2>&1 || true
    run_bench "$profile-build" env CARGO_TARGET_DIR="$REPO_ROOT/target/perf-$profile" \
        cargo build --profile "$profile" "${manifest[@]}" "${feat[@]}"
    touch app/src/lib.rs 2>/dev/null || true
    run_bench "$profile-incremental" env CARGO_TARGET_DIR="$REPO_ROOT/target/perf-$profile" \
        cargo build --profile "$profile" "${manifest[@]}" "${feat[@]}"
    # artifact size
    bin=$(find "$REPO_ROOT/target/perf-$profile" -maxdepth 3 -type f -perm +111 -name 'cognix*' 2>/dev/null | head -1 || true)
    [[ -n "$bin" ]] && ls -lh "$bin" | awk '{print "artifact_size: " $5}' | tee -a "$LOG"
done

echo "Results: $LOG"
grep -E "wall_time|artifact_size" "$LOG" || true
