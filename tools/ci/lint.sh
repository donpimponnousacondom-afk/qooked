#!/usr/bin/env bash
# Checks all shell scripts with shellcheck, always the same version, which is fetched on the first run.
#
#   tools/ci/lint.sh
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
shellcheck=.deps/lint/shellcheck
if [ ! -x $shellcheck ]; then
  archive=$(tools/deps/fetch.sh shellcheck-v0.12.0.tar.xz 28827970d4166f58329182a0593f506ea54b40e34f18414ff43392baff9dc754 \
    https://github.com/koalaman/shellcheck/releases/download/v0.12.0/shellcheck-v0.12.0.linux.x86_64.tar.xz)
  mkdir -p .deps/lint
  tar -xf "$archive" -C .deps/lint --strip-components=1 shellcheck-v0.12.0/shellcheck
fi
# Every file that starts like a shell script, new ones too, whether git is here or not. What git ignores belongs to others.
mapfile -t scripts < <(find . \( -name .git -o -name .blood -o -name .deps -o -name .claude -o -path ./build -o -path ./dist -o -path ./out \) -prune \
  -o -type f -print0 | xargs -0 grep -lIE '^#!.*\b(ba)?sh$' | sort)
[ ${#scripts[@]} -gt 30 ] || { echo "lint.sh: there are only ${#scripts[@]} scripts here, and that cannot be" >&2; exit 1; }
$shellcheck --severity=warning "${scripts[@]}"
echo "shellcheck: ${#scripts[@]} scripts are fine"
