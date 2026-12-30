#!/usr/bin/env bash
# Does an unpacked Qooked write into its own folder and nowhere else? This plays whole sessions with it, as somebody who had an older
# version, while strace notes every file that is opened for writing, made, renamed or removed. Fails if one of them lies elsewhere.
#
#   tools/release/own-folder.sh GAME OUT [SESSION...]
#
# GAME is the folder from an archive that has the game data (id1). A copy of it is played, for a home folder of its own. The sessions, by
# default all of them but `data`:
#
#   first     the first start takes the files of the older version along; then a map, a saved game of the old version, one of the new, a
#             picture, a demo, quit
#   again     the second start, through a link to the program. Mesa's store of shaders is on this time, as if the player had wished it
#   mod       a mod that still lies in the old folder, and SDL looks for a sound card
#   server    a server without a picture
#   measure   --measure, stopped after the first level
#   refused   the messages: wrong options, no game data, a folder that cannot be written to
#   old       remove-old-files.sh, with a no and a yes
#   data      get-data.sh of the archive without LibreQuake, which is GAME then. ZIP=FILE is what it would download
#
# OUT gets what the program said, NAME.txt, and where it wrote, NAME.paths.txt.
# Needs strace, Xvfb, xdotool, xwininfo, python3 and a driver for Vulkan, lavapipe will do: VK_DRIVER_FILES says which.
set -euo pipefail
tools=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
[ $# -ge 2 ] || { sed -n '2,/^set /s/^# \{0,1\}//p' "$0" | sed '$d' >&2; exit 64; }
from=$(cd "$1" && pwd)
out=$(mkdir -p "$2" && cd "$2" && pwd)
shift 2
sessions=("$@")
[ $# -gt 0 ] || sessions=(first again mod server measure refused old)

work=$(mktemp -d "${WORK:-/var/tmp}/own-folder.XXXXXX")
xserver=''
trap 'kill $xserver 2> /dev/null || true; chmod -R u+w "$work"; rm -rf "$work"' EXIT
game=$work/game home=$work/home bad=0
cp -R "$from" "$game"
chmod -R u+w "$game"
rm -rf "$game/player"
mkdir -p "$home" "$work/run"
wrong() { echo "WRONG ($name): $*"; bad=1; }

Xvfb -displayfd 3 -screen 0 1024x640x24 -nolisten tcp 3> "$work/display" > /dev/null 2>&1 &
xserver=$!
for _ in $(seq 100); do if [ -s "$work/display" ]; then break; fi; sleep 0.1; done
DISPLAY=:$(cat "$work/display")
export DISPLAY

folder=$game more=() # where it may write, and more variables
traced() { # NAME SECONDS CODE PROGRAM...: runs it and looks where it wrote
  local want=$3 seconds=$2 code=0 begun=$SECONDS
  name=$1
  shift 3
  rm -rf "$work/log" && mkdir "$work/log"
  # A new environment: nothing of whoever starts this may tell the program where to write.
  env -i HOME="$home" PATH="$PATH" DISPLAY="$DISPLAY" XDG_RUNTIME_DIR="$work/run" LANG=C.UTF-8 SDL_AUDIO_DRIVER=dummy \
    ${VK_DRIVER_FILES:+VK_DRIVER_FILES="$VK_DRIVER_FILES"} "${more[@]}" \
    timeout -k 60 "$seconds" strace -ff --seccomp-bpf -y -s 4096 -e trace=%file,fchdir,clone,clone3,fork,vfork,io_uring_setup -o "$work/log/pid" "$@" > "$out/$name.txt" 2>&1 < "${INPUT:-/dev/null}" &
  local run=$!
  if [ -n "${THEN:-}" ]; then "$THEN" $run; fi
  wait $run || code=$?
  [ $code = "$want" ] || { wrong "exit code $code instead of $want"; tail -5 "$out/$name.txt"; }
  if XDG_RUNTIME_DIR=$work/run "$tools/own-folder.py" "$folder" "$work/log" > "$out/$name.paths.txt"; then
    echo "ok ($name, $((SECONDS - begun)) s): $(grep ' written inside, ' "$out/$name.paths.txt")"
  else
    wrong "it writes elsewhere"
    grep -v '^  ' "$out/$name.paths.txt"
  fi
}
there() { local f; for f; do [ -s "$game/player/$f" ] || wrong "there is no player/$f"; done; }
said() { grep -qE -- "$1" "$out/$name.txt" || { wrong "it never said: $1"; tail -20 "$out/$name.txt"; }; }
in_home() { (cd "$home" && find . -printf '%p %y %s %T@ %m\n' | sort); }
click() { # PID: closes the message that the program shows in a window of its own
  local n seen=''
  for ((n = 0; n < 200; n++)); do
    kill -0 "$1" 2> /dev/null || break
    if [[ $(xwininfo -root -tree 2> /dev/null) == *'"Qooked"'* ]]; then seen=1; xdotool key Return; fi
    sleep 0.2
  done
  [ -n "$seen" ] || wrong "there was no message in a window"
}

# What an older version left in ~/.local/share/qooked: the game itself writes it, for the files are the same. Before that somebody put a mod
# there, and commands that play by themselves.
old=$home/.local/share/qooked
older() {
  mkdir -p "$old/id1" "$old/mymod/maps" "$home/.local/share/applications"
  local w20
  w20=$(printf 'wait;%.0s' $(seq 20))
  cat > "$old/id1/autoexec.cfg" <<C
alias w20 "$w20"
alias older "w20;w20;save boss;screenshot;record run;w20;stop;sensitivity 7;toggleconsole;wait;quit"
alias first "w20;w20;sensitivity;load boss;w20;w20;screenshot;save one;record new;w20;stop;condump;writeconfig mine;toggleconsole;wait;quit"
alias again "w20;load one;w20;w20;toggleconsole;wait;quit"
alias mod "w20;w20;save one;screenshot;w20;toggleconsole;wait;quit"
C
  printf '%s\n' 'r_quality "0"' 'vid_vsync "0"' 'vid_width "320"' 'vid_height "200"' > "$old/id1/config.cfg"
  echo 'map start' > "$old/history.txt"
  cp "$old/id1/autoexec.cfg" "$old/mymod/"
  cp "$game/id1/maps/lqdm1.bsp" "$old/mymod/maps/mine.bsp"
  touch "$home/.local/share/applications/org.qooked.Qooked.desktop"
  folder=$old traced older 300 0 "$game/qooked" -savedir "$old" -window -condebug +map start +older
  [ ! -e "$game/player" ] || wrong "-savedir names another folder, but there is one beside the program"
  [ -s "$old/id1/boss.sav" ] || { wrong "there is no saved game to take along"; exit 1; }
  before=$(in_home)
}

name=start
case " ${sessions[*]} " in *" data "*) ;; *) older ;; esac
for s in "${sessions[@]}"; do
  case $s in
    first)
      traced first 300 0 "$game/qooked" -window -condebug +map start +first
      said 'your settings, 1 saved game, 1 demo, 1 picture'
      said '^"sensitivity" is "7"'
      said 'Loading game from boss.sav'
      there history.txt shaders.bin id1/{config.cfg,autoexec.cfg,boss.sav,run.dem,qooked0000.png,qooked0001.png,one.sav,new.dem,condump.txt,mine.cfg,qconsole.log}
      [ ! -e "$game/player/old-files-unfinished.txt" ] || wrong "the mark of an unfinished copy is still there" ;;
    again)
      more=(MESA_SHADER_CACHE_DISABLE=false)
      mkdir "$work/bin"
      ln -s "$game/qooked" "$work/bin/quake"
      traced again 300 0 "$work/bin/quake" -window +map start +again
      more=()
      if grep -q 'taken along' "$out/again.txt"; then wrong "it takes the old files along a second time"; fi ;;
    mod)
      more=(SDL_AUDIO_DRIVER=)
      traced mod 300 0 "$game/qooked" -window -game mymod +map mine +mod
      more=()
      there mymod/one.sav mymod/config.cfg mymod/qooked0000.png ;;
    server)
      mkfifo "$work/keys"
      { sleep 6; echo status; sleep 1; echo quit; } > "$work/keys" &
      INPUT=$work/keys traced server 60 0 "$game/qooked" -dedicated 2 +map lqdm1
      said '^map: *lqdm1' ;;
    measure)
      stop() { # PID, as soon as there is a report
        local n
        for ((n = 0; n < 280; n++)); do if [ -s "$game/player/id1/measure/report.txt" ] || ! kill -0 "$1"; then break; fi; sleep 1; done
        kill -TERM "$1" || true
      }
      THEN=stop traced measure 300 0 "$game/qooked" --measure -window -width 320 -height 200
      there id1/measure/report.txt ;;   # a slow computer does not get as far as the first picture
    refused)
      traced option 20 2 "$game/qooked" --nosuch
      THEN=click traced nodata 60 3 "$game/qooked" -basedir "$work/nowhere"
      # Root may write everywhere, so it has to give that up first.
      cannot=()
      if [ "$(id -u)" = 0 ]; then cannot=(setpriv --bounding-set=-all --inh-caps=-all); fi
      # A folder where only others may write.
      mkdir "$work/theirs"
      cp "$game/qooked" "$work/theirs/"
      ln -s "$game/id1" "$game/assets" "$work/theirs/"
      chmod 555 "$work/theirs"
      folder=$work/theirs
      THEN=click traced cannot_write 60 1 "${cannot[@]}" "$work/theirs/qooked"
      said 'cannot write into the folder'
      said "^$work/theirs/player\$"
      # Also a server, and there nobody would click.
      traced cannot_serve 20 1 "${cannot[@]}" "$work/theirs/qooked" -dedicated
      said 'move the whole folder'
      folder=$game ;;
    old)
      name=home
      if [ "$before" = "$(in_home)" ]; then echo "ok: the home folder is as it was"; else wrong "the home folder has changed:"; diff <(echo "$before") <(in_home) || true; fi
      name=old
      if echo no | HOME=$home "$game/remove-old-files.sh" > "$out/old-no.txt"; then wrong "a no counts as a yes"; fi
      [ "$before" = "$(in_home)" ] || wrong "it deletes although the answer was no"
      echo yes | HOME=$home "$game/remove-old-files.sh" > "$out/old.txt" || wrong "it cannot delete the old files"
      left=$(cd "$home" && find . ! -type d)
      if [ -z "$left" ] && [ ! -e "$old" ]; then echo "ok (old): nothing is left in the home folder"; else wrong "this is left: $left"; fi ;;
    data)
      more=(${ZIP:+ZIP="$ZIP"})
      traced data 300 0 "$game/get-data.sh"
      more=()
      [ -s "$game/id1/pak1.pak" ] || wrong "there is no id1/pak1.pak"
      [ -z "$(in_home | grep -v '^\. ')" ] || wrong "there is something in the home folder" ;;
    *) echo "own-folder.sh: there is no session $s" >&2; exit 64 ;;
  esac
done
[ $bad = 0 ]
