#!/bin/bash
# Heimdall from its code (config/heimdall.dev.yaml, SQLite in ./data), with its wallet in Docker and
# the console with hot reload. Needs cargo-watch.
# Usage: scripts/run/run-dev.sh
set -e

cd "$(dirname "${BASH_SOURCE[0]}")/../.."

CONFIG=config/heimdall.dev.yaml
export RUST_BACKTRACE=1

echo -e "\033[0;36mStarting the wallet...\033[0m"
docker compose -f deployment/docker-compose.dev.yaml up -d --wait

scripts/run/run-react-dev.sh &
CONSOLE_PID=$!
trap 'kill "$CONSOLE_PID" 2>/dev/null || true' EXIT INT TERM

echo -e "\033[0;36mRunning setup...\033[0m"
cargo run -- setup --env-file "$CONFIG"

echo -e "\033[0;36mStarting heimdall...\033[0m"
cargo watch -w src -w config -w Cargo.toml -x "run -- start --env-file $CONFIG"
