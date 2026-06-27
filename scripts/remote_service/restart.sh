#!/bin/bash

set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROFILE="${1:-}"
SERVICE="${2:-}"
# shellcheck source=scripts/remote_service/common.sh
source "$SCRIPT_DIR/common.sh" "$PROFILE"

case "$SERVICE" in
    postgres|server|nginx) ;;
    *) echo "Usage: $0 [profile] <postgres|server|nginx>"; exit 1 ;;
esac

ssh "$REMOTE" "$REMOTE_COMPOSE restart '$SERVICE' && $REMOTE_COMPOSE ps '$SERVICE'"
