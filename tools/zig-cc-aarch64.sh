#!/usr/bin/env bash
# rustc's linker for the handhelds: the pinned Zig, aimed at their C library (glibc 2.30), which is
# how the Zig game itself is built. (The synth does the same: ../sonido-r36s/scripts/zig-cc-aarch64.sh.)
set -euo pipefail
ZIG="${ZIG:-$(cd "$(dirname "$0")/.." && pwd)/.tools/zig/zig}"
[ -x "$ZIG" ] || { echo "zig-cc-aarch64: no compiler at $ZIG" >&2; exit 1; }
args=()
for a in "$@"; do
  case "$a" in
    # GNU ld's flags Zig's linker does not take (it says -O1 is deprecated and ignores it)
    -Wl,--fix-cortex-a53-843419|--fix-cortex-a53-843419|-fuse-ld=*|-B*gcc-ld*|-Wl,-O1) continue ;;
  esac
  args+=("$a")
done
exec "$ZIG" cc -target aarch64-linux-gnu.2.30 -mcpu=cortex_a35 "${args[@]}"
