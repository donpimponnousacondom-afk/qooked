#!/bin/sh
# Puts Qooked into the menu of your desktop. Run it again when you have moved this folder.
#
#   ./add-to-menu.sh             add it
#   ./add-to-menu.sh --remove    take it out again
set -eu
id=org.qooked.Qooked
here=$(cd "$(dirname "$0")" && pwd)
share=${XDG_DATA_HOME:-$HOME/.local/share}
entry=$share/applications/$id.desktop
icon=$share/icons/hicolor/scalable/apps/$id.svg
if [ "${1:-}" = --remove ]; then
  rm -f "$entry" "$icon"
  echo "Qooked is no longer in your menu. This folder is still here."
  exit 0
fi
# These would need rules of their own in a menu file.
case $here in *[\"\`\$\\%]*) echo "Please move Qooked to a folder without the characters \" \` \$ \\ and % in its name." >&2; exit 1 ;; esac
mkdir -p "$(dirname "$entry")" "$(dirname "$icon")"
cp "$here/$id.svg" "$icon"
while IFS= read -r line; do
  case $line in Exec=*) line="Exec=\"$here/qooked\"" ;; esac
  printf '%s\n' "$line"
done < "$here/$id.desktop" > "$entry"
echo "Qooked is now in your menu."
