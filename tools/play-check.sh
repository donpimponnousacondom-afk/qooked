#!/bin/bash
# Plays Qooked the way a person does, with real keys on a private X display, and says what went wrong.
#
#   tools/shaders.sh; blood build qooked.main --release -o build/qooked && tools/capped tools/play-check.sh OUT_DIR [play|net|bare|menus|slots|mode|restart|lost|hang|window|late|fresh]...
#
# Side by side, by default the first three:
#   play   the menu, a new game, walking, shooting, the chainsaw, saving, loading, the console, another map, window sizes,
#          fullscreen, a picture, quitting; with sound and with the validation layer of Vulkan
#          then a second start: the settings are still there, and SIGTERM
#   net    a dedicated server on the terminal and a player who joins it
#   bare   without display, sound, Vulkan and game data, and the words for wrong options
#   menus  key bindings, video settings, quitting by menu
#   slots  saving and loading by menu, the next level, a demo
#   mode   ULTRAQOOKED from both menus: its songs over death and new levels, saved games, a demo, and a normal game after it
#   restart  a new renderer in the middle of a game
#   lost   a graphics card that gives up, once and three times in a row; the game that is saved then; what the log says
#   hang   one whose driver never comes back from that, and one that takes the program down
#   window a window that is dragged, hidden and brought back, rays off and on, and quitting in the middle of loading
#   late   a window manager that takes two seconds for its answers: the window gets its size and mode, and the settings keep them
#   fresh  a player who never saw it, from the title on foot to the first shot in the first level
# Needs Xvfb, xdotool, openbox, ffmpeg and lavapipe. Pictures and logs stay in OUT_DIR: look at them.
# It goes on after a failed step and counts what went wrong, so a value may well come from a command that failed.
# shellcheck disable=SC2155,SC2164,SC2206
set -u
known=(play net bare menus slots mode restart lost hang window late fresh)
if [ "${1:-}" = --list ]; then printf '%s\n' "${known[@]}"; exit 0; fi
root=$(cd "$(dirname "$0")/.." && pwd)
out=$(mkdir -p "$1" && cd "$1" && pwd)
shift
parts=("$@")
[ $# -gt 0 ] || parts=(play net bare)
for part in "${parts[@]}"; do
  case " ${known[*]} " in *" $part "*) ;; *) echo "play-check: there is no part $part" >&2; exit 64 ;; esac
done
bin=$root/build/qooked
export QOOKED_DATA=${QOOKED_DATA:-$(readlink -f "$root/data/../full" 2>/dev/null)}
[ -d "$QOOKED_DATA/id1" ] || { echo "play-check: set QOOKED_DATA to the folder that holds id1" >&2; exit 2; }
[ -x "$bin" ] || { echo "play-check: build build/qooked first" >&2; exit 2; }
export VK_DRIVER_FILES=${VK_DRIVER_FILES:-/usr/share/vulkan/icd.d/lvp_icd.json}
# The game switches Mesa's own store of shaders off. That costs nothing on a graphics card, but lavapipe has no other, and would take a minute for
# every start here.
export MESA_SHADER_CACHE_DISABLE=false MESA_SHADER_CACHE_DIR=${MESA_SHADER_CACHE_DIR:-${XDG_CACHE_HOME:-$HOME/.cache}}
unset WAYLAND_DISPLAY
cd "$root"
map=${MAP:-lq_e1m1}   # e1m1 with the data of the original

pids=() bad=0
stop() { for p in "${pids[@]}"; do kill "$p" 2>/dev/null; kill -CONT "$p" 2>/dev/null; done; }   # one that is asleep has to wake up to hear it
trap stop EXIT
wrong() { echo "WRONG ($part, $SECONDS s): $*"; bad=1; }
ok() { echo "ok ($part, $SECONDS s): $*"; }
xd() { timeout 5 xdotool "$@"; sleep 0.12; }

desk() { # NUMBER: a private screen with a window manager
  export DISPLAY=:$1 SDL_VIDEO_DRIVER=x11
  Xvfb ":$1" -screen 0 1024x640x24 -nolisten tcp -noreset > "$here/xvfb.log" 2>&1 < /dev/null & pids+=($!)
  for _ in $(seq 80); do timeout 2 xdotool getdisplaygeometry > /dev/null 2>&1 && break; sleep 0.1; done
  openbox > "$here/openbox.log" 2>&1 < /dev/null & wm=$!; pids+=($wm)
  # A window that is there before the window manager never gets the keyboard, and openbox may take its time.
  for _ in $(seq 300); do timeout 2 xdotool get_desktop > /dev/null 2>&1 && return; sleep 0.1; done
  wrong "openbox does not start"
}
snap() { timeout 10 ffmpeg -loglevel error -y -f x11grab -video_size 1024x640 -i "$DISPLAY" -frames:v 1 "$here/$1.png" < /dev/null; }
seen=0
start() { # ARGS...: the game, its terminal goes to $log
  log=$here/$1.txt seen=0
  shift
  [ -d "$(game)" ] && echo 'bind F8 "echo tick"' > "$(game)/autoexec.cfg"
  timeout 500 "$bin" -savedir "$save" "$@" > "$log" 2>&1 < /dev/null & run=$!
  pids+=($run)
}
await() { # TEXT SECONDS: until a new line of the log has it, which is then in $said
  local end=$((SECONDS + ${2:-20})) line
  while [ $SECONDS -lt $end ]; do
    line=$(tail -n +$((seen + 1)) "$log" | grep -nE -m1 -- "$1" | cut -d: -f1)
    if [ -n "$line" ]; then seen=$((seen + line)); said=$(sed -n "${seen}p" "$log"); return 0; fi
    kill -0 "$run" 2>/dev/null || { wrong "the game ended while waiting for: $1"; return 1; }
    sleep 0.1
  done
  wrong "never said: $1"
  return 1
}
drawn() { # until there is more than a black window: lavapipe compiles every shader when it is first used, for up to a minute
  local end=$((SECONDS + ${2:-240}))
  while [ $SECONDS -lt $end ]; do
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
wait_end() { # SECONDS: for the end of the game; sets code
  local n
  for ((n = 0; n < $1 * 10; n++)); do kill -0 "$run" 2>/dev/null || break; sleep 0.1; done
  kill -0 "$run" 2>/dev/null && { wrong "it does not end"; kill "$run"; }
  wait "$run"; code=$?
}
finish() { # CODE [SECONDS]
  local code
  wait_end "${2:-20}"
  [ $code = "$1" ] && ok "exit code $code" || wrong "exit code $code instead of $1"
}
tick() { # the game has worked off all keys up to here, however slow it is: F8 makes it say so, see start
  local n end=$((SECONDS + 60)) had
  had=$(grep -c '^tick *$' "$log")
  xd key F8
  while [ $SECONDS -lt $end ]; do
    [ "$(grep -c '^tick *$' "$log")" -gt "$had" ] && return 0
    kill -0 "$run" 2>/dev/null || { wrong "the game ended"; return 1; }
    sleep 0.05
  done
  wrong "the game does not listen to the keyboard"
  return 1
}
open_console() { xd key grave; tick; tick; }          # twice: only after its frame does the window take text
enter() { open_console; timeout 20 xdotool type --delay 25 -- "$1"; xd key Return; }  # a line that closes the console itself
line() { enter "$1"; tick; xd key grave; tick; }
save=   # the folder of the player in this part (-savedir), so that parts can run side by side and nobody's own settings change
game() { echo "$save/id1"; }
newest() { ls -t "$(game)"/*.sav 2>/dev/null | head -1; }
saved() { # KEY of the player in the newest saved game
  python3 -I - "$(newest)" "$1" <<'P'
import re, sys
text = open(sys.argv[1], encoding='latin-1').read()
for block in re.findall(r'\{(.*?)\n\}', text, re.S):
    d = dict(re.findall(r'"([^"]*)" "([^"]*)"', block))
    if d.get('classname') == 'player': print(d.get(sys.argv[2], '')); break
P
}
save() { # F6 until it is done: a game that has just begun cannot be saved yet
  local end=$((SECONDS + ${1:-20}))
  while [ $SECONDS -lt $end ]; do
    # One at a time: each waits for a picture, and on a slow machine the keys of the next step would come after them all.
    xd key F6
    await 'Saving game to .*quick|^Can.t save' $((end - SECONDS)) || return 1
    # The word comes when the file is there.
    case $said in Saving*) await '^done' && tick; return ;; esac
    sleep 0.3
  done
  wrong "F6 saved nothing"
  return 1
}
quiet() { # the validation layer and the game itself had nothing to complain about
  local text
  text=$(grep -niE 'vulkan:|validation|VUID|warning|error|failed' "$log" | grep -viE 'validation on|SDL disk i/o|writing to file' | head -5)
  [ -z "$text" ] && ok "no complaints in the log" || wrong "complaints: $text"
}

play() {
  save=$here/data
  export SDL_AUDIO_DRIVER=disk SDL_AUDIO_DISK_OUTPUT_FILE=$here/sound.raw
  rm -rf "$here/data"; mkdir -p "$(game)"
  printf 'r_quality "0"\nvid_vsync "0"\n' > "$(game)/config.cfg"
  desk 481
  start play -width 480 -height 270 -condebug --validate
  window || return
  await 'ray tracing' 30 || return
  drawn 01_demo || return
  xd key Escape; sleep 1; snap 02_menu
  xd key Return; sleep 0.5; xd key Return           # single player, new game
  await 'Using protocol' 40 || return
  save 60 || return; snap 03_new_game; local from=$(saved origin) shells=$(saved ammo_shells)
  xd keydown w; sleep 1.5; xd keyup w; tick
  xd mousemove_relative -- 60 0
  xd mousedown 1; sleep 1.2; snap 04_shot; xd mouseup 1; sleep 0.5
  save
  [ "$from" != "$(saved origin)" ] && ok "walked from $from to $(saved origin)" || wrong "did not walk"
  less "$(saved ammo_shells)" "$shells" && ok "shells $shells, now $(saved ammo_shells)" || wrong "did not shoot"
  xd key 1; sleep 1; xd mousedown 1; sleep 1; snap 05_chainsaw; xd mouseup 1; sleep 0.3
  save
  [ "$(saved weapon | cut -d. -f1)" = 128 ] && ok "the chainsaw is in the hands" || wrong "weapon $(saved weapon) instead of the chainsaw"
  local at=$(saved origin)
  xd keydown s; sleep 1; xd keyup s
  xd key F9; await 'Loading game' 20; await 'Using protocol' 20; tick; tick; snap 06_loaded
  save; [ "$at" = "$(saved origin)" ] && ok "loading brought the player back" || wrong "loaded at $(saved origin), saved at $at"
  open_console; timeout 10 xdotool type --delay 25 "map $map"; tick; tick; snap 07_console
  xd key Return; await 'Using protocol' 40; save 40; snap 08_next_map
  xd windowsize "$win" 800 500; sized 800x500; snap 09_larger
  xd key alt+Return; sized 1024x640; snap 10_fullscreen
  xd key alt+Return; sized 800x500; snap 11_window
  line 'vid_width 480; vid_height 300; vid_restart'; sized 480x300; snap 12_restart
  xd key F12; await 'Wrote .*qooked0000.png' 20 && ok "a picture was written"
  enter quit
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
  mkfifo "$here/keys" 2>/dev/null
  timeout 500 "$bin" -savedir "$here/server" -dedicated 4 -port 27555 +map $map < "$here/keys" > "$here/server.txt" 2>&1 & local server=$!
  pids+=($server)
  exec 8> "$here/keys"
  save=$here/player
  export SDL_AUDIO_DRIVER=dummy
  mkdir -p "$(game)"; printf 'r_quality "0"\nname "Tester"\n' > "$(game)/config.cfg"
  start player -width 480 -height 300 --validate +connect 127.0.0.1:27555
  window
  await 'Using protocol' 60 && { drawn 01_joined; line "say I am here"; await "I am here" 150; snap 01_joined; }
  echo status >&8; sleep 1
  grep -q 'Tester' "$here/server.txt" && ok "the server lists the player" || wrong "the server does not know the player"
  echo 'say hello from the terminal' >&8
  await 'hello from the terminal' 10 && ok "the player reads what the terminal says"
  kill -INT "$(pgrep -P "$server" 2>/dev/null || echo "$server")"
  for _ in $(seq 50); do kill -0 "$server" 2>/dev/null || break; sleep 0.1; done
  wait "$server"; local code=$?
  [ $code = 0 ] && ok "SIGINT ends the server" || wrong "the server ended with $code"
  save=$here/server logs 'hello from the terminal' server
  await 'Server disconnected' 10 && ok "the player reads that the server ended"
  sleep 1; snap 02_server_gone
  timeout 10 xdotool type --delay 25 'quit'; xd key Return   # the console is open already
  finish 0
  quiet
}

keys() { local k; for k in "$@"; do xd key "$k"; done; tick; tick; }
size() { timeout 5 xdotool getwindowgeometry "$win" | awk '/Geometry/ { print $2 }'; }
sized() { # WIDTHxHEIGHT: until the window has that size
  local end=$((SECONDS + 15))
  while [ $SECONDS -lt $end ]; do [ "$(size)" = "$1" ] && { tick; tick; sleep 0.5; ok "the window is $1"; return 0; }; sleep 0.2; done
  wrong "the window is $(size) instead of $1"
  return 1
}
on_map() { # SCREEN: a new player on a map from the command line
  save=$here/data
  export SDL_AUDIO_DRIVER=dummy
  rm -rf "$here/data"; mkdir -p "$(game)"
  printf 'r_quality "0"\nvid_vsync "0"\nvid_width "480"\nvid_height "270"\n' > "$(game)/config.cfg"
  desk "$1"
  start "$part" -condebug --validate +map "$map"
  window && await 'Using protocol' 60 && save 240 || return   # a game that can be saved is one that is drawn
  snap 01_level
}
by_menu() { # it ends as the menu says
  xd key Home; xd key Up; xd key Return; sleep 1.5; snap "$1"; xd key Left; xd key Return
  finish 0
  quiet
}
menus() { # what the first part leaves out: the options
  on_map 484 || return
  keys Escape Down Down Return; sleep 1; snap 02_options
  keys Down Down Down Down Down Down Return; sleep 1; snap 03_controls
  xd key Return; sleep 1; keys k; snap 04_key_bound          # the first command gets the key K
  keys Escape Home Return; sleep 1; snap 05_video    # back to the options, video
  keys Right Down Down Return; sized 640x480; sleep 1; snap 06_640x480
  keys Up Right Down Return; sized 1024x640; sleep 1; snap 07_fullscreen
  keys Up Right Down Return; sized 640x480
  keys Down Right; sleep 0.5; snap 08_vsync
  keys Escape Down Return Right; sleep 3; snap 09_quality_medium
  keys Left; keys Escape Escape Escape; sleep 1; snap 10_back_in_game
  keys Escape
  by_menu 11_quit
  grep -q 'vid_width "640"' "$(game)/config.cfg" && ok "the menu's size is in config.cfg" || wrong "config.cfg: $(grep vid_ "$(game)/config.cfg" | tr '\n' ' ')"
  grep -qi '^bind "k"' "$(game)/config.cfg" && ok "$(grep -i '^bind "k"' "$(game)/config.cfg")" || wrong "the key K is not bound"
}
slots() { # and the saved games, the next level, a demo
  on_map 489 || return
  keys F2; keys Down Down Return; await 'Saving game to .*s2' 20 && sleep 1; local at=$(saved origin)
  xd keydown w; sleep 2; xd keyup w; tick
  keys F2; keys Down Return; await 'Saving game to .*s3|Saving game to .*s1' 20; sleep 1
  [ "$at" != "$(saved origin)" ] && ok "two slots, at $at and $(saved origin)" || wrong "both slots are at $at"
  keys F3; sleep 1; snap 02_load_page
  xd key Home; keys Down Down Return; await 'Loading game from .*s2' 20; await 'Using protocol' 20; sleep 1
  save 30; [ "$at" = "$(saved origin)" ] && ok "slot 2 brings the player back" || wrong "slot 2 leads to $(saved origin) instead of $at"
  enter 'changelevel lq_e1m2'; await 'Using protocol' 40; save 40; tick; tick; snap 03_next_level
  enter 'playdemo demo1'; await 'Playing demo from demo1' 20; await 'Using protocol' 40; tick; sleep 2; tick; snap 04_demo
  enter 'stopdemo'; tick                             # there is nothing behind the console now
  keys Escape; sleep 1; snap 05_menu
  by_menu 06_quit
}

titles() { grep -c '^ULTRAQOOKED' "$log"; }
song() { # TITLE: it has begun, and the console says so
  if [ "$songs" = 0 ]; then return; fi
  await "^ULTRAQOOKED$1 *\$" 60 && ok "the console says $said"
}
is_mode() { # yes|no: what the newest saved game says of itself, in its first lines and in its last
  local is=no
  sed -n 2p "$(newest)" | grep -q '^UQ_' && [ "$(tail -1 "$(newest)")" = "//ultraqooked 1" ] && is=yes
  [ "$is" = yes ] || ! grep -q -e '^UQ_' -e '//ultraqooked' "$(newest)" || is=half
  [ $is = "$1" ] && ok "a saved game of ULTRAQOOKED: $is" || wrong "a saved game of ULTRAQOOKED: $is instead of $1"
}
mode() { # ULTRAQOOKED with keys only
  save=$here/data
  export SDL_AUDIO_DRIVER=disk SDL_AUDIO_DISK_OUTPUT_FILE=$here/sound.raw
  local songs=0 n
  if [ -s "$root/assets/qooked/music/ultraqooked.ogg" ]; then songs=1; else echo "There are no songs here, so nobody looks for their titles."; fi
  rm -rf "$here/data"; mkdir -p "$(game)"
  # Without effects, so that sound.raw holds the music alone.
  printf 'r_quality "0"\nvid_vsync "0"\nvid_width "480"\nvid_height "300"\nvolume "0"\nbgmvolume "1"\n' > "$(game)/config.cfg"
  desk 488
  start mode -condebug --validate
  window || return
  drawn 01_demo || return
  keys Escape Return; sleep 0.5; snap 02_single_player
  keys Down; sleep 0.3; snap 03_ultraqooked; xd key Return
  await 'Using protocol' 40 && song '' || return
  save 60 || return; snap 04_start; is_mode yes
  enter "map $map"; await 'Using protocol' 40 && song ': Preheat' || return
  save 60; n=$(titles)
  line kill; await 'Using protocol' 40; save 60; snap 05_after_death
  line restart; await 'Using protocol' 40; save 60; is_mode yes
  if [ $songs = 1 ]; then [ "$(titles)" = "$n" ] && ok "the song goes on after a death" || wrong "the song began again"; fi
  enter 'changelevel lq_e1m2'; await 'Using protocol' 40; song ': Overcooked'
  xd key F9; await 'Loading game' 20; await 'Using protocol' 40; song ': Preheat'
  line 'record mode'; await 'recording to' 20; sleep 2; line stop; await 'Completed demo' 20
  # New Game while this one runs: the question, and then a normal game.
  keys Escape; xd key Home; keys Return; xd key Home; keys Return; sleep 0.5; snap 06_question; xd key y
  await 'Using protocol' 40; save 60; snap 07_normal; is_mode no
  enter 'playdemo mode'; await 'Using protocol' 40; song ': Preheat'
  # The page of a network game: the row Mode, then "begin game".
  enter menu_newgame; tick; xd key Home; keys Down Right; sleep 0.3; snap 08_with_others; xd key Home; xd key Return
  await 'Using protocol' 40; song ''; tick; line ultraqooked; await '"ultraqooked" is "1"' 20 && ok "a network game of ULTRAQOOKED"
  # Its settings: the last row, which hides the speed.
  enter menu_ultraqooked; tick; xd key Home; keys Up Return; sleep 0.3; snap 09_settings
  keys Escape Escape Escape                          # no key opens the console while a menu is there
  enter quit
  finish 0
  quiet
  grep -q ultraqooked "$(game)/config.cfg" && wrong "the mode is in config.cfg" || ok "the mode is not saved"
  grep -q '^ultra_speed "0"' "$(game)/config.cfg" && ok "its settings are saved" || wrong "config.cfg: $(grep ultra_ "$(game)/config.cfg" | tr '\n' ' ')"
  heard
}

less() { python3 -I -c 'import sys; sys.exit(0 if float(sys.argv[1] or 1e9) < float(sys.argv[2] or 0) else 1)' "$1" "$2"; }
restart() { # the renderer closes and starts again in the middle of a game, as after a lost graphics card
  save=$here/data
  export SDL_AUDIO_DRIVER=dummy
  mkdir -p "$(game)"
  printf 'r_quality "0"\nvid_width "320"\nvid_height "200"\n' > "$(game)/config.cfg"
  desk 486
  start restart --validate +map "$map"
  window || return
  await 'Using protocol' 60 || return
  save 240 || return; snap 01_before
  line 'vid_hdr 2'                                   # another format of the picture needs a new renderer
  await 'ray tracing' 60 || return
  save 240; snap 02_after
  enter quit
  finish 0
  quiet
}
logs() { # TEXT [FILE]: the log that a player would send has it
  local file=$(dirname "$(game)")/${2:-qooked}.log line
  line=$(grep -m1 -E -- "$1" "$file")
  [ -n "$line" ] && ok "$(basename "$file"): $line" || wrong "$(basename "$file") does not say: $1"
}
closes() { # CODE TEXT: the game says why it ends in a window of its own, and goes when somebody has read that
  await "$2" 240 || return 1
  local n   # not `xdotool search`: it does not find a message of SDL, whose WM_NAME has a type that it does not know
  for ((n = 0; n < 50; n++)); do [ "$(timeout 2 xdotool getactivewindow getwindowname 2> /dev/null)" = Qooked ] && break; sleep 0.1; done
  [ $n -lt 50 ] || wrong "there is no message in a window"
  sleep 1; snap "$part.message"
  for _ in $(seq 40); do xd key Return; sleep 0.3; kill -0 "$run" 2>/dev/null || break; done
  finish "$1" 60
}
small() { # a new player with a small window
  save=$here/data
  export SDL_AUDIO_DRIVER=dummy
  rm -rf "$here/data"; mkdir -p "$(game)"
  printf 'r_quality "0"\nvid_vsync "0"\nvid_width "320"\nvid_height "200"\n' > "$(game)/config.cfg"
}
lost() { # --lose pretends all of this. The times count from the first picture, and what is due happens as soon as there is a card
  small
  desk 491
  # Once, and the driver needs six seconds. The world waits, and the player goes on from where he was.
  start once --validate --lose 20+6 +map "$map"
  window && await 'The graphics card stopped answering. Qooked opens it again' 240 || return
  xd key F8; snap 01_away                             # the window hears that, and the game answers when it goes on
  await 'The graphics card stopped answering and is back after' 60 && await '^tick' 60 && save 240; snap 02_back
  local at=$(saved origin)
  # A second one at the same time has a log of its own.
  local first=$run
  start second; await 'ray tracing' 60; kill -TERM "$run"; finish 0
  logs 'Qooked ends after .* with exit code 0' qooked-2
  run=$first log=$here/once.txt
  xd windowactivate "$win"
  enter quit
  finish 0
  quiet
  logs '^Qooked [0-9].*, 20[0-9-]+ [0-9:]+ [+-][0-9]{4}$'
  logs 'Settings that are not as they come: .*vid_width "320"'
  logs "Map $map .*: loaded in"
  logs 'The graphics card is lost: vk[A-Za-z0-9]+: .* \(VkResult -4\)'
  logs 'In the picture: map '
  logs 'The card works again after'
  logs 'Qooked ends after .* with exit code 0'
  # Three times in a row: that ends it, and the game is saved.
  start three --lose 20,21,22 +map "$map"
  closes 1 'stopped answering three times within a minute' || return
  logs 'That was the third time within a minute'
  logs 'Qooked ends after .* with exit code 1'
  logs 'exit code 0' qooked.previous
  [ -s "$(game)/rescue.sav" ] || { wrong "the game was not saved"; return; }
  at=$(saved origin)
  # The next start finds it in the last line of the page Load.
  start rescue
  window && drawn 03_demo || return
  keys Escape F3; sleep 1; snap 04_load_page; keys Home Up Return
  await 'Loading game from .*rescue' 30 && await 'Using protocol' 60 && save 240; snap 05_rescued
  [ "$at" = "$(saved origin)" ] && ok "the player is back at $at" || wrong "the player is at $(saved origin) instead of $at"
  enter quit
  finish 0
}
hang() { # when the card is closed, so nothing that belongs to it can end as usual
  small
  desk 492
  start hang --lose 20+hang +map "$map"
  closes 1 'stopped answering and did not come back'
  logs 'The driver does not come back from closing the card'
  # And one that takes the program down: Blood says where, and that is in the log.
  start crash --lose 20+crash +map "$map"
  wait_end 240; [ $code -gt 1 ] && ok "a crash: exit code $code" || wrong "a crash ended with exit code $code"
  logs '^blood crash: '
}
window_() { # what a window manager does to a swapchain, and ends at bad moments
  save=$here/data
  export SDL_AUDIO_DRIVER=dummy
  rm -rf "$here/data"; mkdir -p "$(game)"
  printf 'r_quality "0"\nvid_vsync "0"\nvid_width "320"\nvid_height "200"\n' > "$(game)/config.cfg"
  desk 487
  start window --validate +map "$map"
  window || return
  await 'Using protocol' 60 || return
  save 240 || return; snap 01_before
  local n code
  for n in $(seq 25); do timeout 5 xdotool windowsize "$win" $((300 + n * 13 % 170)) $((180 + n * 29 % 150)); sleep 0.04; done   # as if dragged
  save 60; snap 02_dragged
  for n in 1 2 3; do xd windowminimize "$win"; sleep 1.5; xd windowmap "$win"; xd windowactivate "$win"; sleep 0.5; done
  save 60; snap 03_back
  line 'r_rt 0'; save 120; snap 04_no_rays
  line 'r_rt 1; r_renderscale 0.6'; save 120; snap 05_rays
  enter 'map lq_e1m3'; sleep 0.3; kill -TERM "$run"   # in the middle of loading
  finish 0 90
  quiet
  for n in 0.8 1.5 3; do                             # and of the start
    start "early_$n" --validate +map "$map"
    sleep "$n"; kill -TERM "$run"
    # In its very first moment nobody has asked for the signal yet, and the system ends the program (143).
    wait_end 90; [ $code = 0 ] || [ $code = 143 ] && ok "ended after $n s: exit code $code" || wrong "ended after $n s: exit code $code"
    quiet
  done
  start at_once --validate +map "$map" +quit
  finish 0 90
  quiet
}
asleep() { # KEY: the window manager hears of it when the game has long given up waiting
  kill -STOP "$wm"
  xd key "$1"; tick; sleep 1.5
  kill -CONT "$wm"
}
kept() { # WIDTH HEIGHT FULL: the settings, one second after the window got there. An old size used to come back and overwrite them.
  local got
  sleep 1; xd key l; tick
  got=$(grep '^"vid_' "$log" | tail -3 | grep -oE '"[0-9]+"' | tr -d '"' | paste -sd' ')
  [ "$got" = "$*" ] && ok "the settings are $*" || wrong "the settings are $got instead of $*"
}
late() { # the window gets what was asked for, however long the desktop takes
  save=$here/data
  export XDG_CONFIG_HOME=$here/config SDL_AUDIO_DRIVER=dummy
  rm -rf "$here/data"; mkdir -p "$(game)" "$here/config/openbox"
  # A key of the desktop makes the window as large as it goes.
  echo '<openbox_config xmlns="http://openbox.org/3.4/rc"><keyboard><keybind key="F11"><action name="ToggleMaximize"/></keybind></keyboard></openbox_config>' \
    > "$here/config/openbox/rc.xml"
  cat > "$(game)/config.cfg" <<'C'
r_quality "0"
vid_vsync "0"
vid_width "480"
vid_height "270"
bind "h" "vid_fullscreen 1; vid_restart"
bind "j" "vid_width 640; vid_height 480; vid_fullscreen 0; vid_restart"
bind "k" "vid_width 800; vid_height 500; vid_fullscreen 1; vid_restart"
bind "l" "vid_width; vid_height; vid_fullscreen"
C
  desk 490
  start late --validate +map "$map"
  window || return
  await 'Using protocol' 60 || return
  save 240 || return
  xd key h; sized 1024x640; kept 480 270 1
  asleep j; sized 640x480; kept 640 480 0; snap 01_window
  xd key k; sized 1024x640; kept 800 500 1                # nobody asks for the size while the whole screen is on
  asleep alt+Return; sized 800x500; kept 800 500 0; snap 02_both
  xd key F11; local n
  for n in $(seq 75); do [[ $(size) = 1024x* ]] && break; sleep 0.2; done
  [[ $(size) = 1024x* ]] && ok "maximized: $(size)" || wrong "the window manager did not maximize the window: $(size)"
  asleep j; sized 640x480; kept 640 480 0; snap 03_maximized
  xd windowsize "$win" 600 400; sized 600x400; kept 600 400 0
  # The whole screen, and at once a window of another size. The window manager hears of both when nobody asks for the size any more.
  kill -STOP "$wm"; xd key h; tick; xd key j; tick; sleep 5; kill -CONT "$wm"
  sized 640x480; kept 640 480 0
  xd windowsize "$win" 600 400; sized 600x400; kept 600 400 0
  enter quit
  finish 0
  quiet
  grep -q 'vid_width "600"' "$(game)/config.cfg" && ok "the size pulled by hand is in config.cfg" || wrong "config.cfg: $(grep vid_ "$(game)/config.cfg" | tr '\n' ' ')"
}
go() { # MORE LESS AXIS LOW HIGH: with the two keys, until the player stands between LOW and HIGH on that axis (1, 2 or 3)
  local at last='' way seconds
  for _ in $(seq 60); do
    save 30 || return 1
    at=$(saved origin | cut -d' ' -f"$3")
    # Short steps near the end. After each of them the player slides on, so only a place that stays the same counts.
    read -r way seconds < <(python3 -I -c '
import sys
at, low, high = map(float, sys.argv[1:])
away = max(low - at, at - high, 0)
print("there" if away == 0 else "more" if at < low else "less", 0.6 if away > 150 else 0.1 if away > 60 else 0.03)' "$at" "$4" "$5")
    case $way in
      there) [ "$at" = "$last" ] && return 0 ;;
      more) xd keydown "$1" sleep "$seconds" keyup "$1" ;;
      less) xd keydown "$2" sleep "$seconds" keyup "$2" ;;
    esac
    last=$at
  done
  wrong "did not get there: $(saved origin)"
  return 1
}
fresh() { # somebody who has never seen it: from the title to the first shot in the first level, on foot
  save=$here/data
  export SDL_AUDIO_DRIVER=dummy
  rm -rf "$here/data"; mkdir -p "$(game)"
  # Only a small window: the quality finds itself.
  printf 'vid_width "480"\nvid_height "270"\n' > "$(game)/config.cfg"
  desk 485
  start fresh
  window || return
  drawn 01_title || return
  keys Escape; sleep 1; keys Return Return; await 'Using protocol 999' 40 || return
  save 60 || return; snap 02_start
  go w s 1 -500 500 || return; snap 03_episodes      # through the gate of normal skill, which leads to the other hall
  go a d 1 288 320 || return; snap 04_gate           # sideways to the gate of the first episode, 78 units wide
  xd keydown w; await 'Using protocol' 90; xd keyup w
  save 60 || return; snap 05_first_level
  local shells=$(saved ammo_shells)
  xd mousedown 1; sleep 1.5; snap 06_shot; xd mouseup 1; save 20
  less "$(saved ammo_shells)" "$shells" && ok "the first shot in $(grep -m1 -oE '^(lq_)?e[0-9]m[0-9]' "$(newest)")" || wrong "no shot"
  seen=0; await 'Picture quality: low' 60 && ok "$(grep 'Picture quality' "$log")"   # perhaps on the way here already
  keys Escape; xd key Up; xd key Return; sleep 1.5; xd key Left; xd key Return
  finish 0
}

tell() { # NAME CODE COMMAND...: what it says and how it ends, without a window to look at
  local name=$1 want=$2 code
  shift 2
  timeout 30 "$@" > "$here/$name.txt" 2>&1 < /dev/null; code=$?
  [ $code = "$want" ] && ok "$name: exit code $code" || wrong "$name: exit code $code instead of $want"
  sed 's/^/    /' "$here/$name.txt" | head -14
}
bare() {
  save=$here/data
  tell help 0 "$bin" --help
  tell version 0 "$bin" --version
  tell wrong_option 2 "$bin" --hepl
  tell no_data 3 env -u QOOKED_DATA QT_QPA_PLATFORM= DISPLAY= HOME="$here/nobody" "$bin" -savedir "$save" -basedir "$here/empty"
  tell no_mod 3 env DISPLAY= "$bin" -savedir "$save" -game nosuchmod
  tell no_display 1 env -u DISPLAY -u SDL_VIDEO_DRIVER "$bin" -savedir "$save"
  tell no_folder 1 env DISPLAY= "$bin" -savedir "$here/help.txt"
  desk 483
  # Without a terminal the message comes in a window of its own.
  VK_DRIVER_FILES=/nonexistent start no_vulkan -width 320 -height 200
  await 'draws with Vulkan' 20 && sleep 1; snap no_vulkan
  # The words are in the log before the window is there to take the key.
  for _ in $(seq 30); do xd key Return; sleep 0.3; kill -0 "$run" 2>/dev/null || break; done
  finish 1
  SDL_AUDIO_DRIVER=nonsense start silent -width 320 -height 200 +r_quality 0
  window && await 'no sound card' 20 && await 'ray tracing' 30 && drawn silent && ok "plays without a sound card"
  kill -TERM "$run"
  finish 0
}

runs=() all=0
for part in "${parts[@]}"; do
  ( here=$out/$part; mkdir -p "$here"; rm -f "$here"/*.png "$here"/*.txt "$here"/sound.raw; pids=(); trap stop EXIT; [ "$part" = window ] && part=window_; "$part"; exit $bad ) > "$out/$part.log" 2>&1 & runs+=($!)
  pids+=($!)
done
for r in "${runs[@]}"; do wait "$r" || all=1; done
pids=()
for part in "${parts[@]}"; do cat "$out/$part.log" || all=1; done
if [ $all = 0 ]; then echo "play check passed"; else echo "play check: something is wrong, see above"; fi
exit $all
