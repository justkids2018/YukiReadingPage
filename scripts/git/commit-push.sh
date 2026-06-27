#!/bin/bash

set -euo pipefail

PROJECT_ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$PROJECT_ROOT"

usage() {
    echo "Usage: $0 [-p|--push] <commit message> -- <file> [file ...]"
    echo "Example: $0 --push 'feat: add deploy scripts' -- scripts docs README.md"
}

PUSH=false
if [ "${1:-}" = "-p" ] || [ "${1:-}" = "--push" ]; then
    PUSH=true
    shift
fi

MESSAGE="${1:-}"
[ -n "$MESSAGE" ] || { usage; exit 1; }
shift
[ "${1:-}" = "--" ] || { usage; exit 1; }
shift
[ "$#" -gt 0 ] || { usage; exit 1; }

BRANCH="$(git branch --show-current)"
[ -n "$BRANCH" ] || { echo "Detached HEAD; refusing to commit."; exit 1; }

git add -- "$@"
if git diff --cached --quiet; then
    echo "No staged changes in the selected paths."
    exit 1
fi

git diff --cached --check
git status --short
git commit -m "$MESSAGE"

if [ "$PUSH" = true ]; then
    git remote get-url origin >/dev/null
    git push -u origin "$BRANCH"
fi
