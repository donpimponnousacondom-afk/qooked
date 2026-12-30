#!/usr/bin/env bash
# Packs what players on Windows download: one zip with one folder, ready to play.
#
#   BLOOD=FOLDER tools/release/windows/pack.sh VERSION PROGRAM SDL3.dll ID1 OUT
#
# ID1 is the folder id1 of LibreQuake (tools/get-data.sh), BLOOD the unpacked Blood release, for its licences.
# Run tools/shaders.sh first. Makes OUT/qooked-vVERSION-windows-x64.zip and its .sha256.
#
# The same in three steps, one after the other. GitHub's computers do the first two while others still build the program:
#
#   tools/release/windows/pack.sh VERSION --data ID1 OUT                     begins the zip, with LibreQuake
#   BLOOD=FOLDER tools/release/windows/pack.sh VERSION --assets OUT          adds shaders, songs, skies and licences
#   tools/release/windows/pack.sh VERSION --program PROGRAM SDL3.dll OUT     adds the program and what is to be read first
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)
here=$root/tools/release/windows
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
  local s f songs
  while IFS= read -r s; do
    [ -s "$root/assets/qooked/shaders/${s#"$root"/pkg/render/shaders/}.spv" ] || stop "$(basename "$s") is not compiled, run tools/shaders.sh"
  done < <(find "$root/pkg/render/shaders" -name '*.comp' -o -name '*.vert' -o -name '*.frag')
  # The songs of ULTRAQOOKED: every one that the game knows, and none that somebody only tries here.
  songs=$(sed -n '/^priv const SONGS/,/^]/s/^ *("\([a-z0-9_]*\)", .*/\1/p' "$root/pkg/q/src/songs.blood")
  [ -n "$songs" ] || stop "there is no table of songs in pkg/q/src/songs.blood"
  for s in $songs; do [ -s "$root/assets/qooked/music/$s.ogg" ] || stop "assets/qooked/music/$s.ogg is missing"; done
  [ -z "$(git -C "$root" status --porcelain --ignored -- assets/qooked/music)" ] || stop "assets/qooked/music is not as in the repository, so it may not be passed on"
  for f in "$root"/assets/qooked/gfx/env/*; do if [ -e "$f" ]; then known "$f" get-skies.sh; fi; done
}

# Each step puts its files into the folder and that into the zip, and takes the folder away again.
begin() { rm -rf "$dir"; mkdir -p "$dir"; }
add() {
  chmod -R u=rwX,go=rX "$dir"
  (cd "$out" && zip -q -9 -r "$name.zip" "$name")
  rm -rf "$dir"
}
add_data() { # ID1
  rm -f "$zip" "$zip.sha256"
  begin
  cp -R "$1" "$dir/id1"
  add
}
add_assets() {
  begin
  mkdir "$dir/assets" "$dir/licenses"
  cp -R "$root/assets/qooked" "$dir/assets/"
  rm -f "$dir/assets/qooked/shaders/sources.sha256"
  cp "$root/CREDITS.md" "$dir/licenses/Qooked-credits.md"
  cp "$BLOOD/LICENSE" "$dir/licenses/Blood.txt"
  cp "$BLOOD/THIRD-PARTY-NOTICES.md" "$dir/licenses/Blood-third-party.md"
  cp "$BLOOD/UNICODE-LICENSE.txt" "$dir/licenses/Blood-Unicode.txt"

  # The notices of SDL3 and of the parts by others that are in its DLL come from its source, the same archive as in tools/deps/sdl3.sh.
  local sdl=3.4.22 src
  work=$(mktemp -d)
  trap 'rm -rf "$work"' EXIT
  curl -fsSL --retry 3 -o "$work/sdl.tgz" "https://github.com/libsdl-org/SDL/releases/download/release-$sdl/SDL3-$sdl.tar.gz"
  echo "60311d7eb782ba4db8dcf29c01c25e04071973a464a31dd96016dcdbe3ec9427  $work/sdl.tgz" | sha256sum -c --quiet
  tar -xzf "$work/sdl.tgz" -C "$work"
  src=$work/SDL3-$sdl
  cp "$src/LICENSE.txt" "$dir/licenses/SDL3.txt"
  {
    echo "SDL $sdl holds parts by others. These are their notices."
    printf '\n\nsrc/video/yuv2rgb\n\n'; cat "$src/src/video/yuv2rgb/LICENSE"
    printf '\n\nsrc/libm\n\n'; awk '/\/\*/ { on = 1 } on { print } on && /\*\// { exit }' "$src/src/libm/e_pow.c"
    printf '\n\nsrc/hidapi\n\n'; cat "$src/src/hidapi/LICENSE.txt" "$src/src/hidapi/LICENSE-bsd.txt"
  } > "$dir/licenses/SDL3-parts.txt"
  [ "$(grep -ci copyright "$dir/licenses/SDL3-parts.txt")" -ge 3 ] || stop "a notice of SDL3 is missing"
  add
}
add_program() { # PROGRAM SDL3.dll
  # Whoever does it step by step may have left one out.
  local part
  for part in id1/pak0.pak id1/pak1.pak id1/docs/COPYING assets/qooked/shaders/ licenses/Blood.txt licenses/SDL3-parts.txt; do
    unzip -Z1 "$zip" "$name/$part" > /dev/null 2>&1 || stop "there is no $part in $zip yet, begin with --data and --assets"
  done
  begin
  cp "$1" "$dir/qooked.exe"
  cp "$2" "$dir/SDL3.dll"
  cp "$root/LICENSE" "$dir/LICENSE.txt"
  sed "s/@VERSION@/$version/g" "$here/README-WINDOWS.txt" | sed 's/$/\r/' > "$dir/README-WINDOWS.txt"
  local script
  for script in measure.bat remove-old-files.bat; do sed 's/\r*$/\r/' "$here/$script" > "$dir/$script"; done
  add
  (cd "$out" && sha256sum "$name.zip" | tee "$name.zip.sha256")
  unzip -l "$zip" | awk '{ print $1, $4 }' | grep -vE '/id1/docs/|\.spv$' | head -200
}

[ $# -ge 3 ] || usage
version=$1 name=qooked-v$1-windows-x64
shift
out=${*: -1}
mkdir -p "$out"
out=$(cd "$out" && pwd)
dir=$out/$name zip=$out/$name.zip
case $1:$# in
  --data:3) check_data "$2"; add_data "$2" ;;
  --assets:2) check_assets; add_assets ;;
  --program:4) add_program "$2" "$3" ;;
  -*) usage ;;
  *:4) check_assets; check_data "$3"; add_data "$3"; add_assets; add_program "$1" "$2" ;;
  *) usage ;;
esac
