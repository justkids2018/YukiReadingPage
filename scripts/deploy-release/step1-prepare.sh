#!/bin/bash

set -euo pipefail

PROJECT_ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
SCRIPT_DIR="$PROJECT_ROOT/scripts/deploy-release"
PROFILE_FILE="${1:-$SCRIPT_DIR/profiles/default.env}"
ARTIFACTS_DIR="$SCRIPT_DIR/deploy_files"
ARTIFACT_ID="$(date +%Y%m%d_%H%M%S)"
RELEASE_DIR="$ARTIFACTS_DIR/releases/$ARTIFACT_ID"
LATEST_DIR="$ARTIFACTS_DIR/latest"

if [ ! -f "$PROFILE_FILE" ]; then
    echo "Profile not found: $PROFILE_FILE"
    echo "Copy profiles/example.env to profiles/default.env first."
    exit 1
fi

# shellcheck disable=SC1090
source "$PROFILE_FILE"
: "${DEPLOY_BACKEND_IMAGE:?DEPLOY_BACKEND_IMAGE is required}"

echo "Building frontend assets..."
npm --prefix "$PROJECT_ROOT/yuki-web" run build
npm --prefix "$PROJECT_ROOT/yuki-admin" run build

mkdir -p "$RELEASE_DIR/yuki-web" "$RELEASE_DIR/yuki-admin" "$RELEASE_DIR/nginx" "$LATEST_DIR"
cp -R "$PROJECT_ROOT/yuki-web/dist" "$RELEASE_DIR/yuki-web/"
cp -R "$PROJECT_ROOT/yuki-admin/dist" "$RELEASE_DIR/yuki-admin/"
cp -R "$PROJECT_ROOT/nginx/." "$RELEASE_DIR/nginx/"
cp "$PROJECT_ROOT/docker-compose.prod.yml" "$RELEASE_DIR/"
cp "$PROFILE_FILE" "$RELEASE_DIR/.env"
cat >"$RELEASE_DIR/deploy-manifest.txt" <<EOF
artifact_id=$ARTIFACT_ID
generated_at=$(date '+%Y-%m-%d %H:%M:%S %z')
backend_image=$DEPLOY_BACKEND_IMAGE
git_commit=$(git -C "$PROJECT_ROOT" rev-parse --verify HEAD 2>/dev/null || echo unavailable)
EOF

rm -rf "$LATEST_DIR"
mkdir -p "$LATEST_DIR"
cp -R "$RELEASE_DIR/." "$LATEST_DIR/"
echo "Prepared: $LATEST_DIR"
echo "Next: ./scripts/deploy-release/step2-deploy.sh $PROFILE_FILE"
