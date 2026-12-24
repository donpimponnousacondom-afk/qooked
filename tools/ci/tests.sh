#!/usr/bin/env bash
# Runs one group of tests, compiled from nothing. The groups are what CI runs side by side, see .github/workflows/ci.yml.
#
#   tools/ci/tests.sh GROUP      base, server, client, front, host, vulkan or rest
#   tools/ci/tests.sh --list     which packages are in which group
#
# `rest` is every package with tests that no other group names, so a new package is never forgotten.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
export BLOOD_QUERY_V2_COLD=1 BLOOD_TEST_TIMEOUT_MS="${BLOOD_TEST_TIMEOUT_MS:-150000}"

declare -A groups=(
  [base]="pkg/q pkg/model pkg/progs pkg/net pkg/parity"
  [server]="pkg/sv --release"      # plays whole games, too slow without --release
  [client]="pkg/cl --release"
  [front]="pkg/ui pkg/snd"
  [host]="pkg/host pkg/plat"       # needs tools/deps/sdl3.sh
  [vulkan]="pkg/gpu pkg/render"    # needs tools/deps/vulkan.sh, tools/shaders.sh and a Vulkan 1.3 driver, lavapipe will do
)
rest=
for manifest in pkg/*/package.blood app/package.blood; do
  package=$(dirname "$manifest")
  case " ${groups[*]} " in *" $package "*) continue ;; esac
  if [ -n "$(find "$package" -name '*_tests.blood' -print -quit)" ]; then rest+="$package "; fi
done
groups[rest]=${rest% }

case ${1:-} in
  '' | -h | --help) sed -n '2,/^set /s/^# \{0,1\}//p' "$0" | sed '$d'; exit 64 ;;
  --list) for g in base server client front host vulkan rest; do echo "$g: ${groups[$g]:-nothing}"; done; exit 0 ;;
esac
[ -n "${groups[$1]+there}" ] || { echo "tests.sh: there is no group $1" >&2; exit 64; }
if [ -z "${groups[$1]}" ]; then echo "$1: nothing to test"; exit 0; fi
# Our copy of the validation layer, for computers where none is installed.
layer=$PWD/pkg/gpu/.deps/vulkan/layer
if [ -z "${VK_LAYER_PATH:-}" ] && [ -d "$layer" ]; then export VK_LAYER_PATH=$layer; fi
read -ra words <<< "${groups[$1]}"
echo "blood test ${words[*]}"
blood test "${words[@]}" --slowest 10
