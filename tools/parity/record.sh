#!/usr/bin/env bash
# Makes everything in tools/parity/golden with the reference program (build it first with tools/parity/build.sh).
#   tools/parity/record.sh <empty folder for the runs>
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/../.." && pwd)
work=$1
gold=$here/golden
# the deathmatch maps are not in data/ but beside it; demo3 needs lqdm3
data=$(readlink -f "$root/data"); full=${data%/*}/full/id1
[ -d "$full/maps" ] && export MORE=$full
run() { "$here/run.sh" "$@"; }
pack() { gzip -9nc "$1" > "$2"; }
rm -rf "$gold"; mkdir -p "$gold"/{maps,plays,demos,oracle} "$work"

# plays: input script, trace, the client's messages, the detail of a few frames
play() {
  local name=$1 frames=$2; shift 2
  run "$work/$name" -script "$here/scripts/$name.txt" -detail "$frames" "$@"
  mkdir -p "$gold/plays/$name"
  echo "-detail $frames $*" > "$gold/plays/$name/args.txt"
  for f in trace clc detail calls; do pack "$work/$name/$f.txt" "$gold/plays/$name/$f.txt.gz"; done
}
play walk     0,1,4,100,600,1301,1305   -map start -frames 2200
play fight    0,1,4,100,600,1100,1800   -map lq_e1m1 -skill 2 -frames 3000
play swim     0,1,4,100,1000,2400,2560  -map lq_e1m3 -frames 3400
play die      0,1,4,100,600,725,1700    -map lq_e1m1 -skill 3 -frames 2600
play bsp2     0,1,4,100,600,1200,2000   -map lq_e2m4 -skill 2 -frames 2200
play saveload 0,1,4,500,900,901,1000    -map lq_e1m1 -frames 1500
pack "$work/saveload/game/parity.sav" "$gold/plays/saveload/parity.sav.gz"

# demos: ours are recorded first, then all are played back
for d in "1 666" "2 15" "3 999"; do
  set -- $d
  play "demo$1" 100 -protocol "$2" -frames 1300
  pack "$work/demo$1/game/parity$1.dem" "$gold/demos/parity$1.dem.gz"
  mkdir -p "$work/p$1/game"
  cp "$work/demo$1/game/parity$1.dem" "$work/p$1/game/"
  run "$work/p$1" -demo "parity$1" -frames 30000 -detail 10,300
  run "$work/q$1" -demo "demo$1" -frames 30000 -detail 10,300
  for f in trace detail; do
    pack "$work/p$1/$f.txt" "$gold/demos/parity$1.$f.txt.gz"
    pack "$work/q$1/$f.txt" "$gold/demos/demo$1.$f.txt.gz"
  done
done

# every map, 200 frames standing still at skill 1
{
  echo "# 200 frames standing still, skill 1, seed 1, protocol 666. Hashes: SHA-256 of the M and S lines, and of the C and N lines."
  echo "# map edicts_at_start server client"
  for f in "$data"/maps/*.bsp ${MORE:+"$MORE"/maps/*.bsp}; do
    m=$(basename "$f" .bsp)
    case $m in b_*) continue ;; esac
    case $m in start|lq_e1m1|lq_e1m3|lq_e2m4) detail=0-3,50 ;; *) detail= ;; esac
    if ! run "$work/map" -map "$m" -frames 200 -detail "$detail"; then echo "$m failed"; continue; fi
    t=$work/map/trace.txt
    echo "$m $(awk '$1 == "M" { print $4; exit }' "$t") $(grep '^[MS]' "$t" | sha256sum | cut -c1-16) $(grep '^[CN]' "$t" | sha256sum | cut -c1-16)"
    pack "$t" "$gold/maps/$m.trace.txt.gz"
    pack "$work/map/clc.txt" "$gold/maps/$m.clc.txt.gz"
    [ -z "$detail" ] || for x in detail calls; do pack "$work/map/$x.txt" "$gold/maps/$m.$x.txt.gz"; done
  done
} > "$gold/maps/table.txt"

# single functions
mkdir -p "$work/o"
printf '0 oracle_edicts %s/start_0.txt\n150 oracle_edicts %s/start_150.txt\n' "$work/o" "$work/o" > "$work/o.script"
run "$work/o1" -map start -frames 151 -script "$work/o.script"
printf '10 oracle %s\n' "$work/o" > "$work/o.script"
run "$work/o2" -map lq_e1m1 -frames 11 -script "$work/o.script"
for f in "$work"/o/*; do pack "$f" "$gold/oracle/$(basename "$f").gz"; done
du -sh "$gold"
