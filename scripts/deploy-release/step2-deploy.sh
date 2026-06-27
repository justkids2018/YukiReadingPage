#!/bin/bash

set -euo pipefail

PROJECT_ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
SCRIPT_DIR="$PROJECT_ROOT/scripts/deploy-release"
PROFILE_FILE="${1:-$SCRIPT_DIR/profiles/default.env}"
LATEST_DIR="$SCRIPT_DIR/deploy_files/latest"

if [ ! -f "$PROFILE_FILE" ] || [ ! -f "$LATEST_DIR/deploy-manifest.txt" ]; then
    echo "Missing profile or Step 1 artifact. Run step1-prepare.sh first."
    exit 1
fi

# shellcheck disable=SC1090
source "$PROFILE_FILE"
: "${DEPLOY_SERVER_IP:?DEPLOY_SERVER_IP is required}"
: "${DEPLOY_SSH_USER:?DEPLOY_SSH_USER is required}"
: "${DEPLOY_REMOTE_DIR:?DEPLOY_REMOTE_DIR is required}"
: "${DEPLOY_STACK_NAME:?DEPLOY_STACK_NAME is required}"

REMOTE="${DEPLOY_SSH_USER}@${DEPLOY_SERVER_IP}"
ssh -o ConnectTimeout=8 "$REMOTE" "mkdir -p '$DEPLOY_REMOTE_DIR'"
rsync -az "$LATEST_DIR/" "$REMOTE:$DEPLOY_REMOTE_DIR/"
ssh "$REMOTE" "cd '$DEPLOY_REMOTE_DIR' && docker compose -p '$DEPLOY_STACK_NAME' -f docker-compose.prod.yml --env-file .env pull && docker compose -p '$DEPLOY_STACK_NAME' -f docker-compose.prod.yml --env-file .env up -d && docker compose -p '$DEPLOY_STACK_NAME' -f docker-compose.prod.yml --env-file .env ps"

echo "Deployment completed. No volumes were removed."
