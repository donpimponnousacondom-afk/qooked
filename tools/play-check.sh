#!/bin/bash
# Plays Qooked the way a person does, with real keys on a private X display, and says what went wrong.
#
#   tools/shaders.sh; blood build --release -o build/qooked && tools/capped tools/play-check.sh OUT_DIR [play|net|bare]...
#
# Three parts, by default all of them, side by side:
#   play   the menu, a new game, walking, shooting, the chainsaw, saving, loading, the console, another map, window sizes,
#          fullscreen, a picture, quitting; with sound and with the validation layer of Vulkan
#          then a second start: the settings are still there, and SIGTERM
#   net    a dedicated server on the terminal and a player who joins it
#   bare   without display, sound, Vulkan and game data, and the words for wrong options
# Needs Xvfb, xdotool, openbox, ffmpeg and lavapipe. Pictures and logs stay in OUT_DIR: look at them.
set -u
root=$(cd "$(dirname "$0")/.." && pwd)
out=$(mkdir -p "$1" && cd "$1" && pwd)
shift
parts=("$@")
[ $# -gt 0 ] || parts=(play net bare)
bin=$root/build/qooked
export QOOKED_DATA=${QOOKED_DATA:-$(readlink -f "$root/data/../full" 2>/dev/null)}
[ -d "$QOOKED_DATA/id1" ] || { echo "play-check: set QOOKED_DATA to the folder that holds id1" >&2; exit 2; }
[ -x "$bin" ] || { echo "play-check: build build/qooked first" >&2; exit 2; }
export VK_DRIVER_FILES=${VK_DRIVER_FILES:-/usr/share/vulkan/icd.d/lvp_icd.json}
unset WAYLAND_DISPLAY
cd "$root"
map=${MAP:-lq_e1m1}   # e1m1 with the data of the original

pids=() bad=0
stop() { for p in "${pids[@]}"; do kill "$p" 2>/dev/null; done; }
trap stop EXIT
wrong() { echo "WRONG ($part): $*"; bad=1; }
ok() { echo "ok ($part): $*"; }
xd() { timeout 5 xdotool "$@"; sleep 0.12; }

desk() { # NUMBER: a private screen with a window manager
  export DISPLAY=:$1 SDL_VIDEO_DRIVER=x11
  Xvfb ":$1" -screen 0 1024x640x24 -nolisten tcp -noreset > "$here/xvfb.log" 2>&1 < /dev/null & pids+=($!)
  for _ in $(seq 80); do timeout 2 xdotool getdisplaygeometry > /dev/null 2>&1 && break; sleep 0.1; done
  openbox > "$here/openbox.log" 2>&1 < /dev/null & pids+=($!)
  sleep 0.5
}
snap() { timeout 10 ffmpeg -loglevel error -y -f x11grab -video_size 1024x640 -i "$DISPLAY" -frames:v 1 "$here/$1.png" < /dev/null; }
seen=0
start() { # ARGS...: the game, its terminal goes to $log
  log=$here/$1.txt seen=0
  shift
  timeout 300 "$bin" "$@" > "$log" 2>&1 < /dev/null & run=$!
  pids+=($run)
}
await() { # TEXT SECONDS: until a new line of the log has it
  local n line
  for ((n = 0; n < ${2:-20} * 10; n++)); do
    line=$(tail -n +$((seen + 1)) "$log" | grep -nE -m1 -- "$1" | cut -d: -f1)
    if [ -n "$line" ]; then seen=$((seen + line)); return 0; fi
    kill -0 "$run" 2>/dev/null || { wrong "the game ended while waiting for: $1"; return 1; }
    sleep 0.1
  done
  wrong "never said: $1"
  return 1
}
drawn() { # until there is more than a black window: lavapipe compiles every shader when it is first used, for up to a minute
  local n
  for ((n = 0; n < 150; n++)); do
    snap "$1"
    [ "$(stat -c %s "$here/$1.png" 2>/dev/null || echo 0)" -gt 25000 ] && return 0
    kill -0 "$run" 2>/dev/null || { wrong "the game ended before its first picture"; return 1; }
    sleep 1
  done
  wrong "the window stays black"
  return 1
}
window() {
  local n
  for ((n = 0; n < 200; n++)); do
    win=$(timeout 2 xdotool search --onlyvisible --name '^Qooked' 2>/dev/null | head -1)
    [ -n "$win" ] && { xd windowactivate "$win"; return 0; }
    sleep 0.1
  done
  wrong "no window"
  return 1
}
finish() { # CODE: waits for the end of the game
  local n code
  for ((n = 0; n < 200; n++)); do kill -0 "$run" 2>/dev/null || break; sleep 0.1; done
  kill -0 "$run" 2>/dev/null && { wrong "it does not end"; kill "$run"; }
  wait "$run"; code=$?
  [ $code = "$1" ] && ok "exit code $code" || wrong "exit code $code instead of $1"
}
line() { # a line in the console, which opens for it and closes again
  xd key grave
  timeout 10 xdotool type --delay 25 -- "$1"
  xd key Return
  xd key grave
}
game() { echo "$XDG_DATA_HOME/qooked/id1"; }
saved() { # KEY of the player in quick.sav
  python3 -I - "$(game)/quick.sav" "$1" <<'P'
import re, sys
text = open(sys.argv[1], encoding='latin-1').read()
for block in re.findall(r'\{(.*?)\n\}', text, re.S):
    d = dict(re.findall(r'"([^"]*)" "([^"]*)"', block))
    if d.get('classname') == 'player': print(d.get(sys.argv[2], '')); break
P
}
save() { rm -f "$(game)/quick.sav"; xd key F6; await 'done\.|Saving game' 15; for _ in $(seq 50); do [ -s "$(game)/quick.sav" ] && break; sleep 0.1; done; [ -s "$(game)/quick.sav" ] || wrong "F6 wrote nothing"; }
quiet() { # the validation layer and the game itself had nothing to complain about
  local text
  text=$(grep -niE 'vulkan:|validation|VUID|warning|error|failed' "$log" | grep -v 'validation on' | head -5)
  [ -z "$text" ] && ok "no complaints in the log" || wrong "complaints: $text"
}

play() {
  export XDG_DATA_HOME=$here/data SDL_AUDIO_DRIVER=disk SDL_AUDIO_DISK_OUTPUT_FILE=$here/sound.raw
  rm -rf "$here/data"; mkdir -p "$(game)"
  printf 'r_quality "0"\nvid_vsync "0"\n' > "$(game)/config.cfg"
  desk 481
  start play -width 480 -height 270 -condebug --validate
  window || return
  await 'ray tracing' 30 || return
  drawn 01_demo || return
  xd key Escape; sleep 1; snap 02_menu
  xd key Return; sleep 0.5; xd key Return           # single player, new game
  await 'entered the game|Introduction|Welcome' 40 || return
  sleep 2; snap 03_new_game
  save; local from=$(saved origin) shells=$(saved ammo_shells)
  xd keydown w; sleep 1.5; xd keyup w
  xd mousemove_relative -- 60 0
  xd mousedown 1; sleep 1.2; snap 04_shot; xd mouseup 1; sleep 0.5
  save
  [ "$from" != "$(saved origin)" ] && ok "walked from $from to $(saved origin)" || wrong "did not walk"
  [ "$(saved ammo_shells)" -lt "$shells" ] && ok "shells $shells, now $(saved ammo_shells)" || wrong "did not shoot"
  xd key 1; sleep 1; xd mousedown 1; sleep 1; snap 05_chainsaw; xd mouseup 1; sleep 0.3
  save
  [ "$(saved weapon)" = 128 ] && ok "the chainsaw is in the hands" || wrong "weapon $(saved weapon) instead of the chainsaw"
  local at=$(saved origin)
  xd keydown s; sleep 1; xd keyup s
  xd key F9; await 'Loading game|entered the game' 20; sleep 2; snap 06_loaded
  save; [ "$at" = "$(saved origin)" ] && ok "loading brought the player back" || wrong "loaded at $(saved origin), saved at $at"
  xd key grave; timeout 10 xdotool type --delay 25 "map $map"; sleep 0.5; snap 07_console
  xd key Return; await 'entered the game' 40; sleep 0.5; xd key grave; sleep 2; snap 08_next_map
  xd windowsize "$win" 800 500; sleep 1.5; snap 09_larger
  xd key alt+Return; sleep 1.5; snap 10_fullscreen
  xd key alt+Return; sleep 1.5; snap 11_window
  line 'vid_width 480; vid_height 300; vid_restart'; sleep 1.5; snap 12_restart
  xd key F12; await 'Wrote .*qooked0000.png' 20 && ok "a picture was written"
  line quit
  finish 0
  quiet
  grep -q 'vid_width "480"' "$(game)/config.cfg" && ok "the size is in config.cfg" || wrong "config.cfg lost the size: $(grep vid_ "$(game)/config.cfg" | tr '\n' ' ')"
  [ -s "$(game)/qconsole.log" ] || wrong "-condebug wrote nothing"
  heard
  again
}
heard() {
  python3 -I - "$here/sound.raw" <<'P' && ok "sound" || wrong "sound"
import array, sys
a = array.array('f'); a.frombytes(open(sys.argv[1], 'rb').read()[: 48000 * 8 * 200 // 8 * 8])
peak = max((abs(v) for v in a), default=0)
loud = sum(1 for i in range(0, len(a), 4800) if any(abs(v) > 0.003 for v in a[i:i + 4800:16]))
print(f'sound: {len(a) / 96000:.1f} s, peak {peak:.2f}, heard in {loud / max(1, len(a) / 4800) * 100:.0f} % of the time')
sys.exit(0 if 0.02 < peak <= 1.0 and loud > 20 else 1)
P
}
again() { # after play: the settings are still there
  part=again
  start again
  window || return
  await 'Window 480 x 300' 20 && ok "opens with the size of the last time"
  drawn 13_again
  kill -TERM "$run"
  finish 0
  grep -q 'vid_width "480"' "$(game)/config.cfg" && ok "SIGTERM keeps the settings" || wrong "SIGTERM lost the settings"
}

net() {
  desk 482
  export XDG_DATA_HOME=$here/server
  mkfifo "$here/keys" 2>/dev/null
  timeout 300 "$bin" -dedicated 4 -port 27555 +map $map < "$here/keys" > "$here/server.txt" 2>&1 & local server=$!
  pids+=($server)
  exec 8> "$here/keys"
  export XDG_DATA_HOME=$here/player SDL_AUDIO_DRIVER=dummy
  mkdir -p "$(game)"; printf 'r_quality "0"\nname "Tester"\n' > "$(game)/config.cfg"
  start player -width 480 -height 300 --validate +connect 127.0.0.1:27555
  window
  await 'entered the game' 120 && drawn 01_joined
  echo status >&8; sleep 1
  grep -q 'Tester' "$here/server.txt" && ok "the server lists the player" || wrong "the server does not know the player"
  echo 'say hello from the terminal' >&8
  await 'hello from the terminal' 10 && ok "the player reads what the terminal says"
  kill -INT "$(pgrep -P "$server" 2>/dev/null || echo "$server")"
  for _ in $(seq 50); do kill -0 "$server" 2>/dev/null || break; sleep 0.1; done
  wait "$server"; local code=$?
  [ $code = 0 ] && ok "SIGINT ends the server" || wrong "the server ended with $code"
  sleep 3; snap 02_server_gone
  line quit
  finish 0
  quiet
}

tell() { # NAME CODE COMMAND...: what it says and how it ends, without a window to look at
  local name=$1 want=$2 code
  shift 2
  timeout 30 "$@" > "$here/$name.txt" 2>&1 < /dev/null; code=$?
  [ $code = "$want" ] && ok "$name: exit code $code" || wrong "$name: exit code $code instead of $want"
  sed 's/^/    /' "$here/$name.txt" | head -14
}
bare() {
  export XDG_DATA_HOME=$here/data
  tell help 0 "$bin" --help
  tell version 0 "$bin" --version
  tell wrong_option 2 "$bin" --hepl
  tell no_data 3 env -u QOOKED_DATA QT_QPA_PLATFORM= DISPLAY= HOME="$here/nobody" "$bin" -basedir "$here/empty"
  tell no_mod 3 env DISPLAY= "$bin" -game nosuchmod
  tell no_display 1 env -u DISPLAY -u SDL_VIDEO_DRIVER "$bin"
  desk 483
  # Without a terminal the message comes in a window of its own.
  VK_DRIVER_FILES=/nonexistent start no_vulkan -width 320 -height 200
  await 'draws with Vulkan' 20 && sleep 1; snap no_vulkan; xd key Return
  finish 1
  SDL_AUDIO_DRIVER=nonsense start silent -width 320 -height 200 +r_quality 0
  window && await 'no sound card' 20 && await 'ray tracing' 30 && drawn silent && ok "plays without a sound card"
  kill -TERM "$run"
  finish 0
}

runs=() all=0
for part in "${parts[@]}"; do
  ( here=$out/$part; mkdir -p "$here"; pids=(); trap stop EXIT; "$part"; exit $bad ) > "$out/$part.log" 2>&1 & runs+=($!)
  pids+=($!)
done
for r in "${runs[@]}"; do wait "$r" || all=1; done
pids=()
for part in "${parts[@]}"; do cat "$out/$part.log" || all=1; done
if [ $all = 0 ]; then echo "play check passed"; else echo "play check: something is wrong, see above"; fi
exit $all
