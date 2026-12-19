#!/usr/bin/env bash
# The xetal-shader command's output against the reg-rs baselines in
# tests/cli. XETAL_BLESS=1 writes them: read every one that changes.
#   scripts/test-cli.sh
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/common.sh"
. "$root/scripts/regtest.sh"
command -v reg-rs >/dev/null || die "reg-rs not found on PATH"
cargo build -q --manifest-path "$root/Cargo.toml" -p shader-cli
XETAL_PATH="$(cd "$root/tests/cli" && "$root/scripts/libpath.sh")"; export XETAL_PATH
xs=../../target/debug/xetal-shader
live="../../examples/live/Live.xtl --function"
probes="../../crates/shader-lower/tests/fixtures/Probes.xtl --function"
lit="$live l_it --params 'n:3 l:3 c:3'"
march="$probes m_arch --params 'o:3 d:3'"
fail=0
regtest xetal-shader "$root/tests/cli" \
  "help|$xs --help|" "help-check|$xs check --help|" \
  "help-compile|$xs compile --help|" "help-inspect|$xs inspect --help|" \
  "check|$xs check $lit|" "compile|$xs compile $lit|" \
  "inspect|$xs inspect $lit|" "inspect-ir|$xs inspect $lit --ir|" \
  "check-loop|$xs check $march|" "compile-loop|$xs compile $march|" \
  "inspect-loop|$xs inspect $march --ir|" \
  "compile-flat|$xs compile ../../examples/triangle/Triangle.xtl --interface flat-v1 --fragment c_olor|" \
  "wrong-fragment|$xs compile ../../examples/live/Live.xtl --interface flat-v1 --fragment u_nit|" \
  "wrong-target|$xs compile $lit --target msl|" \
  "wrong-parameter|$xs check $live l_it --params n:vec3|" \
  "wrong-file|$xs check nowhere.xtl --function l_it --params n:3|" \
  "compile-fail|../../scripts/compile-fail.sh|"
exit $fail
