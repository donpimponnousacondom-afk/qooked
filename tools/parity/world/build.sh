#!/bin/sh
# Builds the C reference for the server's traces, physics and walking monsters, and prints its hashes.
# usage: build.sh <QuakeSpasm's Quake folder> <build folder> [speed] <map without .bsp> ...
set -eu
here=$(cd "$(dirname "$0")" && pwd)
src=$1 out=$2
shift 2
mkdir -p "$out"
# Copies, so that quakedef.h comes from here and not from beside them.
for f in world sv_phys sv_move mathlib; do cp "$src/$f.c" "$out/"; done
cp "$here/main.c" "$out/"
cd "$out"
gcc -O2 -w -I"$here" -I"$src" -o ref main.c world.c sv_phys.c sv_move.c mathlib.c -lm
./ref "$@"
