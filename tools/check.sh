#!/usr/bin/env bash
# Everything that has to pass before a change goes into main, on this computer: types, scripts, shaders, C and QuakeC, all tests, the comparison
# with the C program, network games with it, the game played with real keys in a window, the one for Windows with Wine, and pictures drawn by
# the processor.
#
#   tools/check.sh [-j N] [-o FOLDER] [-x PART]... [PART...]
#   tools/check.sh --list           the parts, and what each of them looks at
#   tools/check.sh --do PART        one part alone, right here, with all that it says: for finding out what is wrong. What it needs, such as a
#                                   program, has to be there from the last time
#
#   PART        its name, or the beginning of several: `test` means test-base, test-server and so on. Without one it runs all, except the few
#               that --list marks with "by name". What a part needs, such as a program to be built, comes along by itself
#   -x PART     not this one, or not those that begin so. The last line says that it was left out
#   -j N        so many parts at the same time. By default a third of the processors, and one for every 4 GB of free memory
#   -o FOLDER   for logs and pictures, by default out/check. It is emptied first. NAME.log is there only if the part NAME went wrong; the folder
#               NAME holds what the part itself keeps, for example pictures. Look at them
#
#   LIMIT=1800  seconds that a part may take. After that it is stopped, and that is wrong too
#
# Every part has one line, with its time. The exit code is 0 only if all were good. 69: something is missing on this computer; it says so before
# anything runs, with the package of Debian that has it.
# Everything is compiled anew, because Blood 0.0.22 can link old code after a small change (anomalyco/blood#2519).
# The parts themselves are in tools/ci/parts.sh.
#
# It takes some minutes and much of the computer. On one that others use too: CAP_MB=12000 CAP_TASKS=2000 tools/heavy tools/check.sh -j 2
set -euo pipefail
self=$(readlink -f "${BASH_SOURCE[0]}")
cd "$(dirname "$self")/.."
root=$PWD
usage() { sed -n '2,/^set /s/^# \{0,1\}//p' "$self" | sed '$d'; }
stop() { echo "check.sh: $1" >&2; exit 64; }

# What there is to do. parts.sh calls `part` for each, and its functions do the work.
names=()
declare -A seconds needs things about ways
part() { # NAME SECONDS "PARTS THAT IT NEEDS" "THINGS THAT IT NEEDS" "WHAT IT LOOKS AT" ["by-name", "online" or both: it runs only when it is named, it needs the network]
  names+=("$1")
  seconds[$1]=$2 needs[$1]=$3 things[$1]=$4 about[$1]=$5 ways[$1]=" ${6:-} "
}
by_name() { [[ ${ways[$1]} == *" by-name "* ]]; }
# shellcheck source=tools/ci/parts.sh
. "${PARTS:-tools/ci/parts.sh}"
# `test-base` is done by do_test with the word base, `types` by do_types.
width=16
for n in "${names[@]}"; do
  declare -F "do_${n%%-*}" > /dev/null || stop "nobody does the part $n"
  if [ ${#n} -gt $width ]; then width=${#n}; fi
done

out=out/check jobs='' only='' wanted=() without=()
while [ $# -gt 0 ]; do
  case $1 in
    -h | --help) usage; exit 0 ;;
    --list)
      for n in "${names[@]}"; do printf "%-${width}s %s%s\n" "$n" "${about[$n]}" "$(by_name "$n" && echo ' (by name)')"; done
      exit 0 ;;
    --do) only=${2:-}; [ -n "${seconds[$only]:-}" ] || stop "there is no part \"$only\", see --list"; shift ;;
    -j) jobs=${2:-}; [[ $jobs =~ ^[1-9][0-9]*$ ]] || stop "-j needs a number"; shift ;;
    -j*) jobs=${1#-j}; [[ $jobs =~ ^[1-9][0-9]*$ ]] || stop "-j needs a number" ;;
    -o) out=${2:-}; [ -n "$out" ] || stop "-o needs a folder"; shift ;;
    -x) without+=("${2:-}"); shift ;;
    -*) stop "I do not know the option $1, see --help" ;;
    *) wanted+=("$1") ;;
  esac
  shift
done

# No part may open a window on the desktop of whoever calls this. Those that need a screen make one for themselves.
unset DISPLAY WAYLAND_DISPLAY
if [ -z "${PART_FOLDER:-}" ]; then
  mkdir -p "$out"
  out=$(cd "$out" && pwd)
  [ -z "$(ls -A "$out")" ] || [ -f "$out/.check" ] || stop "$out holds other things, name an empty or a new folder"   # it will be emptied
  : > "$out/.check"
fi
if [ -n "$only" ]; then
  # shellcheck disable=SC2034 # for the parts
  here=${PART_FOLDER:-$out/$only}
  unset PART_FOLDER   # nothing that a part starts is this part
  mkdir -p "$here"
  "do_${only%%-*}" "$(sed -n 's/^[^-]*-//p' <<< "$only")"
  exit
fi

# Which parts, with all that they need, each once.
declare -A chosen
choose() { # NAME WHY
  local n
  if [ -n "${chosen[$1]:-}" ]; then return; fi
  [ -n "${seconds[$1]:-}" ] || stop "$2 needs $1, but there is no such part"
  chosen[$1]=yes
  for n in ${needs[$1]}; do choose "$n" "$1"; done
}
unwanted() { # NAME
  local w
  for w in ${without[@]+"${without[@]}"}; do case $1 in "$w" | "$w"-*) return 0 ;; esac; done
  return 1
}
for n in "${names[@]}"; do
  if [ ${#wanted[@]} = 0 ] && ! by_name "$n" && ! unwanted "$n"; then choose "$n" check.sh; fi
done
for w in ${wanted[@]+"${wanted[@]}"} ${without[@]+"${without[@]}"}; do
  found=
  for n in "${names[@]}"; do case $n in "$w" | "$w"-*) found=yes ;; esac; done
  [ -n "$found" ] || stop "there is no part \"$w\", see --list"
done
for w in ${wanted[@]+"${wanted[@]}"}; do
  for n in "${names[@]}"; do case $n in "$w" | "$w"-*) if ! unwanted "$n"; then choose "$n" "$w"; fi ;; esac; done
done
todo=()
for n in "${names[@]}"; do if [ -n "${chosen[$n]:-}" ]; then todo+=("$n"); fi; done

# What is missing here? All of it at once, and before anything runs.
declare -A lacks
order=()
for n in "${todo[@]}"; do
  for t in ${things[$n]}; do
    if [ -n "${lacks[$t]:-}" ]; then lacks[$t]+=" $n"
    elif ! has "$t"; then lacks[$t]=$n; order+=("$t"); fi
  done
done
if [ ${#order[@]} -gt 0 ]; then
  packages=() scripts=()
  echo "This computer lacks something, so nothing has begun:"
  for t in "${order[@]}"; do
    where=$(from "$t")
    printf '  %-22s %-46s for %s\n' "$t" "$where" "$(cut -c1-60 <<< "${lacks[$t]}")"
    case $where in "package "*) packages+=("${where#package }") ;; *) scripts+=("$where") ;; esac
  done
  [ ${#packages[@]} = 0 ] || echo "On Debian and Ubuntu: sudo apt install $(printf '%s\n' "${packages[@]}" | sort -u | xargs)"
  [ ${#scripts[@]} = 0 ] || echo "tools/deps/all.sh fetches everything that no package has."
  exit 69
fi

if [ -z "$jobs" ]; then
  jobs=$(($(nproc) / 3)) free=$(awk '/^MemAvailable/ { print int($2 / 4194304) }' /proc/meminfo)
  if [ "$free" -lt "$jobs" ]; then jobs=$free; fi
  if [ "$jobs" -lt 1 ]; then jobs=1; fi
fi
find "$out" -mindepth 1 ! -name .check -delete

# The end comes soonest if that begins first which takes longest, together with all that waits for it.
declare -A rank
weigh() { # NAME: sets rank[NAME]
  local n most=0
  if [ -n "${rank[$1]:-}" ]; then return; fi
  for n in "${todo[@]}"; do
    case " ${needs[$n]} " in *" $1 "*) weigh "$n"; if [ "${rank[$n]}" -gt $most ]; then most=${rank[$n]}; fi ;; esac
  done
  rank[$1]=$((seconds[$1] + most))
}
for n in "${todo[@]}"; do weigh "$n"; done
mapfile -t todo < <(for n in "${todo[@]}"; do echo "${rank[$n]} $n"; done | sort -s -rnk1,1 | cut -d' ' -f2)

declare -A state process began
running=0 good=0 wrong=() left=()
end() { # whatever still runs ends too, with all that it has started
  local pid
  trap - EXIT
  for pid in "${!process[@]}"; do kill -TERM -- "-$pid" 2> /dev/null || true; done
  wait
}
trap end EXIT
trap 'echo "check.sh: stopped"; exit 130' INT TERM HUP
line() { printf "%-8s %-${width}s %5s   %s\n" "$@" | sed 's/ *$//'; }

count() { if [ "$1" = 1 ]; then echo "1 part"; else echo "$1 parts"; fi; }
echo "$(count ${#todo[@]}), $jobs at a time. What goes wrong leaves its log in ${out#"$root"/}."
while :; do
  for n in "${todo[@]}"; do
    if [ $running -ge "$jobs" ]; then break; fi
    if [ -n "${state[$n]:-}" ]; then continue; fi
    ready=yes
    for need in ${needs[$n]}; do
      case ${state[$need]:-} in
        good) ;;
        wrong) state[$n]=wrong left+=("$n"); line "not run" "$n" "" "because of $need"; ready=; break ;;
        *) ready= ;;
      esac
    done
    if [ -z "$ready" ]; then continue; fi
    mkdir "$out/$n"
    # With a network of its own, for many parts open the same port. And as a group of its own, which `timeout` makes, so that all of it can be stopped.
    alone=(tools/ci/alone.sh)
    if [[ ${ways[$n]} == *" online "* ]]; then alone=(); fi
    PART_FOLDER=$out/$n timeout -k 20 "${LIMIT:-1800}" ${alone[@]+"${alone[@]}"} "$self" --do "$n" > "$out/$n.log" 2>&1 < /dev/null &
    process[$!]=$n state[$n]=runs began[$n]=$SECONDS running=$((running + 1))
  done
  if [ $running = 0 ]; then
    # What waited for a part that was not run comes in the next round.
    for n in "${todo[@]}"; do if [ -z "${state[$n]:-}" ]; then continue 2; fi; done
    break
  fi
  code=0
  wait -n -p ended "${!process[@]}" || code=$?
  n=${process[$ended]} running=$((running - 1))
  unset "process[$ended]"
  # A part may have something to say although it was good.
  note=$(sed -n 's/^note: //p' "$out/$n.log" | sed -n '$p')
  if [ $code = 0 ]; then
    state[$n]=good good=$((good + 1))
    line ok "$n" "$((SECONDS - began[$n])) s" "$note"
    rm "$out/$n.log"
  else
    state[$n]=wrong wrong+=("$n")
    [ $code != 124 ] || note="stopped after ${LIMIT:-1800} seconds"
    line WRONG "$n" "$((SECONDS - began[$n])) s" "${note:-exit code $code}, see ${out#"$root"/}/$n.log"
  fi
  rmdir "$out/$n" 2> /dev/null || true   # it left nothing
done

for n in ${wrong[@]+"${wrong[@]}"}; do
  echo
  echo "== $n, the end of its log:"
  tail -n 25 "$out/$n.log"
done
echo
[ ${#without[@]} = 0 ] || echo "Left out: ${without[*]}."
if [ ${#wrong[@]} = 0 ]; then echo "All good: $(count $good), after $SECONDS seconds."; exit 0; fi
echo "$good good, ${#wrong[@]} wrong (${wrong[*]}), ${#left[@]} not run, after $SECONDS seconds."
exit 1
