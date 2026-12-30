#!/usr/bin/env bash
# Tests of tools/check.sh, with parts that only pretend. Does a fault show, does everything else go on, does it say what is missing, and does
# nothing stay behind? And of tools/deps/fetch.sh: does it take only the right file?
#
#   tools/ci/check-tests.sh FOLDER      FOLDER is for scratch files
set -uo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.." || exit 1
work=$(mkdir -p "${1:?see the top of this file}" && cd "$1" && pwd) || exit 1
bad=0 tests=0

cat > "$work/parts.sh" <<'PARTS'
# shellcheck shell=bash
part fine 1 "" "" "goes well"
do_fine() { echo "all is well"; }
part sad 1 "" "" "goes wrong in the middle"
do_sad() { echo "this went wrong"; false; echo "and this never comes"; }
part child 1 "sad" "" "needs one that goes wrong"
do_child() { echo child; }
part grandchild 1 "fine child" "" "needs one that needs one that goes wrong"
do_grandchild() { echo grandchild; }
part kind-a 1 "" "" "one of two, and keeps a picture"
part kind-b 1 "fine" "" "the other"
do_kind() { echo "this is $1"; [ "$1" != a ] || echo picture > "$here/picture.png"; }
part noted 1 "" "" "has something to say"
do_noted() { echo "note: only at the second try"; }
part needy 1 "" "teapot kettle" "needs things that nobody has" by-name
do_needy() { echo needy; }
part slow 1 "" "" "never ends" by-name
do_slow() { sleep 543.21 & echo $! > "$here/pid"; wait; }
part long-a 1 "" "" "two seconds" by-name
part long-b 1 "" "" "two seconds" by-name
do_long() { sleep 2; }
# Two that open the same port at the same time, and one that is not cut off from the network.
part port-a 1 "" "" "takes a port" by-name
part port-b 1 "" "" "takes the same port" by-name
do_port() { python3 -I -c 'import socket, time; s = socket.socket(); s.bind(("127.0.0.1", 26000)); time.sleep(1)'; readlink /proc/self/ns/net > "$here/network"; }
part online 1 "" "" "needs the network" "by-name online"
do_online() { readlink /proc/self/ns/net > "$here/network"; }
has() { return 1; }
from() { case $1 in teapot) echo "package tea" ;; *) echo "tools/deps/kettle.sh" ;; esac; }
PARTS

check() { # CODE [ARGUMENT...]: runs those parts and wants this exit code. What it says is in $said
  local want=$1 code=0
  shift
  tests=$((tests + 1))
  said=$(PARTS="$work/parts.sh" LIMIT="${LIMIT:-60}" tools/check.sh -o "$work/out" "$@" 2>&1) || code=$?
  [ $code = "$want" ] || wrong "check.sh $* ends with $code instead of $want"
}
wrong() { echo "WRONG: $1"; sed 's/^/    /' <<< "$said"; bad=1; }
says() { grep -qE -- "$1" <<< "$said" || wrong "it does not say: $1"; }
silent() { ! grep -qE -- "$1" <<< "$said" || wrong "it says: $1"; }
kept() { # FILES: exactly these stay, in the order of the alphabet
  local has
  has=$(cd "$work/out" && find . -type f ! -name .check | sort | paste -sd' ')
  [ "$has" = "$1" ] || wrong "it keeps ${has:-nothing} instead of ${1:-nothing}"
}
goes_on() { kill -0 "$(cat "$work/out/slow/pid")" 2> /dev/null; }

check 0 fine
says '^ok +fine +[0-9]+ s$'
says '^All good: 1 part, after'
silent sad
kept ""

check 1 -j 3
says '^ok +fine '
says '^WRONG +sad +[0-9]+ s +exit code 1, see .*/sad\.log$'
says '^not run +child +because of sad$'
says '^not run +grandchild +because of child$'
says '^ok +kind-b '
says '^ok +noted +[0-9]+ s +only at the second try$'
says '^this went wrong$'
silent 'never comes|needy|slow'
says '^4 good, 1 wrong \(sad\), 2 not run'
kept "./kind-a/picture.png ./sad.log"

check 1 grandchild        # what it needs comes along
says '^4 parts'
says '^WRONG +sad '
check 0 kind              # and nothing is kept from the last time
says '^ok +fine '
kept "./kind-a/picture.png"
check 0 --do kind-a
says '^this is a$'

check 69 fine needy
says '^  teapot +package tea +for needy$'
says 'sudo apt install tea$'
says 'tools/deps/kettle\.sh'
silent '^ok'

check 0 -x sad -x child -x grandchild
says '^Left out: sad child grandchild\.$'
says '^ok +kind-a '
silent 'WRONG|not run'
check 1 -x sad child      # what somebody needs cannot be left out
says '^WRONG +sad '
check 0 -x kind-a kind
says '^ok +kind-b '
silent 'kind-a +'

check 64 nobody
check 64 -x nobody
check 64 -j none
tests=$((tests + 1))
mkdir -p "$work/foreign"
echo mine > "$work/foreign/letter"
said=$(PARTS="$work/parts.sh" tools/check.sh -o "$work/foreign" fine 2>&1) && wrong "it takes a folder that belongs to somebody else"
[ -s "$work/foreign/letter" ] || wrong "it has emptied a folder that belongs to somebody else"

LIMIT=1 check 1 slow
says '^WRONG +slow +[0-9]+ s +stopped after 1 seconds'
if goes_on; then wrong "a part that was stopped goes on"; fi

start=$SECONDS
check 0 -j 2 long
[ $((SECONDS - start)) -lt 4 ] || wrong "two parts do not run side by side"
start=$SECONDS
check 0 -j 1 long
[ $((SECONDS - start)) -ge 4 ] || wrong "two parts run at once although only one may"

if [ "$(tools/ci/alone.sh ip -o link 2> /dev/null | wc -l)" != 1 ]; then echo "This computer allows no network for each part, so that is not tested."
else
  check 0 -j 2 port online
  networks=$(cat "$work"/out/{port-a,port-b,online}/network | sort -u | wc -l)
  [ "$networks" = 3 ] || wrong "three parts have $networks networks"
  [ "$(cat "$work/out/online/network")" = "$(readlink /proc/self/ns/net)" ] || wrong "a part that needs the network does not get it"
  # Two X servers that both call themselves :0 would share the socket there, and the windows of one part would open on the other's.
  [ "$(tools/ci/alone.sh stat -c %d /tmp/.X11-unix)" != "$(stat -c %d /tmp)" ] || wrong "two parts share the folder for the sockets of X servers"
fi

# Whoever stops it stops everything.
tests=$((tests + 1))
PARTS="$work/parts.sh" tools/check.sh -o "$work/out" slow > "$work/said" 2>&1 & pid=$!
for _ in $(seq 100); do if [ -s "$work/out/slow/pid" ]; then break; fi; sleep 0.1; done
kill -TERM $pid
wait $pid && wrong "it was stopped and calls that good"
said=$(cat "$work/said")
says 'stopped'
for _ in $(seq 50); do goes_on || break; sleep 0.1; done
if goes_on; then wrong "a part goes on after check.sh was stopped"; fi

# The real parts: every group of tests, every play with keys and every trial with Wine is one of them, both halves of the network games together are all of them, and
# whatever is missing on a computer, there is a word about where to get it.
tests=$((tests + 1))
said=$(tools/check.sh --list 2>&1) || wrong "check.sh --list fails"
for g in $(tools/ci/tests.sh --list | cut -d: -f1); do says "^test-$g "; done
for k in $(tools/play-check.sh --list); do says "^keys-$k "; done
for k in $(tools/windows/try.sh --list); do says "^wine-$k "; done
halves=$(for k in $(sed -nE 's/^network-([0-9]+) .*/\1/p' <<< "$said"); do PART=$k/$(grep -c '^network-' <<< "$said") tools/mpcheck.sh --list; done | sort)
[ "$halves" = "$(tools/mpcheck.sh --list | sort)" ] || wrong "not every network game is in one part, or one is in two"
# shellcheck disable=SC2016 # another shell reads this
said=$(bash -c 'part() { t+=" $4"; }; . tools/ci/parts.sh; for x in $t; do [ "$(from "$x")" != unknown ] || echo "$x"; done')
[ -z "$said" ] || wrong "parts.sh does not say who has these things"

fetch() { # CODE NAME SHA256
  local code=0
  tests=$((tests + 1))
  said=$(DOWNLOADS=$work/downloads tools/deps/fetch.sh "$2" "$3" https://127.0.0.1:1/nothing 2> /dev/null) || code=$?
  [ $code = "$1" ] || wrong "fetch.sh $2 ends with $code instead of $1"
}
mkdir -p "$work/downloads"
echo right > "$work/downloads/file"
sum=$(sha256sum < "$work/downloads/file")
fetch 0 file "${sum%% *}"
[ "$said" = "$work/downloads/file" ] || wrong "fetch.sh names another file"
echo wrong > "$work/downloads/file"
fetch 1 file "${sum%% *}"
[ -z "$said" ] || wrong "fetch.sh names a file that is not the right one"

[ $bad = 0 ] && echo "check.sh and fetch.sh do as they should: $tests tests"
exit $bad
