#!/usr/bin/env bash
# Starts a Windows program on Linux with Wine, on a screen of its own that nobody sees and without sound.
#
#   tools/windows/wine.sh SECONDS PROGRAM.exe [ARGUMENTS]
#
# The program runs in its own folder, as after a double click, and is stopped after SECONDS (exit code 124). VK_DRIVER_FILES says which
# Vulkan driver of this computer it gets. WINEPREFIX is Wine's folder; without it there is a new one, which goes away again.
set -euo pipefail
secs=${1:?see the top of this file} program=$(readlink -f "${2:?a program}")
shift 2
work=$(mktemp -d "${TMPDIR:-/var/tmp}/qooked-wine.XXXXXX")
screen='' status=0
end() {
  "$server" -k 2> /dev/null || true
  [ -z "$screen" ] || kill "$screen" 2> /dev/null || true
  rm -rf "$work"
}
wine=$(command -v wine64 || command -v wine || echo /usr/lib/wine/wine64)
server=$(command -v wineserver || echo /usr/lib/wine/wineserver64)
trap end EXIT
export WINEPREFIX=${WINEPREFIX:-$work/prefix} WINEDEBUG=${WINEDEBUG:--all} SDL_AUDIO_DRIVER=${SDL_AUDIO_DRIVER:-dummy}
# Nobody asks for .NET or a browser here, and the window that offers them would wait for an answer.
export WINEDLLOVERRIDES="mscoree,mshtml=${WINEDLLOVERRIDES:+;$WINEDLLOVERRIDES}"
mkdir -p "$WINEPREFIX"
# Xvfb takes a free screen and writes its number.
Xvfb -displayfd 3 -screen 0 1920x1080x24 -nolisten tcp 3> "$work/screen" > /dev/null 2>&1 &
screen=$!
for _ in $(seq 100); do [ -s "$work/screen" ] && break; sleep 0.1; done
DISPLAY=:$(cat "$work/screen")
export DISPLAY
cd "$(dirname "$program")"
timeout -k 5 "$secs" "$wine" "$program" "$@" || status=$?
exit $status
