# X_eTaL-shaders tasks. Recipes call scripts/*.sh, which hold the logic
# and work without just too. `just` alone lists the recipes.

set positional-arguments

# List the recipes
default:
    @just --list

# The gate: toolchain, crates, libraries, languages, spelling, CHANGES.md, markdown (no GPU needed)
gate:
    scripts/gate.sh

# The sibling repositories at their pins (work/) and the X_eTaL CLI (bin/xetal); --check only checks the pins
toolchain *args="":
    @scripts/toolchain.sh "$@"

# Move a pin to a pushed ref of its sibling: just pin GPU [REF]; then just gate and commit it alone
pin name ref="origin/main":
    scripts/pin.sh "$1" "$2"

# Build the crates
build:
    cargo build --workspace

# Test the crates, the command's output and the libraries
test:
    cargo test --workspace
    scripts/test-cli.sh
    scripts/test-libs.sh

# No compiler or clippy warnings, in every workspace
warnings:
    scripts/check-warnings.sh

# sw-checklist on our crates
checklist:
    scripts/checklist.sh

# Evaluate an expression with every library on XETAL_PATH: just eval "'+ r_/ 1 2 3"
eval expr:
    @scripts/xt eval -e "$1"

# Run a program with every library on XETAL_PATH (--seed 1, as the tests run)
run file:
    @scripts/xt run "$1"

# The library search path: export XETAL_PATH="$(just path)"
path:
    @scripts/libpath.sh

# The libraries with their aliases and summaries
libs:
    @scripts/libs.sh table

# Start a library from templates/Library: just new-lib Shader sh: "what it is"
new-lib name alias summary:
    scripts/new-lib.sh "$1" "$2" "$3"

# Run a library's test programs (or one)
run-lib name prog="":
    @scripts/run-lib.sh "$1" ${2:+"$2"}

# Run a library's demos (or one)
demo-lib name prog="":
    @scripts/run-lib.sh --demos "$1" ${2:+"$2"}

# Test one library's baselines
test-lib name:
    scripts/test-libs.sh "$1"

# Accept one library's current output as its baselines (review the diff!)
bless-lib name:
    XETAL_BLESS=1 scripts/test-libs.sh "$1"

# Run every library's ## >> doc examples (or the named ones)
doc-test *names:
    scripts/doc-test.sh "$@"

# Build the live page into pages/
pages:
    scripts/build-pages.sh

# Serve the built live page on this machine: http://localhost:8137/
serve port="8137":
    scripts/serve-pages.sh "$1"

# Publish the live page to GitHub Pages (public; from a clean commit)
publish:
    scripts/publish-pages.sh
