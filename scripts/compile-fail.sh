#!/usr/bin/env bash
# What xetal-shader check says of each file of tests/compile-fail, with
# the parameters its "## params:" note gives, and its exit code.
#   scripts/compile-fail.sh
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/common.sh"
cd "$root"
XETAL_PATH="$(scripts/libpath.sh)"; export XETAL_PATH
for f in tests/compile-fail/*.xtl; do
  params="$(sed -n 's/^## params: //p' "$f" | head -1)"
  function="$(sed -n 's/^l:\([^ ]*\) :=.*/\1/p' "$f" | head -1)"
  code=0
  target/debug/xetal-shader check "$f" --function "$function" --params "$params" 2>&1 || code=$?
  [ "$code" = 1 ] || echo "FAIL: $f: exit $code, not 1"
done
