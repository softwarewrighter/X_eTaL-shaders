#!/usr/bin/env bash
# The library search path, XETAL_PATH: this repository's libs/*/src,
# then X_eTaL-libraries' at the pin (work/path, made by toolchain.sh).
# Each path relative to BASE (default: the current directory), so
# baselines do not depend on where the repository is checked out.
#   scripts/libpath.sh [BASE]
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/common.sh"
base="${1:-$PWD}"
out=""
for d in "$root"/libs/*/src "$root"/work/path; do
  [ -d "$d" ] && out="$out:$(relpath "$d" "$base")"
done
echo "${out#:}"
