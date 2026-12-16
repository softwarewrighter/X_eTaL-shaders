#!/usr/bin/env bash
# Check the toolchain: the clones at their pins, and the CLI built from
# X_eTaL's: it answers, reports its commit, and finds a standard library
# (Stats) and one of X_eTaL-libraries (Vector3, which needs Matrix).
#   scripts/check-toolchain.sh
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/common.sh"
xetal="$("$root/scripts/toolchain.sh")"
"$root/scripts/toolchain.sh" --check
short="$(cut -c1-7 "$root/XETAL_COMMIT")"
expect() { [ "$2" = "$3" ] || die "$1 gave '$2', expected '$3'"; }
expect eval "$("$xetal" eval -e "'+ r_/_2 2 3 r_eshape r_ange 6")" "6 15"
"$xetal" --version | grep -q "$short" || die "xetal --version does not report $short"
expect Stats "$("$root/scripts/xt" eval -e '"s:" u_se< "Stats"
s:m_ean 1 2 3 4')" "2.5"
expect Vector3 "$("$root/scripts/xt" eval -e '"v:" u_se< "Vector3"
(1 3 r_eshape 1.0 2.0 3.0) v:d_ot 1 3 r_eshape 4.0 5.0 6.0')" "32.0"
echo "check-toolchain: ok"
