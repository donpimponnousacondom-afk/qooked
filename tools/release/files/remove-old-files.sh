#!/bin/sh
# Deletes what versions of Qooked up to 0.3.0-alpha.10 left outside of their own folder: settings, saved games and more in
# ~/.local/share/qooked, and the entry in the menu of your desktop. It shows everything first, and asks.
#
#   ./remove-old-files.sh
#
# This version writes only into the folder that it lies in. At its first start it copies your files from the old folder, so start it once
# before you run this.
set -eu
here=$(cd "$(dirname "$0")" && pwd -P)
# As the game saw it: a path there that does not begin with / does not count.
case ${XDG_DATA_HOME:-} in /*) share=$XDG_DATA_HOME ;; *) share=${HOME:?}/.local/share ;; esac
old=$share/qooked
set --
for f in "$old" "$share/applications/org.qooked.Qooked.desktop" "$share/icons/hicolor/scalable/apps/org.qooked.Qooked.svg"; do
  if [ -e "$f" ] || [ -L "$f" ]; then set -- "$@" "$f"; fi
done
if [ $# = 0 ]; then echo "Older versions of Qooked have left nothing in $share."; exit 0; fi

echo "Older versions of Qooked have left this:"
for f; do
  printf '\n'
  du -sh "$f"
done
if [ -d "$old" ]; then
  case $here/ in "$(cd "$old" && pwd -P)"/*) printf '\n%s\n' "But this version lies in there too. Move it to another place first."; exit 1 ;; esac
  printf '\n%s\n' "In $old:"
  list=$(for f in "$old"/* "$old"/*/*; do if [ -e "$f" ]; then printf '%s\t%s\n' "$(du -sh "$f" | cut -f 1)" "${f#"$old"/}"; fi; done | sort -k 2)
  printf '%s\n' "$list" | sed 50q
  n=$(printf '%s\n' "$list" | wc -l)
  if [ "$n" -gt 50 ]; then echo "and $((n - 50)) more"; fi
  # What this version does not have yet.
  if [ ! -d "$here/player" ] || [ -e "$here/player/old-files-unfinished.txt" ]; then
    printf '\n%s\n' "WAIT: this version has not copied your settings and saved games yet. Start ./qooked once, then run this again."
  fi
  for d in "$old"/*/; do
    if [ ! -e "$d/pak0.pak" ] && [ ! -e "$d/PAK0.PAK" ] && [ ! -e "$d/progs.dat" ] && [ ! -d "$d/maps" ]; then continue; fi
    name=$(basename "$d")
    if [ "$name" != id1 ]; then printf '\n%s\n' "The mod $name lies there. To go on playing it, move its folder into $here/player first."
    elif [ ! -e "$here/id1/pak0.pak" ]; then printf '\n%s\n' "Game data lie there in id1. If you play with them, move id1 beside ./qooked first, or fetch LibreQuake again with ./get-data.sh."; fi
  done
fi
printf '\n%s' "Delete all of this for good? Type yes to do it: "
read -r answer || answer=
if [ "$answer" != yes ]; then echo "Nothing was deleted."; exit 1; fi
rm -rf -- "$@"
echo "Done. What is left of Qooked lies in $here."
