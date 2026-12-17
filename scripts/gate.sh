#!/usr/bin/env bash
# The gate: the pinned toolchain, the Rust workspace (format, no
# warnings, tests, sw-checklist), the command's output, the library template, every library
# (layout, baselines, doc examples), no Python, Ruby or JavaScript,
# American spelling, CHANGES.md's form, ASCII-only markdown. Needs no GPU.
#   scripts/gate.sh
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/common.sh"
cd "$root"
step() { printf '==> %s\n' "$*"; }
step "the toolchain";  scripts/check-toolchain.sh
step "the crates";     cargo fmt --all --check; scripts/check-warnings.sh; cargo test -q --workspace; scripts/checklist.sh
step "the command";    scripts/test-cli.sh; scripts/check-tour.sh
step "the template";   scripts/selftest.sh
step "the libraries";  scripts/test-libs.sh; scripts/doc-test.sh
step "languages";      scripts/check-languages.sh
step "spelling";       scripts/check-spelling.sh --self-test; scripts/check-spelling.sh
step "changes";        scripts/check-changes.sh --self-test; scripts/check-changes.sh
step "markdown";       scripts/check-markdown.sh
echo "gate: ok"
