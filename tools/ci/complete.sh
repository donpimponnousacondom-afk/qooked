#!/usr/bin/env bash
# Does CI still run everything, although it cuts the long checks into parts for several computers? Every group of tools/ci/tests.sh, every
# game of tools/mpcheck.sh and every part of tools/play-check.sh has to be in one job of .github/workflows/ci.yml, and only in one.
#
#   tools/ci/complete.sh [WORKFLOW FILE]
#
# It reads the lists `groups: [...]`, `games: [...]` and `parts: [...]` there. Each has to stand on one line.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
workflow=${1:-.github/workflows/ci.yml}
bad=
listed() { sed -nE "s/^ *$1: \[(.*)\]\$/\1/p" "$workflow" | sed 's/, */\n/g'; }
compare() { # WHAT ALL HERE: the same lines, in any order?
  if diff <(sort <<< "$2") <(sort <<< "$3"); then echo "CI runs each of the $(wc -l <<< "$2") $1 once"; return; fi
  echo "complete.sh: $1: < is in no job of $workflow, > is in two or does not exist" >&2
  bad=1
}
compare "groups of tests" "$(tools/ci/tests.sh --list | cut -d: -f1)" "$(listed groups | tr ' ' '\n')"
compare "network games" "$(tools/mpcheck.sh --list)" "$(listed games | while read -r part; do PART=$part tools/mpcheck.sh --list; done)"
compare "parts of the check with real keys" "$(tools/play-check.sh --list)" "$(listed parts | tr ' ' '\n')"
[ -z "$bad" ]
