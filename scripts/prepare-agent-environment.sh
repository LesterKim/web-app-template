#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

# Docker with Compose and Python 3.11+ are host prerequisites.
docker info >/dev/null
docker compose version
python3 -c 'import tomllib'
if ! command -v rustup >/dev/null; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none
  source "$HOME/.cargo/env"
fi
rustup show active-toolchain

node_version=$(cat .nvmrc)
if [[ "$(node --version 2>/dev/null || true)" != "v$node_version" ]]; then
  export NVM_DIR="${NVM_DIR:-$HOME/.nvm}"
  if [[ ! -s "$NVM_DIR/nvm.sh" ]]; then
    git clone --depth 1 --branch v0.40.3 https://github.com/nvm-sh/nvm.git "$NVM_DIR"
  fi
  source "$NVM_DIR/nvm.sh"
  nvm install "$node_version"
  nvm use "$node_version"
fi
docker compose -f infra/docker-compose.yml pull db collector
exec scripts/commit-stage.sh
