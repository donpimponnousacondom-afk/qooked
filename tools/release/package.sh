#!/usr/bin/env bash
# Packs what players download.
#
#   tools/release/package.sh VERSION PROGRAM OUT [ID1]
#
# makes OUT/qooked-VERSION-linux-x86_64.tar.gz with the program, our own game files, all licences and a script that fetches
# LibreQuake. ID1 is the folder id1 of LibreQuake; with it there is a second archive, ...-librequake.tar.gz, ready to play.
#
#   BLOOD=FOLDER             the unpacked Blood release, for its licences; by default the folder of `blood`
#   SOURCE_DATE_EPOCH=TIME   date of all files; by default the day that CHANGELOG.md gives this version, or the newest day in it
#   PLAIN=1                  leave the last step out: OUT/NAME.tar is, byte for byte, what is compressed in NAME.tar.gz
#
# The same input gives the same bytes, whatever the commit, the hour and the number of processors.
# Run tools/shaders.sh, tools/deps/sdl3.sh and tools/get-skies.sh first. It works without the skies, and then says so.
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
version=$1 program=$2 out=$3 id1=${4:-}
blood=${BLOOD:-$(dirname "$(readlink -f "$(command -v blood)")")}
files=$root/tools/release/files
sdl=$root/pkg/plat/.deps/sdl3/licenses
id=org.qooked.Qooked
stop() { echo "package.sh: $1" >&2; exit 1; }

day=$(sed -nE "s/^## \[${version//./\\.}\] - ([0-9]{4}-[0-9]{2}-[0-9]{2})\$/\1/p" "$root/CHANGELOG.md")
[ -n "$day" ] || day=$(sed -nE 's/^## \[.*\] - ([0-9]{4}-[0-9]{2}-[0-9]{2})$/\1/p' "$root/CHANGELOG.md" | sort | sed -n '$p')
when=${SOURCE_DATE_EPOCH:-$(date -u -d "${day:?CHANGELOG.md has no date}" +%s)}
# pigz packs with all processors and gives the same bytes with any number of them, but not quite those of gzip.
zip=(gzip -9n)
if command -v pigz > /dev/null; then zip=(pigz -9n); fi

mapfile -t shaders < <(find "$root/pkg/render/shaders" -name '*.comp' -o -name '*.vert' -o -name '*.frag')
for s in "${shaders[@]}"; do
  [ -s "$root/assets/qooked/shaders/${s#"$root"/pkg/render/shaders/}.spv" ] || stop "$(basename "$s") is not compiled, run tools/shaders.sh"
done

# The songs of ULTRAQOOKED: every one that the game knows, and none that somebody only tries here.
songs=$(sed -n '/^priv const SONGS/,/^]/s/^ *("\([a-z0-9_]*\)", .*/\1/p' "$root/pkg/q/src/songs.blood")
[ -n "$songs" ] || stop "there is no table of songs in pkg/q/src/songs.blood"
for s in $songs; do [ -s "$root/assets/qooked/music/$s.ogg" ] || stop "assets/qooked/music/$s.ogg is missing"; done
[ -z "$(git -C "$root" status --porcelain --ignored -- assets/qooked/music)" ] || stop "assets/qooked/music is not as in the repository, so it may not be passed on"

compgen -G "$root/assets/qooked/gfx/env/*.hdr" > /dev/null || echo "package.sh: there are no photographs of skies, so the archives have none" >&2
[ -s "$sdl/SDL3-PARTS.txt" ] || stop "the notices of SDL3 are missing, run tools/deps/sdl3.sh"

# Nothing but the data and the photographs that our own scripts fetch goes to others: no pak of the real Quake, no picture that somebody tried.
known() { # FILE SCRIPT: SCRIPT names this file's SHA-256
  local sum
  sum=$(sha256sum < "$1")
  grep -qF "${sum%% *}" "$root/tools/$2" || stop "$1 is not one of the files that tools/$2 fetches, so it may not be passed on"
}
for f in "$root"/assets/qooked/gfx/env/*; do if [ -e "$f" ]; then known "$f" get-skies.sh; fi; done

mkdir -p "$out"
out=$(cd "$out" && pwd)
work=$(mktemp -d "$out/.pack.XXXXXX")
trap 'rm -rf "$work"' EXIT

pack() { # NAME: makes the archive of the folder $work/NAME
  chmod -R u=rwX,go=rX "$work/$1"
  local tar=(tar --sort=name --mtime="@$when" --owner=0 --group=0 --numeric-owner -C "$work" -cf - "$1")
  if [ -n "${PLAIN:-}" ]; then "${tar[@]}" > "$out/$1.tar"; return; fi
  "${tar[@]}" | "${zip[@]}" > "$out/$1.tar.gz"
  echo "$out/$1.tar.gz: $(stat -c %s "$out/$1.tar.gz") bytes, $(tar -tzf "$out/$1.tar.gz" | wc -l) entries"
}
readme() { # FILE DATA: README.txt, with the paragraph about the game data that fits
  sed -e "s/@VERSION@/$version/g" -e "/^@DATA@\$/{r $files/$2" -e 'd}' "$files/README.txt" > "$1"
}

name=qooked-$version-linux-x86_64
dir=$work/$name
mkdir -p "$dir/assets" "$dir/licenses"
install -m 755 "$program" "$dir/qooked"
cp -R "$root/assets/qooked" "$dir/assets/"
rm -f "$dir/assets/qooked/shaders/sources.sha256"
install -m 755 "$root/tools/get-data.sh" "$files/add-to-menu.sh" "$dir/"
cp "$files/$id.desktop" "$dir/"
cp "$root/assets/icon.svg" "$dir/$id.svg"
cp "$root/LICENSE" "$root/CREDITS.md" "$dir/"
cp "$sdl/SDL3-LICENSE.txt" "$dir/licenses/SDL3.txt"
cp "$sdl/SDL3-PARTS.txt" "$dir/licenses/SDL3-parts.txt"
cp "$blood/LICENSE" "$dir/licenses/Blood.txt"
cp "$blood/THIRD-PARTY-NOTICES.md" "$dir/licenses/Blood-third-party.md"
cp "$blood/UNICODE-LICENSE.txt" "$dir/licenses/Blood-Unicode.txt"
readme "$dir/README.txt" data-fetch.txt
pack "$name"

[ -n "$id1" ] || exit 0
# Without these LibreQuake may not be passed on: BSD-3-Clause for art and sound, GPL-2 for progs.dat and pop.lmp, Freedoom's notice.
for f in COPYING CREDITS README-IMPORTANT-LICENCE-INFO misc-docs/COPYING misc-docs/LibreProgsDeluxe.md freedoom-docs/COPYING.adoc; do
  [ -s "$id1/docs/$f" ] || stop "$id1/docs/$f is missing, LibreQuake may not be passed on without it"
done
for f in "$id1"/*.pak; do known "$f" get-data.sh; done
mv "$dir" "$work/$name-librequake"
name=$name-librequake
dir=$work/$name
cp -R "$id1" "$dir/id1"
rm "$dir/get-data.sh"
readme "$dir/README.txt" data-inside.txt
pack "$name"
