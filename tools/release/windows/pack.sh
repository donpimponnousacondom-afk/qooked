#!/usr/bin/env bash
# Packs what players on Windows download: one zip with one folder, ready to play.
#
#   BLOOD=FOLDER tools/release/windows/pack.sh VERSION PROGRAM SDL3.dll ID1 OUT
#
# ID1 is the folder id1 of LibreQuake (tools/get-data.sh), BLOOD the unpacked Blood release, for its licences.
# Run tools/shaders.sh first. Makes OUT/qooked-vVERSION-windows-x64.zip and its .sha256.
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)
version=$1 program=$2 dll=$3 id1=$4 out=$5
here=$root/tools/release/windows
stop() { echo "pack.sh: $1" >&2; exit 1; }

while IFS= read -r s; do
  [ -s "$root/assets/qooked/shaders/${s#"$root"/pkg/render/shaders/}.spv" ] || stop "$(basename "$s") is not compiled, run tools/shaders.sh"
done < <(find "$root/pkg/render/shaders" -name '*.comp' -o -name '*.vert' -o -name '*.frag')

# The songs of ULTRAQOOKED: every one that the game knows, and none that somebody only tries here.
songs=$(sed -n '/^priv const SONGS/,/^]/s/^ *("\([a-z0-9_]*\)", .*/\1/p' "$root/pkg/q/src/songs.blood")
[ -n "$songs" ] || stop "there is no table of songs in pkg/q/src/songs.blood"
for s in $songs; do [ -s "$root/assets/qooked/music/$s.ogg" ] || stop "assets/qooked/music/$s.ogg is missing"; done
[ -z "$(git -C "$root" status --porcelain --ignored -- assets/qooked/music)" ] || stop "assets/qooked/music is not as in the repository, so it may not be passed on"

# Without these LibreQuake may not be passed on.
for f in COPYING CREDITS README-IMPORTANT-LICENCE-INFO misc-docs/COPYING misc-docs/LibreProgsDeluxe.md freedoom-docs/COPYING.adoc; do
  [ -s "$id1/docs/$f" ] || stop "$id1/docs/$f is missing, LibreQuake may not be passed on without it"
done

# Nothing but the data and the photographs that our own scripts fetch goes to others: no pak of the real Quake, no picture that somebody tried.
known() { # FILE SCRIPT: SCRIPT names this file's SHA-256
  local sum
  sum=$(sha256sum < "$1")
  grep -qF "${sum%% *}" "$root/tools/$2" || stop "$1 is not one of the files that tools/$2 fetches, so it may not be passed on"
}
for f in "$root"/assets/qooked/gfx/env/*; do if [ -e "$f" ]; then known "$f" get-skies.sh; fi; done
for f in "$id1"/*.pak; do known "$f" get-data.sh; done

name=qooked-v$version-windows-x64
mkdir -p "$out"
out=$(cd "$out" && pwd)
dir=$out/$name
rm -rf "$dir" "$out/$name.zip"
mkdir -p "$dir/assets" "$dir/licenses"
cp "$program" "$dir/qooked.exe"
cp "$dll" "$dir/SDL3.dll"
cp -R "$root/assets/qooked" "$dir/assets/"
rm -f "$dir/assets/qooked/shaders/sources.sha256"
cp -R "$id1" "$dir/id1"
cp "$root/LICENSE" "$dir/LICENSE.txt"
cp "$root/CREDITS.md" "$dir/licenses/Qooked-credits.md"
sed "s/@VERSION@/$version/g" "$here/README-WINDOWS.txt" | sed 's/$/\r/' > "$dir/README-WINDOWS.txt"
sed 's/\r*$/\r/' "$here/measure.bat" > "$dir/measure.bat"
cp "$BLOOD/LICENSE" "$dir/licenses/Blood.txt"
cp "$BLOOD/THIRD-PARTY-NOTICES.md" "$dir/licenses/Blood-third-party.md"
cp "$BLOOD/UNICODE-LICENSE.txt" "$dir/licenses/Blood-Unicode.txt"

# The notices of SDL3 and of the parts by others that are in its DLL come from its source, the same archive as in tools/deps/sdl3.sh.
sdl=3.4.22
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

cd "$out"
chmod -R u=rwX,go=rX "$name"
zip -q -9 -r "$name.zip" "$name"
sha256sum "$name.zip" | tee "$name.zip.sha256"
rm -rf "$name"
unzip -l "$name.zip" | awk '{ print $1, $4 }' | grep -vE '/id1/docs/|\.spv$' | head -200
