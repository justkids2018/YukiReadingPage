#!/bin/bash

set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROFILE="${1:-$SCRIPT_DIR/profiles/default.env}"

"$SCRIPT_DIR/step1-prepare.sh" "$PROFILE"
"$SCRIPT_DIR/step2-deploy.sh" "$PROFILE"
