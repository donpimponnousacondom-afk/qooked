#!/usr/bin/env bash
# Network games between Qooked and QuakeSpasm (tools/mpcheck.sh) on a machine that is shared with others.
#
#   DATA=GAME_FOLDER tools/ci/network.sh OUT      needs QuakeSpasm's source in build/quakespasm
#
#   PART=K/N   only part K of N, for as many computers. Every game is in one of the parts
#
# The games run in real time and need little of the processor, so eight run side by side. None should fail by chance. If one goes wrong all
# the same, it plays once more, alone, because such a machine can stop a program for many seconds. Wrong twice is wrong.
# OUT/first and OUT/second keep the reports and logs of the games that went wrong, also when the second try was good: there is a reason in
# them. OUT/second.txt is there only if a second try was needed.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
mkdir -p "$1"
out=$(cd "$1" && pwd)
part=${PART:-1/1}
rm -rf "$out"/{first,second} "$out"/{first,second}.txt

wrong() { sed -n 's/^BAD  \([^:]*\):.*/\1/p' "$out/$1.txt"; }
round() { # NAME JOBS [GAME...]
  local name=$1 jobs=$2 code=0 folder
  shift 2
  KEEP=$out/$name JOBS=$jobs PART=$part tools/mpcheck.sh "$@" | tee "$out/$name.txt" || code=$?
  for folder in "$out/$name"/*/; do
    grep -qxF "$(basename "$folder")" <(wrong "$name") || rm -rf "${folder:?}"
  done
  # Links to the game data and copies of our own: whoever packs the folder would pack that too.
  find "$out" -type l -delete
  rm -rf "$out/$name"/*/base
  return "$code"
}

if round first 8; then exit 0; fi
grep -q '^something is wrong' "$out/first.txt" || { echo "network.sh: it ended before the last result" >&2; exit 1; }
mapfile -t games < <(wrong first)
echo
echo "Once more, alone: ${games[*]}"
part=1/1
round second 1 "${games[@]}" || { echo "network.sh: wrong twice: $(wrong second | tr '\n' ' ')" >&2; exit 1; }
echo "::warning title=Network games::Good only at the second try: ${games[*]}. The logs of the first are in $1/first."
