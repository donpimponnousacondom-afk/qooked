#!/usr/bin/env bash
# Compile qc/ to assets/qooked/progs.dat.   tools/heavy tools/assets/build_progs.sh
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
qcc=$("$root/tools/deps/qcc.sh" | tail -1)
mkdir -p "$root/assets/qooked" "$root/build"
rm -rf "$root/build/qc" "$root/build/lq1"
cp -r "$root/qc" "$root/build/qc"; mkdir -p "$root/build/lq1"      # progs.src writes to ../lq1
cd "$root/build/qc"
timeout 60 "$qcc" -D__LIBREQUAKE__ -O3 2>&1 | sed '/^including/d'
cp ../lq1/progs.dat "$root/assets/qooked/progs.dat"
