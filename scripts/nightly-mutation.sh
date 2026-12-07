#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p artifacts
# Exit 2 means a mutant survived. Measure those survivors against the ratchet.
result=0
cargo mutants --package greeting_entities --package greeting_boundaries --package list_greetings \
  --test-package list_greetings --test-package acceptance \
  --cargo-arg=--locked --output artifacts || result=$?
if [[ $result != 0 && $result != 2 ]]; then exit "$result"; fi
python3 scripts/check-metrics.py mutation artifacts/mutants.out/outcomes.json "$@"
