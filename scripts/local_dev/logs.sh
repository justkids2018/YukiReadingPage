#!/bin/bash

set -euo pipefail

PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
COMPOSE_FILE="$PROJECT_ROOT/docker-compose.local.yml"
LOG_DIR="${TMPDIR:-/tmp}/yuki-reading"

show_usage() {
    cat <<EOF
Usage: $0 [postgres|backend|web|admin]

postgres  Show docker compose logs for PostgreSQL
backend   Show $LOG_DIR/server.log
web       Show $LOG_DIR/web.log
admin     Show $LOG_DIR/admin.log
EOF
}

tail_file() {
    local file="$1"
    if [ ! -f "$file" ]; then
        echo "Log file not found: $file"
        exit 1
    fi
    tail -f "$file"
}

case "${1:-all}" in
    all)
        files=()
        for name in server web admin; do
            [ -f "$LOG_DIR/$name.log" ] && files+=("$LOG_DIR/$name.log")
        done
        if [ "${#files[@]}" -eq 0 ]; then
            echo "No application logs found in $LOG_DIR"
            exit 1
        fi
        tail -f "${files[@]}"
        ;;
    postgres)
        docker compose -f "$COMPOSE_FILE" logs -f postgres
        ;;
    backend|server)
        tail_file "$LOG_DIR/server.log"
        ;;
    web)
        tail_file "$LOG_DIR/web.log"
        ;;
    admin)
        tail_file "$LOG_DIR/admin.log"
        ;;
    -h|--help|help)
        show_usage
        ;;
    *)
        show_usage
        exit 1
        ;;
esac
