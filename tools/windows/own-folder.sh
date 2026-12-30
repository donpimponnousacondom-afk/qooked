#!/usr/bin/env bash
# The same question as tools/release/own-folder.sh for the Windows program, on Linux with Wine: does it write into its own folder and
# nowhere else? strace sees every file, for Wine opens them as Linux does. The registry is compared before and after.
#
#   tools/windows/own-folder.sh GAME OUT
#
# GAME is the unpacked zip: qooked.exe, SDL3.dll, assets, id1 and the two .bat files. A copy of it is played, in a new Wine with a player who had
# an older version:
#
#   first       started like a double click: takes the files of the older version along, a saved game, a picture, quit
#   again       the second start: the log of the first one stays as qooked.previous.log
#   server      a server without a picture
#   savedir     -savedir with a name that is not English
#   nodata, cannot_write   the messages when something is missing
#   measure     measure.bat, stopped after the first level
#   old         remove-old-files.bat, with a no and a yes
#
# What Wine writes for itself does not count: its registry, and its own files in /tmp. OUT gets the logs, and where the program wrote.
# Needs Wine, strace, Xvfb, xdotool, xwininfo, python3 and a driver for Vulkan, see tools/windows/wine.sh.
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
[ $# = 2 ] || { sed -n '2,/^set /s/^# \{0,1\}//p' "$0" | sed '$d' >&2; exit 64; }
from=$(cd "$1" && pwd)
out=$(mkdir -p "$2" && cd "$2" && pwd)
work=$(mktemp -d "${WORK:-/var/tmp}/own-folder.XXXXXX")
wine=$(command -v wine64 || command -v wine || echo /usr/lib/wine/wine64)
server=$(command -v wineserver || echo /usr/lib/wine/wineserver64)
game=$work/game bad=0 xserver=''
trap '"$server" -k 2> /dev/null; kill $xserver 2> /dev/null; chmod -R u+w "$work"; rm -rf "$work"' EXIT
cp -R "$from" "$game"
chmod -R u+w "$game"
rm -rf "$game/player"
wrong() { echo "WRONG ($name): $*"; bad=1; }

# Mesa's store of shaders stands here for that of a driver on Windows, which a program cannot switch off.
export WINEPREFIX=$work/prefix WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" SDL_AUDIO_DRIVER=dummy HOME=$work/home
export MESA_SHADER_CACHE_DIR=${MESA_SHADER_CACHE_DIR:-$work/driver} XDG_RUNTIME_DIR=$work/run
mkdir -p "$HOME" "$XDG_RUNTIME_DIR" "$WINEPREFIX"
Xvfb -displayfd 3 -screen 0 1024x640x24 -nolisten tcp 3> "$work/display" > /dev/null 2>&1 &
xserver=$!
for _ in $(seq 100); do if [ -s "$work/display" ]; then break; fi; sleep 0.1; done
DISPLAY=:$(cat "$work/display")
export DISPLAY

# With Wine a program has its server open the files that it writes to. So strace has to see a server that begins with the program.
stop_wine() { "$server" -k 2> /dev/null || true; "$server" -w 2> /dev/null || true; }
name=wine
# Wine sets itself up, and a program with a window and a server of ours let it make what it makes only once.
"$wine" wineboot -i > "$out/wine.txt" 2>&1
"$wine" start /wait winver > /dev/null 2>&1 & sleep 5; stop_wine; wait $! || true
data=$("$wine" cmd /c 'echo %APPDATA%' 2> /dev/null | tr -d '\r')
old="$WINEPREFIX/drive_c/$(sed 's|^[A-Za-z]:\\||; s|\\|/|g' <<< "$data")/qooked"

registry() { "$server" -w; grep -hv '^#time\|^;' "$WINEPREFIX"/*.reg | sed -E 's/^(\[.*\]) [0-9]+$/\1/' | awk '/^\[/ { key = $0; next } NF { print key " " $0 }' | sort; }
folder=$game
traced() { # NAME SECONDS PROGRAM...: runs it and looks where it wrote. It gets no terminal and no pipe, as after a double click
  local seconds=$2 code=0 begun=$SECONDS
  name=$1
  shift 2
  rm -rf "$work/log" && mkdir "$work/log"
  stop_wine
  (cd "$game" && exec timeout -k 60 "$seconds" strace -ff --seccomp-bpf -y -s 4096 -e trace=%file,fchdir,clone,clone3,fork,vfork,io_uring_setup -o "$work/log/pid" "$wine" "$@") > "$out/$name.txt" 2>&1 &
  local run=$!
  if [ -n "${THEN:-}" ]; then "$THEN" $run; fi
  wait $run || code=$?
  [ $code = "${CODE:-0}" ] || [ "${CODE:-0}" = any ] || wrong "exit code $code instead of ${CODE:-0}"
  (cd "$game" && "$root/tools/release/own-folder.py" "$folder" "$work/log") > "$out/$name.paths.txt" || true
  # Microsoft's DirectInput makes a key in the registry for every program that uses it. Wine's does not, so this looks for the library.
  if grep -qs 'dinput8\?\.dll' "$work/log"/pid.*; then wrong "it loads DirectInput"; fi
  local other
  # Wine's own: the files of its server in /tmp, its registry, and where Mesa plays the driver of a Windows computer.
  other=$(grep '^OUTSIDE' "$out/$name.paths.txt" |
    grep -vE "^OUTSIDE  (/tmp/\\.?wine-|$WINEPREFIX/([a-z]+\\.reg|reg[0-9a-f]+\\.tmp|\\.update-timestamp) |$MESA_SHADER_CACHE_DIR(/| ))" || true)
  if [ -z "$other" ]; then echo "ok ($name, $((SECONDS - begun)) s): $(grep -c '^  ' "$out/$name.paths.txt") files and folders written inside, none outside"
  else wrong "it writes elsewhere"; echo "$other"; fi
}
there() { local f; for f; do [ -s "$game/player/$f" ] || wrong "there is no player/$f"; done; }
said() { grep -qE -- "$1" "$2" || { wrong "$2 never says: $1"; tail -20 "$2"; }; }
click() { # PID: closes the message in a window
  local n seen=''
  for ((n = 0; n < 200; n++)); do
    kill -0 "$1" 2> /dev/null || break
    if [[ $(xwininfo -root -tree 2> /dev/null) == *'"Qooked"'* ]]; then seen=1; xdotool key Return; fi
    sleep 0.3
  done
  [ -n "$seen" ] || wrong "there was no message in a window"
}

# What an older version left in %APPDATA%\qooked: the same program writes the same files.
mkdir -p "$old/id1"
w20=$(printf 'wait;%.0s' $(seq 20))
cat > "$old/id1/autoexec.cfg" <<C
alias w20 "$w20"
alias older "w20;w20;save boss;sensitivity 7;toggleconsole;wait;quit"
alias first "w20;sensitivity;load boss;w20;w20;screenshot;save one;w20;toggleconsole;wait;quit"
alias again "w20;load one;w20;toggleconsole;wait;quit"
C
printf '%s\n' 'r_quality "0"' 'vid_vsync "0"' 'vid_width "320"' 'vid_height "200"' > "$old/id1/config.cfg"
echo 'map start' > "$old/history.txt"
folder=$old traced older 300 start /wait qooked.exe -savedir "$data\\qooked" -window +map start +older
[ -s "$old/id1/boss.sav" ] || { wrong "there is no saved game to take along"; exit 1; }
before=$(registry)
in_old() { (cd "$old" && find . -type f -printf '%p %s %T@\n' | sort); }
files=$(in_old)

traced first 300 start /wait qooked.exe -window +map start +first
there history.txt shaders.bin qooked.log id1/{config.cfg,autoexec.cfg,boss.sav,one.sav,qooked0000.png}
said 'your settings, 1 saved game' "$game/player/qooked.log"
said '^"sensitivity" is "7"' "$game/player/qooked.log"
said 'Loading game from boss.sav' "$game/player/qooked.log"
traced again 300 start /wait qooked.exe -window +map start +again
there qooked.previous.log
said 'your settings, 1 saved game' "$game/player/qooked.previous.log"
stop() { # PID, as soon as the server runs
  local n
  for ((n = 0; n < 40; n++)); do if grep -qs 'The server runs' "$game/player/server.log"; then break; fi; sleep 1; done
  sleep 1
  "$wine" taskkill /im qooked.exe > /dev/null 2>&1 || true
}
THEN=stop traced server 60 start /wait qooked.exe -dedicated 2 +map lqdm1
said 'The server ends' "$game/player/server.log"
folder=$work/mine traced savedir 300 start /wait qooked.exe -savedir "Z:${work//\//\\}\\mine\\Spiele für Zoë" -window -width 320 -height 200 +map start +wait +toggleconsole +wait +quit
[ -s "$work/mine/Spiele für Zoë/qooked.log" ] && [ -s "$work/mine/Spiele für Zoë/id1/config.cfg" ] || wrong "log and settings are not in the folder of -savedir: $(cd "$work" && find mine)"
CODE=3 THEN=click traced nodata 60 start /wait qooked.exe -basedir "C:\\nowhere"
# Root may write everywhere, so it has to give that up first. The server of Wine keeps what it may.
mkdir "$work/theirs"
cp "$game"/qooked.exe "$game"/SDL3.dll "$work/theirs/"
chmod 555 "$work/theirs"
cannot=()
if [ "$(id -u)" = 0 ]; then cannot=(setpriv --bounding-set=-all --inh-caps=-all); fi
plain=$wine
printf '#!/bin/sh\nexec %s "%s" "$@"\n' "${cannot[*]}" "$plain" > "$work/wine"
chmod +x "$work/wine"
wine=$work/wine folder=$work/theirs CODE=1 THEN=click traced cannot_write 60 "Z:${work//\//\\}\\theirs\\qooked.exe"
report() { # PID, as soon as there is a report. At the end measure.bat opens its folder, and that window would stay for ever
  local n
  for ((n = 0; n < 280; n++)); do if [ -s "$game/player/id1/measure/report.txt" ] || ! kill -0 "$1"; then break; fi; sleep 1; done
  "$wine" taskkill /im qooked.exe > /dev/null 2>&1 || true
  for ((n = 0; n < 60; n++)); do if [ -e "$game/player/id1/measure/qooked.log" ]; then break; fi; sleep 1; done
  sleep 3
  "$server" -k || true
}
THEN=report CODE=any traced measure 400 cmd /c measure.bat -window -width 320 -height 200
there id1/measure/report.txt id1/measure/qooked.log

name=registry
after=$(registry)
own=$(diff <(echo "$before") <(echo "$after") | grep -i qooked || true)
if [ -z "$own" ]; then echo "ok: nothing about Qooked in the registry"; else wrong "$own"; fi
diff <(echo "$before") <(echo "$after") > "$out/registry.txt" || true
name=old
[ "$files" = "$(in_old)" ] || wrong "the old folder has changed"
# Wine takes everything that waits in the pipe for the answer, so there is only that.
printf 'no\n' | (cd "$game" && "$wine" cmd /c remove-old-files.bat) > "$out/old-no.txt" 2>&1 || true
[ "$files" = "$(in_old)" ] || wrong "it deletes although the answer was no"
printf 'yes\n' | (cd "$game" && "$wine" cmd /c remove-old-files.bat) > "$out/old.txt" 2>&1 || true
if [ -e "$old" ]; then wrong "the old folder is still there"; tail -5 "$out/old.txt"; else echo "ok (old): the old folder is gone"; fi
[ $bad = 0 ]
