#!/bin/bash
# Unpacks the zip for Windows, plays with it as a person does, with real keys, and says what went wrong. It runs on Linux: Wine stands in for
# Windows, and Mesa's lavapipe, which draws with the processor, for the graphics card.
#
#   tools/capped tools/windows/try.sh ZIP OUT [play|title|mode|net|server|errors|measure]...
#
# ZIP may also be the folder that is in the zip. Without a part all of them, side by side. Each gets the game in a folder of its own, and a Windows of its own that nobody has used before:
#
#   play     the first start, on a map: pictures that are not black, a saved game, the end by itself. Then a second start: is a setting
#            that was changed still there?
#   title    a double click without any options: the title and its demo, closed with Alt+F4
#   mode     ULTRAQOOKED from the menu: is its song heard, does the player hop, does a saved game know the mode?
#   net      two games side by side: one lets others join from the menu, the other finds it there. They go on to the next map together, the
#            guest leaves and comes back, and hears it when the host ends
#   server   the server.bat of README-WINDOWS.txt: its window takes commands, a player comes and hears the goodbye. Then a server with its
#            commands from a file and its text into one, a second one for the same port, `taskkill`, and an owner who signs out of Windows
#   errors   no game data, a wrong option, no driver for Vulkan, no Vulkan at all: a message has to appear, and the exit code has to fit
#   measure  measure.bat in a small window, until the first level is in the report
#
# After each part it looks what is left in that Windows outside of the folder of the game: there must be nothing.
#
# WHAT THIS CANNOT SHOW, because Wine is not Windows:
#   - whether a real Windows starts it: the warning about a program that is not signed, a virus scanner, a DLL that Wine brings and Windows does
#     not (tools/ci/check-windows-binary.sh compares the list)
#   - a double click in the Explorer. It is only imitated here with `start`. The Explorer starts a program in another way, and on Windows 11 the log
#     of 0.3.0 alpha 10 was nearly empty after that, while it is complete here
#   - how windows behave there: messages while somebody drags or maximizes a window, the whole screen, several screens, scaling, HDR. The
#     windows here belong to an X server and to openbox. tools/play-check.sh looks at sizes and the whole screen, but for Linux
#   - drivers of real graphics cards and sound cards, and their speed
#   - the question of the firewall, and what becomes of a game when the computer sleeps
# tools/release/windows/try.ps1 does the same and more on a real Windows. Nobody runs it by itself any more.
#
# OUT gets pictures and logs. Look at the pictures. Needs wine64, Xvfb, openbox, xdotool, ImageMagick, unzip, python3 and lavapipe.
# It goes on after a failed step and counts what went wrong, so a value may well come from a command that failed.
# shellcheck disable=SC2155,SC2164
set -u
known=(play title mode net server errors measure)
usage() { sed -n '2,/^set /s/^# \{0,1\}//p' "$0" | sed '$d' >&2; exit 64; }
if [ "${1:-}" = --list ]; then printf '%s\n' "${known[@]}"; exit 0; fi
[ $# -ge 2 ] || usage
zip=$(readlink -f "$1") out=$(mkdir -p "$2" && cd "$2" && pwd)
shift 2
parts=("$@")
[ $# -gt 0 ] || parts=("${known[@]}")
for part in "${parts[@]}"; do
  case " ${known[*]} " in *" $part "*) ;; *) echo "try.sh: there is no part $part" >&2; exit 64 ;; esac
done
mapfile -t parts < <(for part in "${known[@]}"; do case " ${parts[*]} " in *" $part "*) echo "$part" ;; esac; done)
wine=$(command -v wine64 || command -v wine || echo /usr/lib/wine/wine64)
wineserver=$(command -v wineserver || echo /usr/lib/wine/wineserver64)
for p in "$wine" "$wineserver" Xvfb openbox xdotool import unzip python3; do
  command -v "$p" > /dev/null || { echo "try.sh: $p is missing. On Debian: sudo apt install wine64 xvfb openbox xdotool imagemagick unzip python3 mesa-vulkan-drivers" >&2; exit 69; }
done
[ -d "$zip" ] || [ -s "$zip" ] || { echo "try.sh: there is no zip $zip" >&2; exit 2; }
if [ -z "${VK_DRIVER_FILES:-}" ]; then
  VK_DRIVER_FILES=$(ls /usr/share/vulkan/icd.d/lvp_icd*.json 2> /dev/null | sed -n 1p)
  [ -n "$VK_DRIVER_FILES" ] || { echo "try.sh: there is no lavapipe. On Debian: sudo apt install mesa-vulkan-drivers" >&2; exit 69; }
  export VK_DRIVER_FILES
fi
unset WAYLAND_DISPLAY DISPLAY
# Nobody asks for .NET or a browser here, and the window that offers them would wait for an answer. Wine also likes to add programs to the menu.
export WINEDEBUG=${WINEDEBUG:--all} WINEDLLOVERRIDES="mscoree,mshtml,winemenubuilder.exe=" SDL_AUDIO_DRIVER=dummy

work=$(mktemp -d "${TMPDIR:-/var/tmp}/qooked-try.XXXXXX")
pids=() bad=0 begun=$SECONDS
stop() { for p in "${pids[@]}"; do kill "$p" 2> /dev/null; done; }
all_end() {
  local w
  stop
  for w in "$work"/*/windows; do WINEPREFIX=$w "$wineserver" -k 2> /dev/null; done
  rm -rf "$work"
}
trap all_end EXIT
trap 'exit 143' TERM INT HUP

# Once for all parts: the unpacked zip and a new Windows. Every part gets a copy of both that takes no room.
mkdir "$work/zip"
if [ -d "$zip" ]; then cp -R "$zip" "$work/zip/"
else unzip -q "$zip" -d "$work/zip" || { echo "try.sh: the zip cannot be unpacked" >&2; exit 1; }; fi
name=$(ls "$work/zip")
[ -f "$work/zip/$name/qooked.exe" ] || { echo "try.sh: the zip does not hold one folder with qooked.exe in it, but: $name" >&2; exit 1; }
WINEPREFIX=$work/windows "$wine" wineboot --init > "$out/wineboot.txt" 2>&1 < /dev/null
WINEPREFIX=$work/windows "$wineserver" -w
[ -d "$work/windows/drive_c/users" ] || { echo "try.sh: Wine does not start, see $out/wineboot.txt" >&2; exit 1; }
rm "$out/wineboot.txt"
echo "$name, a Windows for it after $((SECONDS - begun)) s"

wrong() { echo "WRONG ($part, $((SECONDS - begun)) s): $*"; bad=1; }
ok() { echo "ok ($part, $((SECONDS - begun)) s): $*"; }
xd() { timeout 5 xdotool "$@"; sleep 0.12; }
snap() { timeout 20 import -window root "$here/$1.png" < /dev/null; }
colours() { convert "$1" -resize 160x100 -colorspace gray -format '%[fx:standard_deviation*1000]' info: 2> /dev/null | cut -d. -f1; }   # 0 for one colour
shows() { [ "$(colours "$1" || echo 0)" -gt 15 ]; }
desk() { # a screen of its own with a window manager
  Xvfb -displayfd 3 -screen 0 1024x640x24 -nolisten tcp -noreset 3> "$here/display" > /dev/null 2>&1 < /dev/null & pids+=($!)
  for _ in $(seq 100); do if [ -s "$here/display" ]; then break; fi; sleep 0.1; done
  export DISPLAY=:$(cat "$here/display")
  rm -f "$here/display"
  openbox > /dev/null 2>&1 < /dev/null & pids+=($!)
  # A window that is there before the window manager never gets the keyboard, and openbox may take its time.
  for _ in $(seq 300); do timeout 2 xdotool get_desktop > /dev/null 2>&1 && return; sleep 0.1; done
  wrong "openbox does not start"
}
click() { # NAME FILE [OPTION...]: as after a double click, without a terminal and with nobody who reads its text. Its exit code is that of `wait`
  local name=$1
  shift
  (cd "$game" && exec "$wine" start /wait /unix "$@") > "$here/$name.wine.txt" 2>&1 < /dev/null & run=$!
  pids+=("$run")
  log='' seen=0
}
begin() { # NAME [OPTION...]: the game with its text in the file $log, which two at a time need
  log=$here/$1.txt seen=0
  shift
  (cd "$game" && exec "$wine" qooked.exe "$@") > "$log" 2>&1 < /dev/null & run=$!
  pids+=("$run")
}
# Where the player's files are: the folder that the log is in. It is there as soon as the program runs.
written() { # LOG: waits for it and sets mine
  local n
  for ((n = 0; n < 300; n++)); do
    mine=$(find "$game" "$WINEPREFIX/drive_c/users" -name "$1" -printf '%h\n' 2> /dev/null | sed -n 1p)
    if [ -n "$mine" ]; then log=$mine/$1; return 0; fi
    kill -0 "$run" 2> /dev/null || break
    sleep 0.1
  done
  wrong "there is no $1"
  return 1
}
await() { # TEXT SECONDS: until a new line of the log has it, which is then in $said
  local end=$((SECONDS + ${2:-20})) line
  while [ $SECONDS -lt $end ]; do
    line=$(tail -n +$((seen + 1)) "$log" 2> /dev/null | tr -d '\r' | grep -nE -m1 -- "$1" | cut -d: -f1)
    if [ -n "$line" ]; then seen=$((seen + line)); said=$(sed -n "${seen}p" "$log" | tr -d '\r'); return 0; fi
    kill -0 "$run" 2> /dev/null || { wrong "the program ended while waiting for: $1"; return 1; }
    sleep 0.1
  done
  wrong "$(basename "$log") never says: $1"
  return 1
}
window() { # TITLE [NOT]: waits for a window with this title that is not NOT, sets win and brings it to the front
  local n
  for ((n = 0; n < 600; n++)); do
    win=$(timeout 2 xdotool search --onlyvisible --name "$1" 2> /dev/null | grep -vx "${2:-none}" | sed -n 1p)
    if [ -n "$win" ]; then xd windowactivate "$win"; return 0; fi
    sleep 0.1
  done
  wrong "there is no window $1"
  return 1
}
front() { timeout 5 xdotool windowactivate --sync "$1" 2> /dev/null; sleep 0.2; }
drawn() { # NAME WINDOW: until there is a picture in it. The driver translates every shader when it is first used, for up to a minute
  local end=$((SECONDS + 240))
  while [ $SECONDS -lt $end ]; do
    timeout 10 import -window "$2" "$here/$1.png" 2> /dev/null < /dev/null && shows "$here/$1.png" && return 0
    kill -0 "$run" 2> /dev/null || { wrong "the game ended before its first picture"; return 1; }
    sleep 1
  done
  wrong "the window stays black"
  return 1
}
ended() { # CODE SECONDS WHAT: $run ends in this time and with this code
  local n code
  for ((n = 0; n < $2 * 10; n++)); do kill -0 "$run" 2> /dev/null || break; sleep 0.1; done
  if kill -0 "$run" 2> /dev/null; then wrong "$3: it still runs after $2 seconds"; snap "$3-hangs"; "$wineserver" -k; fi
  wait "$run"; code=$?
  if [ $code = "$1" ]; then ok "$3: exit code $code"; else wrong "$3: exit code $code instead of $1"; fi
}
tick() { # the game has worked off all keys up to here, however slow it is: F8 makes it say so
  local end=$((SECONDS + 60)) had=$(grep -c '^tick' "$log")
  xd key F8
  while [ $SECONDS -lt $end ]; do
    if [ "$(grep -c '^tick' "$log")" -gt "$had" ]; then return 0; fi
    kill -0 "$run" 2> /dev/null || { wrong "the game ended"; return 1; }
    sleep 0.05
  done
  wrong "the game does not listen to the keyboard"
  return 1
}
keys() { local k; for k; do xd key "$k"; tick || return 1; done; }
save() { # F6 until it is done: a game that has just begun cannot be saved yet
  local end=$((SECONDS + 60))
  while [ $SECONDS -lt $end ]; do
    xd key F6
    await 'Saving game to .*quick|^Can.t save' $((end - SECONDS)) || return 1
    case $said in Saving*) await '^done' 30; return ;; esac
    sleep 0.3
  done
  wrong "F6 saves nothing"
  return 1
}
# Small and fast, because the processor draws. F8 is for `tick`.
small=(-window -width 320 -height 200 +r_quality 0 +vid_vsync 0 +bind F8 echo tick)

play() {
  # A script for the console does what a player would type: `quit` asks first, unless the console is open.
  local w20=$(printf 'wait;%.0s' $(seq 20)) f
  # It is a file of the player like any other. So the game has to run once before anybody knows where it belongs.
  click first "$game/qooked.exe" -window -width 320 -height 200 -condebug +r_quality 0 +map lq_e1m1 +alias w20 "$w20" \
    +alias show "w20;w20;w20;screenshot;wait;wait;impulse 1;w20;w20;screenshot;wait;wait;save try;wait;wait;sensitivity 7;toggleconsole;wait;quit" +show
  written qooked.log || return
  window '^Qooked' && drawn 01_first "$win"
  ended 0 200 first
  for f in config.cfg try.sav qooked0000.png qooked0001.png qconsole.log; do
    [ -s "$mine/id1/$f" ] || wrong "there is no $f"
  done
  cp "$log" "$here/first.log"
  for f in 0 1; do
    cp "$mine/id1/qooked000$f.png" "$here/02_screenshot_$f.png" && shows "$here/02_screenshot_$f.png" && ok "picture $f shows something" || wrong "picture $f is black"
  done
  grep -E '^(Window|.*(with|without) ray tracing)' "$log" || wrong "the log does not name the graphics card"
  # Files are replaced now, and Windows is not as patient there as Linux.
  click again "$game/qooked.exe" -window -width 320 -height 200 +map lq_e1m1 +alias show "wait;wait;crosshair 0;toggleconsole;wait;quit" +show
  ended 0 200 again
  grep -q 'sensitivity "7"' "$mine/id1/config.cfg" && ok "the second start has kept the settings" || wrong "the settings were lost"
  grep -q 'crosshair "0"' "$mine/id1/config.cfg" || wrong "the second start has saved nothing"
  [ -s "$mine/qooked.previous.log" ] || wrong "there is no qooked.previous.log"
  [ -z "$(find "$mine" -name '*.new')" ] || wrong "a file could not be replaced"
}

title() {
  click title "$game/qooked.exe"
  written qooked.log || return
  window '^Qooked' || return
  await 'Using protocol' 60 || return
  drawn 01_title "$win" || return
  sleep 15; snap 02_later
  xd windowactivate "$win"; xd key alt+F4
  ended 0 60 title
  cp "$log" "$here/title.log"
  [ -s "$mine/id1/config.cfg" ] || wrong "it saved no settings"
}

mode() {
  # Without effects there is nothing but the song in the sound.
  export SDL_AUDIO_DRIVER=disk SDL_AUDIO_DISK_OUTPUT_FILE=$here/sound.raw
  click mode "$game/qooked.exe" "${small[@]}" +volume 0 +bgmvolume 1
  written qooked.log && window '^Qooked' && await 'Using protocol' 60 && drawn 01_title "$win" || return
  local shot
  tick
  keys Escape Return; snap 02_solo
  keys Down; snap 03_ultraqooked
  xd key Return
  await 'Using protocol' 60 && await '^ULTRAQOOKED *$' 60 || return
  ok "the console says $said"
  save || return
  xd keydown w; sleep 1.5; snap 04_runs; xd keydown space; sleep 6; xd keyup space; xd keyup w; snap 05_hopped
  save
  shot=$(ls -t "$mine"/id1/*.sav | sed -n 1p)
  sed -n 2p "$shot" | grep -q '^UQ_' && [ "$(tail -1 "$shot" | tr -d '\r')" = "//ultraqooked 1" ] && ok "the saved game knows its mode" || wrong "the saved game does not say ULTRAQOOKED"
  cp "$shot" "$here/"
  sleep 2; xd key alt+F4
  ended 0 60 mode
  cp "$log" "$here/mode.log"
  python3 -I - "$here/sound.raw" <<'P' && ok "the song is heard" || wrong "the song is not heard as it should be"
import array, sys
a = array.array('f'); a.frombytes(open(sys.argv[1], 'rb').read()[: 48000 * 8 * 200 // 8 * 8])
peak = max((abs(v) for v in a), default=0)
loud = sum(1 for i in range(0, len(a), 4800) if any(abs(v) > 0.003 for v in a[i:i + 4800:16]))
print(f'sound: {len(a) / 96000:.1f} s, peak {peak:.2f}, heard in {loud} of {len(a) // 4800} twentieths of a second')
sys.exit(0 if 0.1 < peak <= 1.0 and loud > 200 else 1)
P
  rm -f "$here/sound.raw"
}

# Two games at once: what `begin` and `window` found for each of them.
declare -A who_run who_log who_win who_seen
remember() { who_run[$1]=$run who_log[$1]=$log who_win[$1]=$win who_seen[$1]=$seen; }
turn() { # NAME: from now on everything is about this one
  if [ -n "${now:-}" ]; then who_seen[$now]=$seen; fi
  now=$1 run=${who_run[$1]} log=${who_log[$1]} win=${who_win[$1]} seen=${who_seen[$1]}
  [ -z "$win" ] || front "$win"
}
in_game() { await 'Using protocol 999' 60 && await '^ULTRAQOOKED' 60; }   # only in that mode the console names a song
join_from_menu() { # Online, Join Game, "Search for local games...", then the first game of the list. Return does nothing as long as there is none
  local n had=$(grep -c 'Using protocol 999' "$log")
  keys Escape Home Down Return Home Return Home Down Return
  sleep 3; snap "$1"
  for ((n = 0; n < 30; n++)); do
    if [ "$(grep -c 'Using protocol 999' "$log")" -gt "$had" ]; then break; fi
    keys Return; sleep 1
  done
  in_game
}
net() {
  local now='' other
  begin host "${small[@]}" +name Host +bind F4 changelevel start
  window '^Qooked' && remember host || return
  other=$win
  begin guest "${small[@]}" +name Guest +bind F6 disconnect +bind F7 connect 127.0.0.1
  window '^Qooked' "$other" && remember guest || return
  timeout 5 xdotool windowmove "${who_win[host]}" 20 60 windowmove "${who_win[guest]}" 420 60
  turn host; await 'Using protocol' 90 && drawn 01_host "$win" || return
  turn guest; await 'Using protocol' 90 && drawn 01_guest "$win" || return
  # Online, Start Game: the mode, and from the first group of maps one back to the last, those for playing against each other.
  turn host; keys Escape Home Down Return Home Down Return Home Down Right Up Up Up Left; snap 02_start_game
  keys Home Return; in_game || return
  turn guest; join_from_menu 03_join_game || return
  ok "the guest found the game in its menu"
  turn host; await '^Guest joined the server' 30
  sleep 2; snap 04_together
  # On to a map where all begin in the same hall and look to its middle.
  keys F4; in_game; turn guest; in_game && ok "both are on the next map"
  sleep 2; snap 05_next_map
  keys F6; turn host; await '^Guest left the server' 30 && ok "the host reads that the guest left"
  turn guest; keys F7; in_game; turn host; await '^Guest joined the server' 30 && ok "the guest is back"
  xd key alt+F4; ended 0 60 host
  turn guest; await '^Server disconnected' 30 && ok "the guest reads that the host ended"
  snap 06_host_is_gone
  xd key alt+F4; ended 0 60 guest
}

type_to_server() { front "$console"; timeout 20 xdotool type --delay 40 -- "$1"; xd key Return; }
server() {
  local line=$(tr -d '\r' < "$game/README-WINDOWS.txt" | sed -nE 's/^ *(start qooked\.exe -dedicated.*)/\1/p') console now='' code
  [ -n "$line" ] || { wrong "README-WINDOWS.txt has no line for a server.bat"; return; }
  printf '%s\r\n' "$line" > "$game/server.bat"
  click bat "$game/server.bat"
  wait "$run"   # the .bat ends at once, the server that it has started does not
  # That one has no number here. So whoever asks whether the program still runs asks about this shell, which lasts as long as this Windows.
  run=$BASHPID
  written server.log || return
  window '^Qooked server' && console=$win || return
  await '^The server runs: 8 places, map lqdm1, UDP port 26000' 30 && ok "$said"
  type_to_server status; await '^players: +0 active \(8 max\)' 20 && ok "its window takes commands"
  snap 01_status
  win=''; remember server; turn server
  begin player "${small[@]}" +name Player +connect 127.0.0.1
  window '^Qooked$' && remember player || return
  now='' ; turn player; in_game && drawn 02_player "$win"
  turn server; await '^Player entered the game' 30 && ok "a player came"
  type_to_server 'say hello from the window'
  turn player; await 'hello from the window' 30 && ok "the player reads what is typed there"
  sleep 2; snap 03_both
  type_to_server quit
  await '^Server disconnected' 30 && ok "the player reads that the server ended"
  front "$win"; xd key alt+F4; ended 0 60 player
  for _ in $(seq 100); do timeout 2 xdotool search --onlyvisible --name '^Qooked server' > /dev/null 2>&1 || break; sleep 0.1; done
  timeout 2 xdotool search --onlyvisible --name '^Qooked server' > /dev/null 2>&1 && wrong "the window of the server is still there"
  cp "$mine/server.log" "$here/server.log"
  grep -q '^The server ends' "$mine/server.log" && wrong "it ended by a signal and not by quit"

  # Commands from a file, text into a file: no window. A slip in the name of the map leads to the map `start`.
  printf 'echo This was in the file\nstatus\nmap lqdm2\nstatus\nquit\n' > "$here/commands.txt"
  (cd "$game" && timeout 60 "$wine" qooked.exe -dedicated 8 +map nowhere < "$here/commands.txt" > "$here/led.txt" 2>&1); code=$?
  [ $code = 0 ] && ok "a server with commands from a file ends with quit" || wrong "a server with commands from a file ends with $code"
  for line in "Couldn't spawn server maps/nowhere.bsp" 'This was in the file' 'map: +start' 'map: +lqdm2'; do
    grep -qE "$line" "$here/led.txt" || wrong "its text does not say: $line"
  done

  # A second server for the same port says so, and does not wait for ever.
  mkfifo "$here/keys"
  (cd "$game" && exec "$wine" qooked.exe -dedicated 8 +map lqdm1 < "$here/keys" > "$here/one.txt" 2>&1) & run=$!; pids+=("$run")
  exec 8> "$here/keys"
  log=$here/one.txt seen=0; await '^The server runs' 60 || return
  (cd "$game" && timeout 60 "$wine" qooked.exe -dedicated 8 < /dev/null > "$here/two.txt" 2>&1); code=$?
  [ $code = 1 ] && grep -q 'port 26000 is in use' "$here/two.txt" && ok "a second one says that the port is in use" || wrong "a second server ends with $code: $(tail -2 "$here/two.txt")"
  echo status >&8; await '^players: +0 active' 20 && ok "a program that gives commands through a pipe needs no window"
  "$wine" taskkill /IM qooked.exe > /dev/null 2>&1
  await '^The server ends' 20 && ok "taskkill lets it say goodbye"
  exec 8>&-
  ended 0 30 taskkill
  rm "$here/keys"

  # Somebody signs out of Windows, and that ends every program as soon as it has answered.
  rm "$mine/server.log"
  click bat-2 "$game/server.bat"; wait "$run"; run=$BASHPID
  written server.log && await '^The server runs' 60 || return
  timeout 60 "$wine" wineboot --end-session > /dev/null 2>&1
  await '^The server ends' 10 && ok "a server says goodbye when its owner signs out"
}

message() { # NAME CODE [OPTION...]: a window with words appears, goes away with Return, and the program ends with this code
  local name=$1 code=$2
  shift 2
  click "$name" "$game/qooked.exe" "$@"
  written qooked.log
  # The words are in the log before the window is there to take the key.
  window '^Qooked$' && sleep 1 && snap "$name"
  for _ in $(seq 30); do kill -0 "$run" 2> /dev/null || break; xd key Return; sleep 0.3; done
  ended "$code" 15 "$name"
  tail -4 "$log" | sed 's/^/    /'
  cp "$log" "$here/$name.log"
}
errors() {
  message no-data 3 -basedir 'C:\nothing'
  grep -q 'no game data' "$log" || wrong "no-data: the log does not say why"
  message wrong-option 2 -hepl
  grep -q 'unknown option "-hepl"' "$log" || wrong "wrong-option: the log does not say why"
  VK_DRIVER_FILES=/nowhere message no-driver 1 -window
  grep -q 'draws with Vulkan' "$log" || wrong "no-driver: the log does not say why"
  # On a computer whose graphics driver knows no Vulkan there is not even the DLL.
  WINEDLLOVERRIDES="$WINEDLLOVERRIDES;vulkan-1=" message no-vulkan 1 -window
  grep -q 'draws with Vulkan' "$log" || wrong "no-vulkan: the log does not say why"
}

measure() {
  local n report=''
  click measure "$game/measure.bat" -window -width 320 -height 200
  for ((n = 0; n < 300; n += 2)); do
    report=$(find "$game" "$WINEPREFIX/drive_c/users" -path '*measure/report.txt' 2> /dev/null | sed -n 1p)
    if [ -n "$report" ]; then break; fi
    kill -0 "$run" 2> /dev/null || break
    sleep 2
  done
  [ -n "$report" ] || { wrong "there is no report after $n seconds"; snap no-report; return; }
  ok "the first level is in the report after $n s"
  snap 01_measures
  if window '^Qooked'; then xd key alt+F4; fi
  # It opens the folder at the end, with whatever program Wine has for that, and does not wait for it.
  ended 0 60 measure.bat
  [ -s "$(dirname "$report")/qooked.log" ] || wrong "the log is not in the folder of the report"
  cp "$report" "$here/"
}

# Nothing may stay behind on a player's computer: what is in this Windows now that was not there before, outside of the folder of the game?
behind() {
  local new
  "$wineserver" -k 2> /dev/null; "$wineserver" -w 2> /dev/null
  new=$(cd "$WINEPREFIX" && find drive_c -type f | sort | comm -13 "$work/before" -)
  [ -z "$new" ] || wrong "outside of its folder it leaves behind: $(head -5 <<< "$new" | paste -sd' ') ($(wc -l <<< "$new") files)"
  new=$(grep -aiE 'qooked' "$WINEPREFIX"/*.reg | head -3)
  [ -z "$new" ] || wrong "it leaves something behind in the registry: $new"
  [ -n "$new$bad" ] || ok "nothing is left behind"
}

(cd "$work/windows" && find drive_c -type f | sort) > "$work/before"
runs=() all=0
for part in "${parts[@]}"; do
  (
    # Both let others join on the same port, so one of them waits for the other.
    if [ "$part" = server ] && [ -n "${after:-}" ]; then while kill -0 "$after" 2> /dev/null; do sleep 0.5; done; fi
    here=$out/$part
    rm -rf "$here"; mkdir -p "$here" "$work/$part"
    trap 'stop; "$wineserver" -k 2> /dev/null' EXIT
    export WINEPREFIX=$work/$part/windows
    cp -al "$work/windows" "$WINEPREFIX"
    cp -al "$work/zip/$name" "$work/$part/$name"
    game=$work/$part/$name pids=()
    desk
    "$part"
    behind
    find "$here" -name '*.wine.txt' -empty -delete   # Wine itself had nothing to say
    exit $bad
  ) > "$out/$part.log" 2>&1 & runs+=($!)
  pids+=($!)
  if [ "$part" = net ]; then after=$!; fi
done
for r in "${runs[@]}"; do wait "$r" || all=1; done
pids=()
for part in "${parts[@]}"; do cat "$out/$part.log"; done
if [ $all = 0 ]; then echo "The zip for Windows passed, after $((SECONDS - begun)) s."; else echo "The zip for Windows: something is wrong, see above."; fi
exit $all
