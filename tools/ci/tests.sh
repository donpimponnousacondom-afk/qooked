#!/usr/bin/env bash
# Runs groups of tests, one after the other, compiled from nothing. CI gives them to several computers, see .github/workflows/ci.yml.
#
#   tools/ci/tests.sh GROUP...   base, server, client, front, host, scenes, vulkan or rest
#   tools/ci/tests.sh --list     which packages or files are in which group
#
# `rest` is every package with tests that no other group names, and `vulkan` every test file of its packages that is not in `scenes`.
# So nothing new is ever forgotten.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
export BLOOD_QUERY_V2_COLD=1 BLOOD_TEST_TIMEOUT_MS="${BLOOD_TEST_TIMEOUT_MS:-150000}"

declare -A groups=(
  [base]="pkg/q pkg/model pkg/progs pkg/net pkg/parity"
  [server]="pkg/sv --release"      # plays whole games, too slow without --release
  [client]="pkg/cl --release"
  [front]="pkg/ui pkg/snd"
  [host]="pkg/host pkg/plat"       # needs tools/deps/sdl3.sh
  # These two need tools/deps/vulkan.sh, tools/shaders.sh and a Vulkan 1.3 driver, lavapipe will do. They take the longest.
  [scenes]="pkg/render/src/geometry_tests.blood"
  [vulkan]="pkg/gpu pkg/render"
)
names=(base server client front host scenes vulkan rest)
rest=
for manifest in pkg/*/package.blood app/package.blood; do
  package=$(dirname "$manifest")
  case " ${groups[*]} " in *" $package "*) continue ;; esac
  if [ -n "$(find "$package" -name '*_tests.blood' -print -quit)" ]; then rest+="$package "; fi
done
groups[rest]=${rest% }
# shellcheck disable=SC2086 # two folders
groups[vulkan]=$(find ${groups[vulkan]} -name '*_tests.blood' | sort | grep -vxFf <(tr ' ' '\n' <<< "${groups[scenes]}") | paste -sd' ')

case ${1:-} in
  '' | -h | --help) sed -n '2,/^set /s/^# \{0,1\}//p' "$0" | sed '$d'; exit 64 ;;
  --list) for g in "${names[@]}"; do echo "$g: ${groups[$g]:-nothing}"; done; exit 0 ;;
esac
for g; do [ -n "${groups[$g]+there}" ] || { echo "tests.sh: there is no group $g" >&2; exit 64; }; done
# Our copy of the validation layer, for computers where none is installed.
layer=$PWD/pkg/gpu/.deps/vulkan/layer
if [ -z "${VK_LAYER_PATH:-}" ] && [ -d "$layer" ]; then export VK_LAYER_PATH=$layer; fi
bad=
for g; do
  if [ -z "${groups[$g]}" ]; then echo "$g: nothing to test"; continue; fi
  read -ra words <<< "${groups[$g]}"
  echo "$g: blood test ${words[*]}"
  blood test "${words[@]}" --slowest 10 || bad+=" $g"
done
[ -z "$bad" ] || { echo "tests.sh: failed:$bad" >&2; exit 1; }
