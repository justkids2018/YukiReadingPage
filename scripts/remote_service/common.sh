#!/bin/bash

set -euo pipefail

PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
PROFILE_FILE="${1:-$PROJECT_ROOT/scripts/deploy-release/profiles/default.env}"

if [ ! -f "$PROFILE_FILE" ]; then
    echo "Profile not found: $PROFILE_FILE"
    echo "Copy scripts/deploy-release/profiles/example.env to default.env and configure it."
    exit 1
fi

# shellcheck disable=SC1090
source "$PROFILE_FILE"
: "${DEPLOY_SERVER_IP:?DEPLOY_SERVER_IP is required}"
: "${DEPLOY_SSH_USER:?DEPLOY_SSH_USER is required}"
: "${DEPLOY_REMOTE_DIR:?DEPLOY_REMOTE_DIR is required}"
: "${DEPLOY_STACK_NAME:?DEPLOY_STACK_NAME is required}"

REMOTE="${DEPLOY_SSH_USER}@${DEPLOY_SERVER_IP}"
REMOTE_COMPOSE="cd '$DEPLOY_REMOTE_DIR' && docker compose -p '$DEPLOY_STACK_NAME' -f docker-compose.prod.yml --env-file .env"
