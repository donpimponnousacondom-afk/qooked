#!/usr/bin/env bash
# Checks the workflows with actionlint and the shell scripts with shellcheck, both fetched by SHA-256 on the first run, and that CI forgets
# nothing, see complete.sh.
#
#   tools/ci/lint.sh
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
bin=.deps/lint
get() { # PROGRAM SHA256 URL: the program out of an archive
  [ -x "$bin/$1" ] && return
  mkdir -p "$bin/new"
  curl -fsSL --proto '=https' --retry 3 -o "$bin/new/a" "$3"
  echo "$2  $bin/new/a" | sha256sum -c --quiet -
  tar -xf "$bin/new/a" -C "$bin/new"
  find "$bin/new" -name "$1" -type f -exec mv {} "$bin/$1" \;
  rm -rf "$bin/new"
}
get actionlint 8aca8db96f1b94770f1b0d72b6dddcb1ebb8123cb3712530b08cc387b349a3d8 \
  https://github.com/rhysd/actionlint/releases/download/v1.7.12/actionlint_1.7.12_linux_amd64.tar.gz
get shellcheck 28827970d4166f58329182a0593f506ea54b40e34f18414ff43392baff9dc754 \
  https://github.com/koalaman/shellcheck/releases/download/v0.12.0/shellcheck-v0.12.0.linux.x86_64.tar.xz

# As strict as for the scripts below. Shellcheck reads this variable.
SHELLCHECK_OPTS=--severity=warning "$bin/actionlint" -shellcheck "$bin/shellcheck" -color
echo "actionlint: the workflows are fine"
# Every file that starts like a shell script, new ones too.
mapfile -t scripts < <(git grep --untracked -lIE '^#!.*\b(ba)?sh$' -- . ':!.claude')
"$bin/shellcheck" --severity=warning "${scripts[@]}"
echo "shellcheck: ${#scripts[@]} scripts are fine"
tools/ci/complete.sh
