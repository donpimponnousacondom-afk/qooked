#!/usr/bin/env bash
# Would tools/check.sh notice? Plants one fault for each kind of part, each into a copy of the checkout of its own, and wants that part to go
# wrong there. For a check that has gone blind looks like a good one.
#
#   tools/ci/spoil.sh [-j N] [PART...]       the parts of the table below, by default all. N at a time, by default 3
#
# Run it after a change in tools/check.sh, tools/ci/parts.sh or a script that they call. It takes about ten minutes. The copies lie in
# build/spoil and are gone afterwards, but for the logs: build/spoil/PART.log says how the fault showed.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
root=$PWD

# The part that has to go wrong, the file with the fault, and what sed does to that file.
faults=(
  'types|pkg/q/src/crc.blood|$a\fn planted() -> u32 { "this is no number" }'
  'scripts|tools/get-skies.sh|$a\cd "$somewhere"'
  'shaders|pkg/gpu/test/add.comp|s/p\.mul \+ i;/p.mul + i + 1;/'
  'c|pkg/plat/src/shim.c|$a\static int nobody_reads_this;'
  'quakec|qc/chainsaw.qc|s/vol = 0\.7;/vol = 0.6;/'
  'test-base|pkg/q/src/crc.blood|s/0x1021/0x1022/'
  'build-film|app/src/film.blood|s/^pub fn main\(\) -> u8 \{/&\n    let planted: u32 = "this is no number"/'
  'linux|app/src/main.blood|s,^usage: qooked \[options\],usage: /home/somebody/qooked [options],'
  'windows|pkg/plat/src/windows.c|s,/SUBSYSTEM:WINDOWS,/SUBSYSTEM:CONSOLE,'
  'parity|pkg/q/src/cvar.blood|s/"sv_friction", "4"/"sv_friction", "5"/'
  'demos|pkg/cl/src/parse.blood|s/t < 1\.0e8/t < 1.0/'
  'campaign|pkg/sv/src/builtins.blood|s/changelevel \$\{sv\.vm\.gs\(progs\.OFS_PARM0\)\}/changelevel start/'
  'network-1|pkg/sv/src/main_send.blood|s/message\.short\(frags\.to_i32\(\)\)/message.short(frags.to_i32() + 1)/'
  'keys-play|app/src/play.blood|s/print\("Wrote /print("Lost /'
  'wine-server|pkg/plat/src/windows.c|s/InterlockedExchange\(&told, 1\)/InterlockedExchange(\&told, 0)/'
  'draw|pkg/gpu/c/image.c|s/\.usage = VK_IMAGE_USAGE_TRANSFER_SRC_BIT \| /.usage = /'
)

jobs=3 wanted=()
while [ $# -gt 0 ]; do
  case $1 in
    -j) jobs=$2; shift ;;
    -*) sed -n '2,/^set /s/^# \{0,1\}//p' "$0" | sed '$d' >&2; exit 64 ;;
    *) wanted+=("$1") ;;
  esac
  shift
done

place=$root/build/spoil
mkdir -p "$place"
one() { # PART FILE SED: says what happened, and fails if the part did not go wrong
  local part=$1 file=$2 how=$3 copy=$place/$1 code=0 start=$SECONDS name
  rm -rf "${copy:?}"
  mkdir "$copy"
  # Links to the files cost no room. What changes a file in a copy makes a new one: sed here, and the scripts that write shaders and programs.
  shopt -s dotglob
  for name in *; do
    case $name in .git | .blood | build | dist | out) ;; .deps) mkdir "$copy/.deps"; cp -al .deps/{downloads,lint,qcc,quakespasm} "$copy/.deps/" ;; *) cp -al "$name" "$copy/" ;; esac
  done
  cp "$file" "$copy/$file.new"
  sed -i -E "$how" "$copy/$file.new"
  if cmp -s "$file" "$copy/$file.new"; then echo "GONE     $part: there is no place for its fault in $file any more"; rm -rf "${copy:?}"; return 1; fi
  mv "$copy/$file.new" "$copy/$file"
  (cd "$copy" && tools/check.sh -j 2 "$part") > "$place/$part.log" 2>&1 || code=$?
  rm -rf "${copy:?}"
  if [ $code = 1 ] && grep -q "^WRONG *$part " "$place/$part.log"; then echo "noticed  $part, after $((SECONDS - start)) s"; return; fi
  echo "MISSED   $part ends with $code, see build/spoil/$part.log"
  return 1
}

bad=0 running=0 kinds=' '
for line in "${faults[@]}"; do
  IFS='|' read -r part file how <<< "$line"
  kinds+="${part%%-*} "
  case " ${wanted[*]-} " in '  ' | *" $part "* | *" ${part%%-*} "*) ;; *) continue ;; esac
  if [ $running -ge "$jobs" ]; then wait -n || bad=1; running=$((running - 1)); fi
  one "$part" "$file" "$how" &
  running=$((running + 1))
done
while [ $running -gt 0 ]; do wait -n || bad=1; running=$((running - 1)); done

# A new kind of part needs a fault as well. The hints of Blood's linter are only for information.
for kind in $(tools/check.sh --list | grep -v -e '(by name)$' -e '^hints ' | cut -d' ' -f1 | sed 's/-.*//' | sort -u); do
  [[ $kinds == *" $kind "* ]] || { echo "MISSED   nobody plants a fault for the parts $kind"; bad=1; }
done
if [ $bad = 0 ]; then echo "tools/check.sh notices every fault."; fi
exit $bad
