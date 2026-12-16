#!/usr/bin/env bash
# The library template and the test scripts, checked together: in a
# scratch root (links to this repository's scripts, templates, pins and
# work/), make a library from the template, then run its baselines, its
# layout check and its doc examples.
#   scripts/selftest.sh
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/common.sh"
"$root/scripts/toolchain.sh" >/dev/null
t="$(mktemp -d)"; trap 'rm -rf "$t"' EXIT
for f in scripts templates work target XETAL_COMMIT GPU_COMMIT GRAPHICS_COMMIT LIBRARIES_COMMIT; do ln -s "$root/$f" "$t/$f"; done
(
  cd "$t"
  scripts/new-lib.sh Sample sa: "a sample library" >/dev/null
  scripts/libs.sh check
  scripts/test-libs.sh >/dev/null
  scripts/doc-test.sh >/dev/null
  grep -q '^ok$' libs/Sample/tests/basics.out || { echo "selftest: the library's check did not pass" >&2; exit 1; }
) || die "FAIL"
echo "selftest: ok (a library from the template)"
