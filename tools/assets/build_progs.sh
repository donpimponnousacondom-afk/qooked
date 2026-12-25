#!/usr/bin/env bash
# Compile qc/ to assets/qooked/progs.dat.   tools/heavy tools/assets/build_progs.sh
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
qcc=$("$root/tools/deps/qcc.sh" | tail -1)
mkdir -p "$root/assets/qooked" "$root/build"
rm -rf "$root/build/qc" "$root/build/lq1"
cp -R "$root/qc" "$root/build/qc"; mkdir -p "$root/build/lq1"      # progs.src writes to ../lq1
cd "$root/build/qc"
timeout 60 "$qcc" -D__LIBREQUAKE__ -O3 2>&1 | sed '/^including/d'
# The compiler writes two days into the file: today, and the day it was built itself. Here both are always the same one. Otherwise the same
# source would give another file tomorrow, and CI compares it with the one in the repository.
days='Compiled [2026/12/24]. FTEQCC: Dec 24 2026'
LC_ALL=C sed -E "s|Compiled \\[[0-9/]{10}\\]\\. FTEQCC: [A-Z][a-z]{2} [ 0-9]{2} [0-9]{4}|$days|" ../lq1/progs.dat > "$root/assets/qooked/progs.dat"
grep -aqF "$days" "$root/assets/qooked/progs.dat" || { echo "build_progs.sh: the compiler writes its days in another form now" >&2; exit 1; }
