#!/usr/bin/env bash
# Gets the free game data that Qooked plays with: LibreQuake.
#
#   tools/get-data.sh [FOLDER]         to play: FOLDER/id1, by default beside the program. In a release that is the folder of this script,
#                                      in the source code build/
#   tools/get-data.sh --dev [FOLDER]   for tests: FOLDER/librequake, by default in ~/.cache/qooked, and the link `data` here
#                                      (on Windows, in Git Bash, `full` too, and Windows has to allow you to make links)
#
# Downloads 116 MB from LibreQuake's release page, checks them against the SHA-256 below and unpacks 242 MB (--dev: 430 MB).
# Run it as often as you like: what is already there stays, what is missing is put back. Other files in FOLDER/id1 are not touched, and
# nothing is written anywhere else. LibreQuake's licences are part of the data and end up in id1/docs.
#
#   ZIP=FILE   take the download from this file, or keep it there for the next time
#
# Needs curl and unzip, --dev also python3.
set -euo pipefail
version=v0.09-beta
url=https://github.com/lavenderdotpet/LibreQuake/releases/download/$version/full.zip
zip_sum=623e463b35811216244f9ba15e0c45abc1765288650b5e3d36a899b35e4bcf3d
pak0_sum=08018cb7fc66908881dbae75fbf691125d3f3524fcfddc5c579e8e8877d46382
pak1_sum=0123a39fe034a93cc69ff033f1f707a49d1f64c91833368d38d9a0c70892fe54
# Every other file of its id1, to see whether one is missing.
others=(accessibility.txt dev.cfg zoom{90,120}.cfg style_{fte,ironwail}_{modern,retro}.cfg music/track{02..11}.ogg
  maps/lqdm{1..13}.bsp maps/lqdm{{2..8},10}.lit
  docs/{COPYING,CREDITS,README-IMPORTANT-LICENCE-INFO,README.md,deathmatch-setup-guide.txt}
  docs/freedoom-docs/{COPYING.adoc,CREDITS,README.adoc} docs/misc-docs/{COPYING,LibreProgsDeluxe.md,pop.lmp.md}
  docs/branding/{button.png,header.png,icon.ico,icon.pixel.ico,icon.svg}
  docs/branding/steam/{capsule-tall,capsule-wide,hero,icon,icon.pixel,logo}.png)

say() { printf '%s\n' "$*"; }
stop() { printf 'get-data: %s\n' "$*" >&2; exit 1; }
matches() { [ -f "$2" ] && printf '%s  %s\n' "$1" "$2" | sha256sum -c --status -; }

dev='' folder=''
for word; do
  case $word in
    -h | --help) sed -n '2,/^set /s/^# \{0,1\}//p' "$0" | sed '$d'; exit 0 ;;
    --dev) dev=1 ;;
    -*) stop "I do not know the option $word. Try --help." ;;
    *) [ -z "$folder" ] || stop "one folder is enough. Try --help."; folder=$word ;;
  esac
done
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
beside=$here                                                       # the folder of the program
if [ ! -e "$here/qooked" ] && [ -f "$here/../workspace.blood" ]; then beside=$here/../build; fi
if [ -n "$dev" ]; then
  [ "$beside" != "$here" ] || stop "--dev is for the source code, and this is a release."
  base=${folder:-${XDG_CACHE_HOME:-$HOME/.cache}/qooked}/librequake
  game=$base/full/id1
else
  base=${folder:-$beside}
  game=$base/id1
fi
mkdir -p "$game"
base=$(cd "$base" && pwd) game=$(cd "$game" && pwd)

whole() { # nothing of it is missing
  local f
  for f in "${others[@]}"; do [ -s "$game/$f" ] || return 1; done
  matches $pak0_sum "$game/pak0.pak" && matches $pak1_sum "$game/pak1.pak"
}

if whole; then
  say "LibreQuake $version is already in $game."
else
  # Somebody's own copy of Quake has files with the same names.
  for pak in pak0.pak:$pak0_sum pak1.pak:$pak1_sum; do
    file=$game/${pak%%:*}
    if [ -e "$file" ] && [ -z "$dev" ] && ! matches "${pak#*:}" "$file"; then
      stop "$file is not from LibreQuake $version, so I leave it alone. Move it away or name another folder."
    fi
  done
  command -v unzip > /dev/null || stop "please install unzip first."
  new=$(mktemp -d "$base/.new.XXXXXX")
  trap 'rm -rf "$new"' EXIT
  zip=${ZIP:-$new/full.zip}
  if ! matches $zip_sum "$zip"; then
    command -v curl > /dev/null || stop "please install curl first."
    say "Downloading LibreQuake $version, 116 MB, from github.com/lavenderdotpet/LibreQuake"
    mkdir -p "$(dirname "$zip")"
    how=(-sS)
    [ ! -t 2 ] || how=(--progress-bar)
    curl -fL --proto '=https' --retry 3 --connect-timeout 20 "${how[@]}" -o "$zip.part" "$url" || stop "the download failed."
    matches $zip_sum "$zip.part" || { rm -f "$zip.part"; stop "the download is damaged, its SHA-256 is wrong. Please try again."; }
    mv "$zip.part" "$zip"
  fi
  say "The SHA-256 is right. Unpacking."
  unzip -q "$zip" 'full/id1/*' -d "$new"
  # Moved, not copied: whenever this is stopped, a file is there as a whole or not at all. What you have changed stays.
  (cd "$new/full/id1" && find . -type f -print0) | while IFS= read -r -d '' f; do
    case $f in ./pak[01].pak) ;; *) [ ! -s "$game/$f" ] || continue ;; esac
    mkdir -p "$(dirname "$game/$f")"
    mv -f "$new/full/id1/$f" "$game/$f"
  done
  whole || stop "$game was not written completely. Is the disk full?"
  say "LibreQuake $version is now in $game."
fi

if [ -n "$dev" ]; then
  # The two paks as loose files, for tests that read one file at a time.
  python3 -I - "$base/extracted" "$game/pak0.pak" "$game/pak1.pak" <<'P'
import os, struct, sys
to, paks = sys.argv[1], sys.argv[2:]
want = {}
for pak in paks:                                             # a later pak wins
    with open(pak, "rb") as f:
        magic, start, size = struct.unpack("<4sii", f.read(12))
        if magic != b"PACK": sys.exit(f"get-data: {pak} is not a pak file")
        f.seek(start)
        for name, at, length in struct.iter_unpack("<56sii", f.read(size)):
            name = name.split(b"\0")[0].decode("latin-1")
            if name.startswith("/") or ".." in name.split("/"): sys.exit(f"get-data: {pak} holds the odd name {name}")
            want[name] = (pak, at, length)
new = 0
for name, (pak, at, length) in want.items():
    path = os.path.join(to, name)
    if os.path.isfile(path) and os.path.getsize(path) == length: continue
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(pak, "rb") as f:
        f.seek(at)
        data = f.read(length)
    with open(path + ".part", "wb") as f: f.write(data)
    os.replace(path + ".part", path)
    new += 1
print(f"{len(want)} files from its paks are in {to}, {new} of them new.")
P
  link=$(cd "$here/.." && pwd)/data
  if [ -L "$link" ] || [ ! -e "$link" ]; then
    # Git Bash copies instead of making a link, unless it is told otherwise.
    export MSYS=winsymlinks:nativestrict
    ln -sfn "$base/extracted" "$link"
    # The tests open data/../full. Windows shortens that to full before it looks at the link.
    case $(uname -s) in MINGW* | MSYS*) ln -sfn "$base/full" "${link%/data}/full" ;; esac
    say "The tests find it through the link $link."
  else
    say "$link is a folder of your own, so I made no link. The tests need $base/extracted there."
  fi
fi
say "Its licences are in $game/docs: BSD-3-Clause for art and sound, GPL-2 for the game code (progs.dat)."
