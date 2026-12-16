#!/usr/bin/env bash
# Serve the built live page on this machine only, until stopped.
#   scripts/serve-pages.sh [PORT]    (default 8137)
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/common.sh"
port="${1:-8137}"
[ -f "$root/pages/index.html" ] || die "no pages/: run just pages"
command -v basic-http-server >/dev/null || die "basic-http-server not found (cargo install basic-http-server)"
echo "http://localhost:$port/"
exec basic-http-server -a "127.0.0.1:$port" "$root/pages"
