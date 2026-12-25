#!/usr/bin/env bash
# Does CI still run everything, although it cuts the long checks into parts for several computers? Every group of tools/ci/tests.sh, every
# game of tools/mpcheck.sh and every part of tools/play-check.sh has to be in one job of .github/workflows/ci.yml, and only in one. So does
# every trial of tools/release/windows/try.ps1 in windows.yml.
#
#   tools/ci/complete.sh [FOLDER]     the folder with the workflows, if it is another one
#
# It reads the lists `groups: [...]`, `games: [...]`, `parts: [...]` and `part: [...]` there. Each has to stand on one line.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
workflows=${1:-.github/workflows}
bad=
listed() { sed -nE "s/^ *(matrix: \{ )?$2: \[(.*)\]( \})?\$/\2/p" "$workflows/$1" | sed 's/, */\n/g'; } # WORKFLOW LIST
compare() { # WORKFLOW WHAT ALL HERE: the same lines, in any order?
  if [ -n "$3" ] && diff <(sort <<< "$3") <(sort <<< "$4"); then echo "$1 runs each of the $(wc -l <<< "$3") $2 once"; return; fi
  echo "complete.sh: $2: < is in no job of $1, > is in two or does not exist" >&2
  bad=1
}
compare ci.yml "groups of tests" "$(tools/ci/tests.sh --list | cut -d: -f1)" "$(listed ci.yml groups | tr ' ' '\n')"
compare ci.yml "network games" "$(tools/mpcheck.sh --list)" "$(listed ci.yml games | while read -r part; do PART=$part tools/mpcheck.sh --list; done)"
compare ci.yml "parts of the check with real keys" "$(tools/play-check.sh --list)" "$(listed ci.yml parts | tr ' ' '\n')"
# try.ps1 takes no other name than these.
trials=$(sed -nE 's/^param\(\[ValidateSet\(([^)]*)\)\].*/\1/p' tools/release/windows/try.ps1 | tr -d '" ' | tr , '\n')
compare windows.yml "trials" "$trials" "$(listed windows.yml part)"
[ -z "$bad" ]
