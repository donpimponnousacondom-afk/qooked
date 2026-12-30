#!/usr/bin/env bash
# Fetches everything that tools/check.sh and tools/release/make.sh are made with, so that both work without the network afterwards. What is here
# already stays as it is.
#
#   tools/heavy tools/deps/all.sh [check|release]      by default for both. About 750 MB to download, most of it for a release
#
# To work on a computer that has no network, run it on one that has it, and take the whole checkout there: everything lies in folders with the name
# .deps, in data and in assets/qooked/gfx/env, all of them ignored by git. Only LibreQuake for the tests lies elsewhere, in ~/.cache/qooked.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
for what in "${@:-check release}"; do
  case $what in
    *check* | *release*) ;;
    *) sed -n '2,/^set /s/^# \{0,1\}//p' "$0" | sed '$d' >&2; exit 64 ;;
  esac
done
what=" ${*:-check release} "

tools/deps/vulkan.sh
tools/deps/sdl3-windows.sh
if [[ $what == *" check "* ]]; then
  [ -f pkg/plat/.deps/sdl3/linux-x64/libSDL3.a ] || tools/deps/sdl3.sh
  tools/deps/qcc.sh
  tools/deps/quakespasm.sh
  tools/ci/lint.sh > /dev/null || true   # it fetches shellcheck, and what that says is no matter here
  [ -f data/maps/start.bsp ] || ZIP=$(tools/deps/librequake.sh) tools/get-data.sh --dev
fi
if [[ $what == *" release "* ]]; then
  tools/deps/sdl3.sh --source
  tools/deps/librequake.sh
  tools/get-skies.sh
  tools/release/system.sh get
fi
