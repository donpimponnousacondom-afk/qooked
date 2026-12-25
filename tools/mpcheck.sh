#!/usr/bin/env bash
# Network games over UDP on 127.0.0.1 between Qooked and QuakeSpasm, the C program it is ported from: both as server, both as
# players, in every protocol, with every rule, and over bad lines. A script compares what each player saw with the server.
#   tools/mpcheck.sh [game or group ...]      default: all; --list names them
# DATA=<game folder with id1>, QS=<QuakeSpasm source> (default build/quakespasm), JOBS=<games at once> (default 3),
# KEEP=<folder for reports and logs>, SEED=<number> (other damaged messages), STOPS=<seconds> (stops the programs again and again for
# up to so long, as a very busy machine would; no game may fail with 2), PART=<K/N> (only part K of N, for as many computers).
# Needs a C compiler and Python 3. Everything takes about five minutes with JOBS=8 and eleven with three.
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"
if [ "${1:-}" = --list ]; then exec python3 tools/mpcheck/play.py --list --part "${PART:-1/1}"; fi
[ -d "${DATA:-}/id1" ] || { echo "set DATA to a game folder that has id1 (LibreQuake)" >&2; exit 1; }
DATA=$(realpath "$DATA")
export DATA
mkdir -p build/mpcheck
if [ -z "${MPREF:-}" ]; then
  export MPREF=$root/build/mpcheck/mpref
  [ "$MPREF" -nt tools/mpcheck/mpref.c ] && [ "$MPREF" -nt tools/mpcheck/build.sh ] || tools/mpcheck/build.sh
fi
if [ -z "${MP:-}" ]; then
  export MP=$root/build/mpcheck/mp
  blood build --release qooked.mp.main -o "$MP"
fi
exec python3 tools/mpcheck/play.py --jobs "${JOBS:-3}" --part "${PART:-1/1}" ${KEEP:+--keep "$KEEP"} "$@"
