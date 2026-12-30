#!/usr/bin/env bash
# Starts an unpacked Qooked as a player does, in a window on an X server of its own, looks at it and closes it.
#
#   tools/release/try.sh GAME OUT [OPTION ...]
#
# GAME is the folder from the archive, OUT gets the pictures and game.log, OPTION goes to the game. Without a map the game
# shows its demos. Passes if it finds data and graphics, plays, draws, saves the settings in its own folder, leaves nothing in the home
# folder, and ends well when its window is closed. own-folder.sh looks closer at what it writes.
# Needs Xvfb, and ImageMagick or ffmpeg.
#
#   LOAD=240   seconds it may take until the demo runs    PLAY=60   seconds it plays before the last picture
set -euo pipefail
game=$(cd "$1" && pwd) out=$2
shift 2
mkdir -p "$out"
out=$(cd "$out" && pwd)
save=$game/player/id1
# A new player, whose home folder has nothing in it.
unset XDG_DATA_HOME XDG_CACHE_HOME XDG_CONFIG_HOME
HOME=$(mktemp -d "$out/home.XXXXXX")
export HOME
fail() { echo "try.sh: $1" >&2; tail -30 "$out/game.log" >&2 || true; exit 1; }

version=$("$game/qooked" --version)
echo "$version"
Xvfb -displayfd 3 -screen 0 1280x720x24 -nolisten tcp 3> "$out/display" 2> /dev/null &
xserver=$!
pid=''
trap 'kill $pid $xserver 2> /dev/null || true; rm -rf "$HOME"' EXIT
for _ in $(seq 100); do if [ -s "$out/display" ]; then break; fi; sleep 0.1; done
DISPLAY=:$(cat "$out/display")
export DISPLAY
rm "$out/display"

# Small, because the processor draws. Everything else is as the player gets it.
"$game/qooked" -window -width 640 -height 360 "$@" > "$out/game.log" 2>&1 &
pid=$!
alive() { kill -0 $pid 2> /dev/null; }
# What the server tells a player at the start of every map, in a demo too.
for ((s = 0; s < ${LOAD:-240}; s++)); do
  if grep -q 'LibreQuake Version' "$out/game.log"; then break; fi
  alive || fail "the game ended by itself"
  sleep 1
done
grep -q 'LibreQuake Version' "$out/game.log" || fail "no demo runs after ${LOAD:-240} seconds"
echo "The demo runs after $s seconds."
sleep "${PLAY:-60}"
alive || fail "the game ended while it played"
if command -v import > /dev/null; then import -window root "$out/window.png"
else ffmpeg -loglevel error -y -f x11grab -video_size 1280x720 -i "$DISPLAY" -frames:v 1 "$out/window.png" < /dev/null; fi
# A black screen is a very small file.
[ "$(stat -c %s "$out/window.png")" -gt 25000 ] || fail "the window shows nothing"

kill -TERM $pid
for _ in $(seq 60); do alive || break; sleep 0.5; done
if alive; then kill -KILL $pid; fail "it does not end"; fi
code=0
wait $pid || code=$?
[ $code = 0 ] || fail "it ended with exit code $code"
[ -s "$save/config.cfg" ] || fail "it saved no settings in $save"
left=$(cd "$HOME" && find . -mindepth 1)
[ -z "$left" ] || fail "it left files in the home folder: $left"
grep -E '^(Window|.*(with|without) ray tracing)' "$out/game.log" || true
echo "It starts, plays, draws, saves its settings in its own folder and ends."
