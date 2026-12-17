#!/usr/bin/env bash
# The README's tour against what its commands print: in each block that
# begins with "$ COMMAND", COMMAND is run in the repository root and its
# output (both streams) compared, up to a line "...".
#   scripts/check-tour.sh
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/common.sh"
cd "$root"
fail=0; n=0; command=""; shown=""; cut=0
compare() {
  local got; got="$(eval "$command" 2>&1 || true)"
  [ "$cut" = 0 ] || got="$(printf '%s\n' "$got" | head -n "$(printf '%s' "$shown" | grep -c '')")"
  n=$((n + 1))
  [ "$got" = "${shown%$'\n'}" ] && return
  echo "FAIL: README.md: $command"; fail=1
  diff <(printf '%s' "$shown") <(printf '%s\n' "$got") || true
}
while IFS= read -r line; do
  case "$line" in
    '$ '*) command="${line#??}"; shown=""; cut=0 ;;
    '...') cut=1 ;;
    '```') [ -z "$command" ] || compare; command="" ;;
    *) [ -z "$command" ] || shown="$shown$line"$'\n' ;;
  esac
done < README.md
[ "$n" -gt 0 ] || die "no command in README.md"
[ "$fail" = 0 ] && echo "check-tour: ok ($n commands)"
exit "$fail"
