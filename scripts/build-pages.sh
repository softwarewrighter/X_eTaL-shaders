#!/usr/bin/env bash
# Build the live page into pages/ (not tracked; publish-pages.sh
# publishes it): the shaders of examples/live, compiled, in
# web/index.html, with the host, commit and time in its footer.
#   scripts/build-pages.sh
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/common.sh"
cd "$root"
scripts/toolchain.sh --check >/dev/null
rm -rf pages; mkdir pages
build="$(hostname) $(git rev-parse --short HEAD) $(date +%Y-%m-%dT%H:%M:%S%z)"
cargo run -q -p shader-live -- examples/live/Live.xtl web/index.html pages/index.html "$build"
cp images/xetal-logo-violet.png images/ball.png pages/
touch pages/.nojekyll
