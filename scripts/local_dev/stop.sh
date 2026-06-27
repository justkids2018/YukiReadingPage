#!/bin/bash

set -euo pipefail

PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
COMPOSE_FILE="$PROJECT_ROOT/docker-compose.local.yml"
LOG_DIR="${TMPDIR:-/tmp}/yuki-reading"
PID_DIR="$LOG_DIR/pids"

stop_process() {
    local name="$1"
    local pid_file="$PID_DIR/$name.pid"

    if [ ! -f "$pid_file" ]; then
        echo "$name: no managed PID file; skipping."
        return
    fi

    local pid
    pid="$(cat "$pid_file")"
    if kill -0 "$pid" 2>/dev/null; then
        kill "$pid"
        echo "$name stopped (PID $pid)."
    else
        echo "$name is not running."
    fi
    rm -f "$pid_file"
}

stop_process server
stop_process web
stop_process admin
echo "Stopping local PostgreSQL container..."
docker compose -f "$COMPOSE_FILE" stop
echo "Done."
