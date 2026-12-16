#!/usr/bin/env bash
# sw-checklist over this repository's crates. It also walks the pinned
# clones in work/, which are not ours to change: failures of their
# crates are left out. A failure in a crate of ours fails the check.
#   scripts/checklist.sh
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/common.sh"
command -v sw-checklist >/dev/null || die "sw-checklist not found on PATH"
cd "$root"
theirs="$(find work -name Cargo.toml -not -path '*/target/*' -exec sed -n 's/^name *= *"\(.*\)"/\1/p' {} + | sort -u)"
out="$(sw-checklist -v . 2>&1 || true)"
out="$(printf '%s\n' "$out" | sed $'s/\x1b\\[[0-9;]*m//g')"
printf '%s\n' "$out" | grep -q '\[PASS\]' || die "sw-checklist reported nothing"
ours="$(printf '%s\n' "$out" | grep '\[FAIL\]' | while IFS= read -r line; do
  name="$(printf '%s\n' "$line" | sed -n 's/^\[FAIL\] [^[]*\[\([^]]*\)\].*/\1/p')"
  printf '%s\n' "$theirs" | grep -qxF -- "$name" || printf '%s\n' "$line"
done || true)"
[ -z "$ours" ] || { printf '%s\n' "$ours"; die "fix the above"; }
echo "checklist: ok (crates/; work/ left out)"
