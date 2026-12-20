#!/bin/bash
# Heimdall from its code (config/heimdall.dev.yaml, SQLite in ./data), with its wallet in Docker. The
# console is the one in react/dist (compile.sh); --react also starts Vite on :5176, with hot reload.
# Needs cargo-watch.
# Usage: scripts/run/run-dev.sh [--react]
set -e

cd "$(dirname "${BASH_SOURCE[0]}")/../.."

CONFIG=config/heimdall.dev.yaml
COMPOSE_FILE=deployment/docker-compose.dev.yaml
export RUST_BACKTRACE=1

case "${1:-}" in
    ""|--react) ;;
    *) echo "Usage: $0 [--react]" >&2; exit 2 ;;
esac

echo -e "\033[0;36mStarting the wallet...\033[0m"
if ! docker compose -f "$COMPOSE_FILE" up -d --wait; then
    docker compose -f "$COMPOSE_FILE" logs --tail 20 || true
    echo -e "\033[0;31mThe wallet did not start (is Docker running?)\033[0m"
    exit 1
fi

echo -e "\033[0;36mRunning setup...\033[0m"
cargo run -- setup --env-file "$CONFIG"

if [ "${1:-}" = --react ]; then
    scripts/run/run-react-dev.sh &
    CONSOLE_PID=$!
    trap 'kill "$CONSOLE_PID" 2>/dev/null || true' EXIT INT TERM
fi

echo -e "\033[0;36mStarting heimdall: http://localhost:1500/admin/\033[0m"
cargo watch -w src -w config -w Cargo.toml -x "run -- start --env-file $CONFIG"
