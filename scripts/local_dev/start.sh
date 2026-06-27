#!/bin/bash

set -euo pipefail

PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
COMPOSE_FILE="$PROJECT_ROOT/docker-compose.local.yml"
SERVER_DIR="$PROJECT_ROOT/yuki-server"
WEB_DIR="$PROJECT_ROOT/yuki-web"
ADMIN_DIR="$PROJECT_ROOT/yuki-admin"
LOG_DIR="${TMPDIR:-/tmp}/yuki-reading"
PID_DIR="$LOG_DIR/pids"

mkdir -p "$LOG_DIR" "$PID_DIR"

show_header() {
    echo "Yuki Reading local start"
    echo "Project: $PROJECT_ROOT"
    echo
}

ensure_command() {
    if ! command -v "$1" >/dev/null 2>&1; then
        echo "Missing command: $1"
        exit 1
    fi
}

ensure_env_file() {
    if [ ! -f "$SERVER_DIR/.env" ]; then
        echo "Missing $SERVER_DIR/.env"
        echo "Create it from yuki-server/.env.example before starting the backend."
        exit 1
    fi
}

port_is_listening() {
    lsof -Pi :"$1" -sTCP:LISTEN -t >/dev/null 2>&1
}

start_process() {
    local name="$1"
    local directory="$2"
    local port="$3"
    shift 3

    if port_is_listening "$port"; then
        echo "$name is already listening on port $port."
        return
    fi

    echo "Starting $name..."
    (
        cd "$directory"
        nohup "$@" >"$LOG_DIR/$name.log" 2>&1 &
        echo $! >"$PID_DIR/$name.pid"
    )

    for _ in {1..30}; do
        if port_is_listening "$port"; then
            echo "$name started on port $port."
            return
        fi
        sleep 1
    done

    echo "$name did not become ready. Check $LOG_DIR/$name.log"
    return 1
}

start_postgres() {
    echo "Starting PostgreSQL with docker compose..."
    docker compose -f "$COMPOSE_FILE" up -d postgres
}

print_next_steps() {
    cat <<EOF
All local services have been started.

  backend: $LOG_DIR/server.log
  web:     $LOG_DIR/web.log
  admin:   $LOG_DIR/admin.log
EOF
}

show_header
ensure_command docker
ensure_command cargo
ensure_command npm
ensure_env_file
start_postgres
start_process server "$SERVER_DIR" 8081 cargo run
start_process web "$WEB_DIR" 5173 npm run dev
start_process admin "$ADMIN_DIR" 5174 npm run dev
print_next_steps
