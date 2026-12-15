#!/usr/bin/env bash
# Start a saga kept in the repository under sagas/NAME/ (plan.md and
# steps/NNN-slug.md, run in file order) as the active agentrail saga.
# Usage: scripts/start-saga.sh NAME
# agentrail keeps one active saga: archive a finished one first
# (agentrail archive --reason "..."); this refuses otherwise.
set -euo pipefail
cd "$(dirname "$0")/.."
name=${1:?usage: scripts/start-saga.sh NAME (one of: $(ls sagas | tr '\n' ' '))}
dir=sagas/$name
[ -f "$dir/plan.md" ] || { echo "no saga at $dir (plan.md missing)" >&2; exit 2; }
[ ! -f .agentrail/saga.toml ] || { echo "a saga is active: archive it first (agentrail archive --reason ...)" >&2; exit 2; }
agentrail init --name "$name" --plan "$dir/plan.md"
for f in "$dir"/steps/*.md; do
    slug=$(basename "$f" .md | sed 's/^[0-9]*-//')
    role=production
    case $slug in *-retro) role=meta ;; esac
    agentrail add --slug "$slug" --role "$role" --prompt "$f"
done
agentrail status
