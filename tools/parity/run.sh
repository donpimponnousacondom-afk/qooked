#!/usr/bin/env bash
# Runs the reference program. Everything after the folder goes to qsref; see docs/parity.md.
#   tools/parity/run.sh <folder> -map start -frames 200 -script tools/parity/scripts/start.txt
# Writes trace.txt, clc.txt, detail.txt, calls.txt and log.txt into the folder. Saved games and demos go to and come from <folder>/game.
#   QSREF=build/parity/qsref   the program (tools/parity/build.sh makes it)
#   DATA=data                  the unpacked files of LibreQuake; MORE=<folder> adds maps from <folder>/maps
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/../.." && pwd)
bin=${QSREF:-$root/build/parity/qsref}
data=$(readlink -f "${DATA:-$root/data}")
to=$1; shift
mkdir -p "$to/game" "$to/base/id1/maps"
to=$(cd "$to" && pwd)
ln -sfn "$to/game" "$to/base/game"
for f in "$data"/*; do [ "${f##*/}" = maps ] || ln -sfn "$f" "$to/base/id1/${f##*/}"; done
ln -sf "$data"/maps/* "$to/base/id1/maps/"
[ -z "${MORE:-}" ] || ln -sf "$MORE"/maps/* "$to/base/id1/maps/"
status=0
# From id1 the client looks in the game folder first, so a demo made here is found again. The heap is only used as needed.
timeout "${LIMIT:-300}" "$bin" -basedir "$to/base" -game game -nolan -trace "$to/trace.txt" -clc "$to/clc.txt" \
  -detailout "$to/detail.txt" -calls "$to/calls.txt" "$@" > "$to/log.txt" 2>&1 || status=$?
rm -rf "$to/base"
[ $status = 0 ] || { tail -5 "$to/log.txt" >&2; echo "run.sh: the program ended with $status" >&2; exit $status; }
