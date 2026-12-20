#!/bin/bash
# Brings up heimdall with its database and its wallet (deployment/docker-compose.yaml), and waits
# until it answers. Builds the image from this code, or uses HEIMDALL_IMAGE if it is set.
# Usage: scripts/run/run.sh [--down]
set -e

COMPOSE_FILE="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../deployment" && pwd)/docker-compose.yaml"

case "${1:-}" in
    "") ;;
    --down|-d) exec docker compose -f "$COMPOSE_FILE" down ;;
    *) echo "Usage: $0 [--down]" >&2; exit 2 ;;
esac

BUILD=--build
[ -n "${HEIMDALL_IMAGE:-}" ] && BUILD=

echo -e "\033[0;36mStarting heimdall...\033[0m"
if docker compose -f "$COMPOSE_FILE" up -d $BUILD --wait; then
    echo -e "\033[0;32mheimdall is ready: http://localhost:1500/admin/\033[0m"
else
    docker compose -f "$COMPOSE_FILE" logs --tail 20 || true
    echo -e "\033[0;31mheimdall did not start: see the messages above\033[0m"
    exit 1
fi
