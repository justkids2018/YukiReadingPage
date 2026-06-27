#!/bin/bash

set -euo pipefail

PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
COMPOSE_FILE="$PROJECT_ROOT/docker-compose.local.yml"

port_status() {
    local port="$1"
    local label="$2"
    if lsof -Pi :"$port" -sTCP:LISTEN -t >/dev/null 2>&1; then
        echo "$label: listening on $port"
    else
        echo "$label: not listening on $port"
    fi
}

echo "Yuki Reading local status"
echo
echo "Docker compose services:"
docker compose -f "$COMPOSE_FILE" ps
echo
echo "Ports:"
port_status 5432 "PostgreSQL"
port_status 8081 "Rust API"
port_status 5173 "Learner H5"
port_status 5174 "Admin"
