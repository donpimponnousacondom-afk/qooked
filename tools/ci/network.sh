#!/usr/bin/env bash
# Network games between Qooked and QuakeSpasm (tools/mpcheck.sh) on a machine that is shared with others.
#
#   DATA=GAME_FOLDER tools/ci/network.sh OUT      needs QuakeSpasm's source in build/quakespasm
#
# The games run in real time and need little of the processor, so eight run side by side. What goes wrong plays once more, alone:
# such a machine may stop a program for a moment, and then a game over a bad line looks broken. Wrong twice is wrong.
# OUT keeps the reports and logs of the games that went wrong.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
mkdir -p "$1"
out=$(cd "$1" && pwd)

wrong() { sed -n 's/^BAD  \([^:]*\):.*/\1/p' "$out/$1.txt"; }
round() { # NAME JOBS [GAME...]
  local name=$1 jobs=$2 code=0 folder
  shift 2
  KEEP=$out/$name JOBS=$jobs tools/mpcheck.sh "$@" | tee "$out/$name.txt" || code=$?
  for folder in "$out/$name"/*/; do
    grep -qxF "$(basename "$folder")" <(wrong "$name") || rm -rf "${folder:?}"
  done
  # Links to the game data: whoever packs the folder would pack that too.
  find "$out" -type l -delete
  return "$code"
}

if round first 8; then exit 0; fi
mapfile -t games < <(wrong first)
[ ${#games[@]} -gt 0 ] || { echo "network.sh: it did not get as far as the result of a game" >&2; exit 1; }
echo
echo "Once more, alone: ${games[*]}"
round second 1 "${games[@]}" || { echo "network.sh: wrong twice: $(wrong second | tr '\n' ' ')" >&2; exit 1; }
echo "::warning title=Network games::Good only at the second try: ${games[*]}"
