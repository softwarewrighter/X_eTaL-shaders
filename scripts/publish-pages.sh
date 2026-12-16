#!/usr/bin/env bash
# Publish the live page: build pages/ fresh from this commit, then make
# it the only commit of the gh-pages branch, which GitHub Pages serves.
# The branch is replaced each time, so built files never pile up in git.
# Refuses when the work tree has uncommitted changes: the footer names
# the commit the page was built from.
#   scripts/publish-pages.sh
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/common.sh"
cd "$root"
[ -z "$(git status --porcelain)" ] || die "commit your changes first (the page must match a commit)"
scripts/build-pages.sh
head="$(git rev-parse --short HEAD)"
index="$(mktemp)"; rm -f "$index"
trap 'rm -f "$index"' EXIT
GIT_INDEX_FILE="$index" git --work-tree=pages add -A -f .
tree="$(GIT_INDEX_FILE="$index" git write-tree)"
commit="$(git commit-tree "$tree" -m "pages: built from main $head")"
git push --quiet --force origin "$commit:refs/heads/gh-pages"
echo "published main $head: https://softwarewrighter.github.io/X_eTaL-shaders/"
