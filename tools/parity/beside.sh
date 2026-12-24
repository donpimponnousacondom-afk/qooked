#!/usr/bin/env bash
# Runs the same play in the C reference and in the port and names the first difference. Build both first:
#   tools/parity/build.sh; blood build qooked.headless.main --release -o build/headless
#   tools/parity/beside.sh <work folder> play <name> <frames> -map lq_e1m1 -skill 2     a script of tools/parity/scripts
#   tools/parity/beside.sh <work folder> demo <name>                                    a demo of the game
#   tools/parity/beside.sh <work folder> random <seed> <frames>                         a random play on every map
# The field of the weapon is left out: C counts the static entities near the eye in it.
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); root=$(cd "$here/../.." && pwd); cd "$root"
work=$1 kind=$2; shift 2
data=$(readlink -f data); full=${data%/*}/full
[ -d "$full/id1/maps" ] && export MORE=$full/id1
both() {   # <frames> <options for both>
  local frames=$1 a; shift
  rm -rf "$work/c" "$work/b"; mkdir -p "$work/b/game"
  "$here/run.sh" "$work/c" -frames "$frames" "$@"
  local mine=(); for a in "$@"; do case $a in -[a-z]*) mine+=("-$a") ;; *) mine+=("$a") ;; esac; done
  timeout 300 build/headless -basedir "$full" --parity --quiet --save-dir "$work/b/game" --frames "$frames" --trace "$work/b/trace.txt" "${mine[@]}" > "$work/b/log.txt" 2>&1 || true
  python3 -I "$here/compare.py" "$work/c/trace.txt" "$work/b/trace.txt" --only SMCN --skip gun | head -6 || true
}
case $kind in
  play) name=$1 frames=$2; shift 2; both "$frames" "$@" -script "$here/scripts/$name.txt" ;;
  demo) both 30000 -demo "$1" ;;
  random)
    seed=$1 frames=$2
    for f in "$data"/maps/*.bsp ${MORE:+"$MORE"/maps/*.bsp}; do
      m=$(basename "$f" .bsp); case $m in b_*) continue ;; esac
      seed=$((seed + 1)); mkdir -p "$work"; python3 -I "$here/random_play.py" "$seed" "$frames" > "$work/$m.txt"
      echo "$m, seed $seed: $(both "$frames" -map "$m" -skill $((seed % 4)) -script "$work/$m.txt")"
    done ;;
esac
