#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings -D clippy::cognitive_complexity -F unsafe_code
python3 -B scripts/test_quality.py
python3 -B scripts/test_development_release.py
python3 scripts/check-repository.py

npm --prefix frameworks_and_drivers/web ci --no-audit --no-fund
npm --prefix frameworks_and_drivers/web run lint
npm --prefix frameworks_and_drivers/web run duplication
npm --prefix frameworks_and_drivers/web run build

mkdir -p artifacts
cargo test --locked --workspace --verbose 2>&1 | tee artifacts/tests.log
if [[ "${1:-}" != "--checks-only" ]]; then
  docker build -f infra/Dockerfile.web -t "${WEB_IMAGE:-web-app-template:local}" .
fi
