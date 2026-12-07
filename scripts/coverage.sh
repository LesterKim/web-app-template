#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p artifacts
# Branch instrumentation is currently a nightly rustc option.
cargo +nightly-2026-08-21 llvm-cov --locked --workspace --branch --json \
  --summary-only --output-path artifacts/coverage.json
python3 scripts/check-metrics.py coverage artifacts/coverage.json "$@"
