#!/usr/bin/env bash
# Packs what players on Windows download: one zip with one folder, ready to play.
#
#   tools/release/windows/pack.sh VERSION PROGRAM SDL3.dll ID1 OUT
#
# ID1 is the folder id1 of LibreQuake (tools/get-data.sh). Run tools/shaders.sh first. Makes OUT/qooked-vVERSION-windows-x64.zip. The same input
# gives the same bytes, see ../day.sh.
#
#   BLOOD=FOLDER   the unpacked Blood release, for its licences; by default the folder of `blood`
#   UNPACKED=1     leave the last step out: OUT/qooked-vVERSION-windows-x64 is the folder that is in the zip, for a quick trial
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)
here=$root/tools/release/windows
blood=${BLOOD:-$(dirname "$(readlink -f "$(command -v blood)")")}
stop() { echo "pack.sh: $1" >&2; exit 1; }
usage() { sed -n '2,/^set /s/^# \{0,1\}//p' "$0" >&2; exit 64; }

# Nothing but the data and the photographs that our own scripts fetch goes to others: no pak of the real Quake, no picture that somebody tried.
known() { # FILE SCRIPT: SCRIPT names this file's SHA-256
  local sum
  sum=$(sha256sum < "$1")
  grep -qF "${sum%% *}" "$root/tools/$2" || stop "$1 is not one of the files that tools/$2 fetches, so it may not be passed on"
}

check_data() { # ID1
  local f
  # Without these LibreQuake may not be passed on.
  for f in COPYING CREDITS README-IMPORTANT-LICENCE-INFO misc-docs/COPYING misc-docs/LibreProgsDeluxe.md freedoom-docs/COPYING.adoc; do
    [ -s "$1/docs/$f" ] || stop "$1/docs/$f is missing, LibreQuake may not be passed on without it"
  done
  for f in "$1"/*.pak; do known "$f" get-data.sh; done
}
check_assets() {
  local s f
  while IFS= read -r s; do
    [ -s "$root/assets/qooked/shaders/${s#"$root"/pkg/render/shaders/}.spv" ] || stop "$(basename "$s") is not compiled, run tools/shaders.sh"
  done < <(find "$root/pkg/render/shaders" -name '*.comp' -o -name '*.vert' -o -name '*.frag')
  "$root/tools/release/songs.sh" || stop "the songs are not right"
  for f in "$root"/assets/qooked/gfx/env/*; do if [ -e "$f" ]; then known "$f" get-skies.sh; fi; done
}

add_assets() {
  mkdir "$dir/assets" "$dir/licenses"
  cp -R "$root/assets/qooked" "$dir/assets/"
  rm -f "$dir/assets/qooked/shaders/sources.sha256"
  cp "$root/CREDITS.md" "$dir/licenses/Qooked-credits.md"
  cp "$blood/LICENSE" "$dir/licenses/Blood.txt"
  cp "$blood/THIRD-PARTY-NOTICES.md" "$dir/licenses/Blood-third-party.md"
  cp "$blood/UNICODE-LICENSE.txt" "$dir/licenses/Blood-Unicode.txt"
  # Its libraries are linked into the program, and some of their authors want their notices to go along.
  cp "$here/mingw-w64.txt" "$dir/licenses/mingw-w64.txt"

  # The notices of SDL3 and of the parts by others that are in its DLL come from its source.
  local sdl src
  sdl=$("$root/tools/deps/sdl3.sh" --source)
  tar -xzf "$sdl" -C "$work"
  sdl=$(basename "$sdl" .tar.gz)
  src=$work/$sdl
  cp "$src/LICENSE.txt" "$dir/licenses/SDL3.txt"
  {
    echo "SDL ${sdl#SDL3-} holds parts by others. These are their notices."
    printf '\n\nsrc/video/yuv2rgb\n\n'; cat "$src/src/video/yuv2rgb/LICENSE"
    printf '\n\nsrc/libm\n\n'; awk '/\/\*/ { on = 1 } on { print } on && /\*\// { exit }' "$src/src/libm/e_pow.c"
    printf '\n\nsrc/hidapi\n\n'; cat "$src/src/hidapi/LICENSE.txt" "$src/src/hidapi/LICENSE-bsd.txt"
  } > "$dir/licenses/SDL3-parts.txt"
  [ "$(grep -ci copyright "$dir/licenses/SDL3-parts.txt")" -ge 3 ] || stop "a notice of SDL3 is missing"
}
add_program() { # PROGRAM SDL3.dll
  cp "$1" "$dir/qooked.exe"
  cp "$2" "$dir/SDL3.dll"
  cp "$root/LICENSE" "$dir/LICENSE.txt"
  sed "s/@VERSION@/$version/g" "$here/README-WINDOWS.txt" | sed 's/$/\r/' > "$dir/README-WINDOWS.txt"
  local script
  for script in "$here"/*.bat; do sed 's/\r*$/\r/' "$script" > "$dir/$(basename "$script")"; done
}

[ $# = 5 ] || usage
version=$1 name=qooked-v$1-windows-x64
mkdir -p "$5"
out=$(cd "$5" && pwd)
zip=$out/$name.zip when=$("$root/tools/release/day.sh" "$version")
check_assets
check_data "$4"
work=$(mktemp -d "$out/.pack.XXXXXX")
trap 'rm -rf "$work"' EXIT
dir=$work/$name
mkdir "$dir"
cp -R "$4" "$dir/id1"
add_assets
add_program "$2" "$3"
chmod -R u=rwX,go=rX "$dir"
if [ -n "${UNPACKED:-}" ]; then rm -rf "${out:?}/$name"; mv "$dir" "$out/"; exit; fi
find "$dir" -exec touch -d "@$when" {} +
rm -f "$zip"
# Always in the same order, and without the time zone of this computer and the numbers of its users.
(cd "$work" && find "$name" | LC_ALL=C sort | TZ=UTC zip -q -9 -X "$zip" -@)
echo "$zip: $(stat -c %s "$zip") bytes, $(unzip -Z1 "$zip" | wc -l) entries"
unzip -l "$zip" | awk '{ print $1, $4 }' | grep -vE '/id1/docs/|\.spv$' | head -200
