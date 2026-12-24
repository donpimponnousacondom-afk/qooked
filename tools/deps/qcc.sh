#!/usr/bin/env bash
# Build FTEQCC, the QuakeC compiler, from pinned source into .deps/qcc/fteqcc.
#   tools/heavy tools/deps/qcc.sh [folder]
# It is GPL-2.0-or-later, a build tool only: nothing of it is shipped.
set -euo pipefail
commit=f09ac7cccd2d713ddf881d3f1324703082c2cfe4
sum=8a390a10d820b89d8ef1aab9db94fcf7516b407973869aaf86cbadf87b7bd0ea # SHA-256 of all files below in a row
root=$(cd "$(dirname "$0")/../.." && pwd)
out=${1:-$root/.deps/qcc}
[ -x "$out/fteqcc" ] && { echo "$out/fteqcc"; exit 0; }
src=$out/src/engine/qclib
mkdir -p "$src"
files="LICENSE Makefile cmdlib.h comprout.c decomp.c execloop.h gui.h hash.c hash.h initlib.c packager.c pr_comp.h
pr_edict.c pr_exec.c pr_multi.c pr_x86.c progsint.h progslib.h progtype.h qcc.h qcc_cmdlib.c qcc_pr_comp.c qcc_pr_lex.c
qccguistuff.c qccmain.c qcctui.c qcd.h qcd_main.c qcdecomp.c"
for f in $files; do
    [ -s "$src/$f" ] || curl -fsS -m 60 --retry 2 -o "$src/$f" \
        "https://raw.githubusercontent.com/fte-team/fteqw/$commit/engine/qclib/$f"
done
cc=${CC:-cc}
cd "$src"
# shellcheck disable=SC2086 # names without spaces
have=$(cat $files | sha256sum)
[ "${have%% *}" = "$sum" ] || { echo "qcc.sh: this is not the source we know, delete $src and try again" >&2; exit 1; }
$cc -O2 -w -DQCCONLY -DNO_ZLIB -o "$out/fteqcc" \
    qccmain.c qcc_cmdlib.c qcc_pr_comp.c qcc_pr_lex.c comprout.c hash.c qcd_main.c qcctui.c packager.c decomp.c qcdecomp.c -lm
echo "$out/fteqcc"
