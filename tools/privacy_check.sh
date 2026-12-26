#!/usr/bin/env bash
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
if command -v python >/dev/null; then
    exec python tools/privacy.py "$@"
fi
exec python3 tools/privacy.py "$@"
