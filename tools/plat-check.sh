#!/bin/bash
# Drives build/platdemo on a private X display with real X11 input and says what is missing.
#
#   blood build qooked.platdemo.main -o build/platdemo && tools/capped tools/plat-check.sh OUT_DIR
#
# Needs Xvfb, xdotool, xwininfo, openbox and lavapipe. Leaves the log and the recorded sound in OUT_DIR.
set -u
out=$(mkdir -p "$1" && cd "$1" && pwd)
demo=$(cd "$(dirname "$0")/.." && pwd)/build/platdemo
d=${2:-479}
export DISPLAY=:$d SDL_VIDEO_DRIVER=x11 SDL_AUDIO_DRIVER=disk SDL_AUDIO_DISK_OUTPUT_FILE=$out/tone.raw
export VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.json XDG_DATA_HOME=$out/data
unset WAYLAND_DISPLAY
pids=()
stop() { for p in "${pids[@]}"; do kill "$p" 2>/dev/null; done; }
trap stop EXIT
xd() { timeout 5 xdotool "$@"; sleep 0.15; }

Xvfb ":$d" -screen 0 1600x900x24 -nolisten tcp -noreset > "$out/xvfb.log" 2>&1 < /dev/null & pids+=($!)
for _ in $(seq 50); do timeout 2 xdotool getdisplaygeometry > /dev/null 2>&1 && break; sleep 0.1; done
openbox > "$out/openbox.log" 2>&1 < /dev/null & pids+=($!)
# A window that is there before the window manager never gets the keyboard.
for _ in $(seq 300); do timeout 2 xdotool get_desktop > /dev/null 2>&1 && break; sleep 0.1; done
timeout 60 stdbuf -oL "$demo" --tone > "$out/demo.log" 2>&1 < /dev/null & run=$!
pids+=("$run")
w=
for _ in $(seq 80); do
  w=$(timeout 2 xdotool search --onlyvisible --name "Qooked platform demo" 2>/dev/null | head -1)
  [ -n "$w" ] && break
  sleep 0.1
done
[ -n "$w" ] || { echo "no window"; cat "$out/demo.log"; exit 1; }
sleep 1
xd windowactivate "$w"
xd key a
xd key shift+F1
xd key KP_7
xd mousemove 700 400
for b in 1 2 3 4 5; do xd click $b; done
xd key m                                  # grab: from here on every motion is raw
xd mousemove_relative -- 25 -7
for _ in 1 2 3 4 5 6 7 8 9 10; do xd mousemove_relative -- 200 0; done
timeout 5 ffmpeg -loglevel error -y -f x11grab -video_size 1600x900 -i "$DISPLAY" -frames:v 1 "$out/window.png" < /dev/null
timeout 20 xterm -geometry 20x5+1300+700 > /dev/null 2>&1 < /dev/null & other=$!
pids+=("$other")
sleep 1.5                                 # another window takes the focus
kill $other 2>/dev/null
sleep 0.7
xd windowactivate "$w"
xd key m
xd key t
xd type 'hi~'
xd key t
xd windowsize "$w" 900 600
sleep 0.3
xd key F11
sleep 0.7
xd key F11
sleep 0.7
# Two clicks on the title bar fill the screen with the window. It has to take a size all the same.
read -r x y < <(timeout 2 xwininfo -id "$w" | awk '/Absolute upper-left/ { print $NF }' | xargs)
xd mousemove $((x + 200)) $((y - 10)) click --repeat 2 --delay 60 1
sleep 0.7
xd key s
sleep 0.7
xd key Escape
for _ in $(seq 30); do kill -0 $run 2>/dev/null || break; sleep 0.1; done
wait $run; code=$?

bad=0
want() { grep -qE -- "$1" "$out/demo.log" || { echo "MISSING: $1"; bad=1; }; }
[ "$code" = 0 ] || { echo "exit code $code"; bad=1; }
want '^drivers x11/disk'
want '^vulkan surface.*present 1 extent 1280x720'
want '^key a true'; want '^key SHIFT true'; want '^key F1 true'; want '^key KP_HOME true'
want '^key MOUSE1 true'; want '^key MOUSE2 true'; want '^key MOUSE3 true'; want '^key MWHEELUP true'; want '^key MWHEELDOWN true'
[ "$(grep -c '^key MOUSE. true' "$out/demo.log")" = 3 ] || { echo "a click was counted twice"; bad=1; }
want '^mouse 25.0 -7.0'
[ "$(grep -c '^mouse 200.0 0.0' "$out/demo.log")" = 10 ] || { echo "raw motion was not exact"; bad=1; }
want '^focus false, grabbed false'; want '^focus true, grabbed true'
want '^char 104'; want '^char 105'; want '^char 126'
want '^window 900x600'
want 'pixels 1600x900.*fullscreen true'
want '^window 1600x8.*fullscreen false maximized true'
grep '^window' "$out/demo.log" | tail -1 | grep -q '^window 800x500 .* maximized false' || { echo "a window that fills the screen took no size"; bad=1; }
want '^closed'
python3 -I - "$out/tone.raw" <<'P' || bad=1
import array, math, sys
a = array.array('f'); a.frombytes(open(sys.argv[1], 'rb').read()[: 8 * 48000 * 60 // 8 * 8])
ok = True
for name, first, hz in (('left', 0, 440), ('right', 1, 660)):
    s = a[first::2]
    on = next((i for i, v in enumerate(s) if v), None)
    if on is None: print(name, 'is silent'); ok = False; continue
    s = s[on:on + 48000]                 # one second: rising zero crossings are the frequency
    n = sum(1 for p, q in zip(s, s[1:]) if p <= 0 < q)
    peak = max(abs(v) for v in s)
    print(f'sound {name}: {n} Hz, peak {peak:.3f}')
    if abs(n - hz) > 2 or abs(peak - 0.2) > 0.01: ok = False
zero = longest = 0
for v in a[0::2]:
    zero = zero + 1 if v == 0 else 0
    longest = max(longest, zero)
print(f'sound: {len(a) / 96000:.1f} s recorded, longest silence {longest / 48000:.2f} s')
if longest < 48000: print('the sound went on without focus'); ok = False
sys.exit(0 if ok else 1)
P
# The last words of Blood have to be in the log and where stderr leads, however quickly the program is gone. Twenty times, for luck is no proof.
mkdir -p "$out/trap"
for n in $(seq 20); do
  rm -f "$out"/trap/*
  "$demo" --trap "$out/trap" > /dev/null 2> "$out/trap/stderr.txt"; code=$?
  sleep 0.1
  for f in platdemo.log stderr.txt; do
    [ $code = 101 ] && grep -q '^blood trap: bounds_check' "$out/trap/$f" || { echo "a trap, time $n: exit code $code, and in $f: $(cat "$out/trap/$f")"; bad=1; }
  done
done
[ $bad = 0 ] && echo "platform check passed"
exit $bad
