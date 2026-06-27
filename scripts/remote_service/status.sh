#!/bin/bash

set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=scripts/remote_service/common.sh
source "$SCRIPT_DIR/common.sh" "${1:-}"

ssh "$REMOTE" "$REMOTE_COMPOSE ps"
