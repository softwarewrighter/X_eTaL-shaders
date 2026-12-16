#!/usr/bin/env bash
# The sibling repositories at their pins (docs/plan.md S12), in work/:
#   work/xetal      X_eTaL            XETAL_COMMIT
#   work/gpu        X_eTaL-gpu        GPU_COMMIT
#   work/graphics   X_eTaL-graphics   GRAPHICS_COMMIT
#   work/libraries  X_eTaL-libraries  LIBRARIES_COMMIT
# with work/gpu/work/xetal a link to work/xetal, where X_eTaL-gpu's
# lowering expects it, and work/path/ a directory of links to every
# library source of X_eTaL-libraries: one entry for XETAL_PATH. Builds
# the release CLI into target/xetal, links bin/xetal to it and prints
# that path. With nothing to do it only confirms. The clones are
# pristine checkouts: never edit them.
#   scripts/toolchain.sh          fetch, link and build
#   scripts/toolchain.sh --check  only check: each clone at its pin, unedited
# A clone comes from the sibling checkout (../X_eTaL and so on) when it
# holds the commit, else from GitHub; XETAL_SOURCE, GPU_SOURCE,
# GRAPHICS_SOURCE and LIBRARIES_SOURCE name another place to look first.
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/common.sh"

pin() {
  local c; c="$(tr -d '[:space:]' < "$root/$1_COMMIT")"
  [[ "$c" =~ ^[0-9a-f]{40}$ ]] || die "$1_COMMIT does not hold a full commit hash"
  echo "$c"
}
has() { git -C "$1" cat-file -e "$2^{commit}" 2>/dev/null; }

# checkout NAME DIR PIN: work/DIR at PIN's commit.
checkout() {
  local name="$1" dir="$root/work/$2" commit var="$3_SOURCE" src
  local url="https://github.com/softwarewrighter/$name.git"
  commit="$(pin "$3")"
  src="${!var:-$root/../$name}"
  if [ ! -d "$dir/.git" ]; then
    mkdir -p "$root/work"
    echo "toolchain: cloning $name into work/$2" >&2
    git init --quiet "$dir"
  fi
  # A sibling may hold the commit on a remote branch it has fetched only.
  if ! has "$dir" "$commit" && [ -d "$src" ] && has "$src" "$commit"; then
    git -C "$dir" fetch --quiet "$src" "+refs/heads/*:refs/sibling/heads/*" "+refs/remotes/origin/*:refs/sibling/origin/*"
  fi
  has "$dir" "$commit" || git -C "$dir" fetch --quiet "$url" "$commit" || die "$name ${commit:0:7} is neither in $src nor on GitHub"
  [ "$(git -C "$dir" rev-parse --verify --quiet HEAD || true)" = "$commit" ] || git -C "$dir" checkout --quiet --detach "$commit"
  pristine "$name" "$2" "$3"
}

# pristine NAME DIR PIN: work/DIR is at PIN's commit with no edits.
pristine() {
  local dir="$root/work/$2" commit
  commit="$(pin "$3")"
  [ -d "$dir/.git" ] || die "work/$2 is missing: run just toolchain"
  [ "$(git -C "$dir" rev-parse HEAD)" = "$commit" ] || die "work/$2 is not at $3_COMMIT (${commit:0:7}): run just toolchain"
  [ -z "$(git -C "$dir" status --porcelain)" ] || die "work/$2 has local changes; it must be $name at ${commit:0:7}"
}

each() {
  local name
  while read -r name dir var; do "$1" "$name" "$dir" "$var"; done <<'PINS'
X_eTaL xetal XETAL
X_eTaL-gpu gpu GPU
X_eTaL-graphics graphics GRAPHICS
X_eTaL-libraries libraries LIBRARIES
PINS
}

if [ "${1:-}" = --check ]; then
  each pristine
  echo "toolchain: ok (X_eTaL $(pin XETAL | cut -c1-7), gpu $(pin GPU | cut -c1-7), graphics $(pin GRAPHICS | cut -c1-7), libraries $(pin LIBRARIES | cut -c1-7))"
  exit 0
fi

each checkout
mkdir -p "$root/work/gpu/work"
ln -sfn ../../xetal "$root/work/gpu/work/xetal"
rm -rf "$root/work/path"; mkdir -p "$root/work/path"
for f in "$root"/work/libraries/libs/*/src/*.xtl*; do
  ln -s "../libraries/${f#"$root/work/libraries/"}" "$root/work/path/$(basename "$f")"
done

# A stamp names the commit the binary was built from: the clone is
# pristine at the pin, so the same commit means nothing to rebuild.
built="$root/target/xetal/BUILT"
want="$(pin XETAL)"
if [ ! -x "$root/target/xetal/release/xetal" ] || [ "$(cat "$built" 2>/dev/null)" != "$want" ]; then
  out="$(cd "$root/work/xetal/components/cli" && CARGO_TARGET_DIR="$root/target/xetal" cargo build -q --release -p xetal-cli 2>&1)" || { printf '%s\n' "$out" >&2; exit 1; }
  echo "$want" > "$built"
fi
mkdir -p "$root/bin"
ln -sfn ../target/xetal/release/xetal "$root/bin/xetal"
echo "$root/bin/xetal"
