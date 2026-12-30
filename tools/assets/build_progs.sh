#!/usr/bin/env bash
# Compile qc/ to assets/qooked/progs.dat, or to the file OUT.   tools/heavy tools/assets/build_progs.sh [OUT]
set -euo pipefail
out=$(realpath -m "${1:-$(dirname "$0")/../../assets/qooked/progs.dat}")
root=$(cd "$(dirname "$0")/../.." && pwd)
qcc=$("$root/tools/deps/qcc.sh" | tail -1)
mkdir -p "$(dirname "$out")" "$root/build"
rm -rf "$root/build/qc" "$root/build/lq1"
cp -R "$root/qc" "$root/build/qc"; mkdir -p "$root/build/lq1"      # progs.src writes to ../lq1
cd "$root/build/qc"
timeout 60 "$qcc" -D__LIBREQUAKE__ -O3 2>&1 | sed '/^including/d'
# The compiler writes two days into the file: today, and the day it was built itself. Here both are always the same one. Otherwise the same
# source would give another file tomorrow, and tools/check.sh compares it with the one in the repository.
days='Compiled [2026/12/24]. FTEQCC: Dec 24 2026'
LC_ALL=C sed -E "s|Compiled \\[[0-9/]{10}\\]\\. FTEQCC: [A-Z][a-z]{2} [ 0-9]{2} [0-9]{4}|$days|" ../lq1/progs.dat > "$out"
grep -aqF "$days" "$out" || { echo "build_progs.sh: the compiler writes its days in another form now" >&2; exit 1; }
