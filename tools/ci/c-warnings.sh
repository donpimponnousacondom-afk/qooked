#!/usr/bin/env bash
# Compiles every C file that goes into the game with gcc and clang, all warnings on and counted as errors. Makes no program.
#
#   tools/ci/c-warnings.sh
#
# Needs the headers that tools/deps/sdl3.sh and `tools/deps/vulkan.sh headers` fetch.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
headers=(-isystem pkg/plat/.deps/sdl3/include -isystem pkg/gpu/.deps/vulkan/include)
flags=(-std=c11 -O2 -Wall -Wextra -Werror -Wshadow -Wvla -Wformat=2 -Wundef -Wstrict-prototypes -D_FORTIFY_SOURCE=2)
mapfile -t files < <(find pkg/*/c pkg/*/src -name '*.c' 2> /dev/null | sort)
[ ${#files[@]} -gt 0 ] || { echo "c-warnings.sh: there are no C files here" >&2; exit 1; }
bad=0
for cc in gcc "$(command -v clang || command -v clang-19 || echo clang)"; do
  for f in "${files[@]}"; do
    "$cc" "${flags[@]}" "${headers[@]}" -c "$f" -o /dev/null || bad=$((bad + 1))
  done
done
echo "${#files[@]} C files with gcc and clang: $bad failed"
[ "$bad" = 0 ]
