#!/usr/bin/env bash
# Move one pin (docs/plan.md S12): the full hash of a committed, pushed
# ref of the sibling checkout into its *_COMMIT file, then fetch and
# build. Commit that file on its own, after just gate passes.
#   scripts/pin.sh XETAL|GPU|GRAPHICS|LIBRARIES [REF]    (default origin/main)
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/common.sh"
var="${1:?usage: pin.sh XETAL|GPU|GRAPHICS|LIBRARIES [REF]}"
case "$var" in
  XETAL) name=X_eTaL ;; GPU) name=X_eTaL-gpu ;; GRAPHICS) name=X_eTaL-graphics ;; LIBRARIES) name=X_eTaL-libraries ;;
  *) die "no pin $var (XETAL, GPU, GRAPHICS or LIBRARIES)" ;;
esac
repo="$root/../$name"
[ -d "$repo/.git" ] || die "no checkout $repo"
sha="$(git -C "$repo" rev-parse --verify "${2:-origin/main}^{commit}")"
git -C "$repo" branch -r --contains "$sha" | grep -q . || echo "pin: warning: ${sha:0:7} is on no remote branch; a fresh clone will not find it" >&2
echo "$sha" > "$root/${var}_COMMIT"
"$root/scripts/toolchain.sh" >/dev/null
echo "pinned $name ${sha:0:7}: $(git -C "$repo" log -1 --format=%s "$sha")"
echo "pin: now just gate, then commit ${var}_COMMIT on its own" >&2
