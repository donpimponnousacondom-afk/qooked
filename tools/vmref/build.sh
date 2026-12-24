#!/usr/bin/env bash
# Builds the C twin of pkg/progs and, with "bench" as second argument, compares its speed with ours.
#   tools/vmref/build.sh PATH_TO_QUAKESPASM/Quake [bench]
# Results go to $OUT, or a folder in /var/tmp.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd) root=$(cd "$here/../.." && pwd)
quake=$(cd "$1" && pwd)
out=${OUT:-/var/tmp/qooked-vmref-$(id -u)}
mkdir -p "$out/src"
cd "$out/src"
cp "$here"/{main.c,quakedef.h} "$quake"/{pr_exec.c,pr_edict.c,pr_comp.h,progs.h} .
cp "$quake/progdefs.q1" progdefs.h
{ echo '#include "quakedef.h"'; echo 'char com_token[1024];'; sed -n '/^const char \*COM_ParseEx/,/^}/p;/^const char \*COM_Parse (/,/^}/p' "$quake/common.c"; } > parse.c
echo 'void PR_Reset (void) { pr_depth = localstack_used = pr_xstatement = 0; pr_xfunction = 0; }' >> pr_exec.c
sed -i 's/^FUNC_NORETURN void PR_RunError.*$/FUNC_NORETURN void PR_RunError (const char *error, ...);/' progs.h
# A copy that says so when it would read or write outside the entities. The original does it without a word.
python3 -I - pr_exec.c pr_exec_safe.c <<'P'
import sys
s = open(sys.argv[1]).read()
def put(old, new):
    global s
    if old not in s: sys.exit("pr_exec.c has changed: " + old)
    s = s.replace(old, new)
stop = 'Host_Error ("NUM_FOR_EDICT: bad pointer");'
put('pr_stack[MAX_STACK_DEPTH]', 'pr_stack[MAX_STACK_DEPTH + 1]')
put('ptr = (eval_t *)((byte *)sv.edicts + OPB->_int);',
    'if ((unsigned)OPB->_int >= (unsigned)sv.max_edicts * pr_edict_size) ' + stop + ' ptr = (eval_t *)((byte *)sv.edicts + OPB->_int);')
put('ed = PROG_TO_EDICT(pr_global_struct->self);\n',
    'ed = PROG_TO_EDICT(pr_global_struct->self);\nif ((unsigned)pr_global_struct->self >= (unsigned)sv.max_edicts) ' + stop + '\n')
put('NUM_FOR_EDICT(ed);', 'if ((unsigned)OPA->edict >= (unsigned)sv.max_edicts || (unsigned)OPB->_int >= progs->entityfields) ' + stop)
open(sys.argv[2], 'w').write(s)
P
flags=(-w -fno-strict-aliasing -std=gnu11)
for cc in "gcc -O2" "clang -O3"; do
  n=${cc%% *}
  $cc "${flags[@]}" -o "$out/plain_$n" main.c parse.c pr_exec.c pr_edict.c -lm
  $cc "${flags[@]}" -DNUMS -DPARANOID -o "$out/vmref_$n" main.c parse.c pr_exec_safe.c pr_edict.c -lm
done
echo "built $out/vmref_gcc"
[ "${2:-}" = bench ] || exit 0

w=$out/bench progs=$root/data/progs.dat
rm -rf "$w"; mkdir -p "$w/app/src" "$w/pkg"
cp -R "$root"/pkg/{q,progs} "$w/pkg/"; rm -f "$w"/pkg/*/src/*_tests.blood
cp "$here/bench.blood" "$w/app/src/main.blood"
echo 'Workspace { members: ["pkg/*", "app"] }' > "$w/workspace.blood"
echo 'Package { name: "vmbench", src: "src", entry: "vmbench.main", deps: [Dep { name: "q" }, Dep { name: "progs" }] }' > "$w/app/package.blood"
python3 -I "$here/mkbench.py" "$progs" "$quake/pr_comp.h" "$w/bench.dat"
# All functions that neither fail nor run very long.
LINES=1 "$out/vmref_gcc" "$progs" diff 20 | awk '/^diff/{next} {n[$2]=1; if ($4 - last > 500 || NF > 4) bad[$2]=1; last=$4}
  END {for (f in n) if (!(f in bad)) print f}' | sort -n | tr '\n' ' ' > "$w/mix.txt"
cd "$w"
BLOOD_QUERY_V2_COLD=1 "$root/tools/heavy" blood build vmbench.main --release -o vmbench
for _ in 1 2 3; do
  all=(b_scalar b_fib b_entity b_builtin)
  ./vmbench bench.dat "${all[@]}" 2>&1 | sed 's/^/blood /'
  for n in gcc clang; do "$out/plain_$n" bench.dat bench "${all[@]}" | sed "s/^/$n /"; done
  ./vmbench "$progs" mix mix.txt 2>&1 | sed 's/^/blood /'
  for n in gcc clang; do "$out/vmref_$n" "$progs" mix 300 mix.txt | sed "s/^/$n /"; done
done | sort
