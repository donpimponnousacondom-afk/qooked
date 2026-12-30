#!/usr/bin/env bash
# Gets a file from the network, once, and prints where it lies:
#
#   tools/deps/fetch.sh NAME SHA256 URL...      the next address is for the case that the one before does not have it
#
# It has to have the SHA-256 that the calling script names, also when it was fetched long ago. It stays in .deps/downloads, or in the folder
# DOWNLOADS, so that everything can be built again without the network, see all.sh.
set -euo pipefail
[ $# -ge 3 ] || { sed -n '2,/^set /s/^# \{0,1\}//p' "$0" | sed '$d' >&2; exit 64; }
name=$1 sum=$2
shift 2
folder=${DOWNLOADS:-$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)/.deps/downloads}
right() { [ -f "$1" ] && echo "$sum  $1" | sha256sum -c --status -; }
if ! right "$folder/$name"; then
  mkdir -p "$folder"
  part=$(mktemp "$folder/.part.XXXXXX")
  trap 'rm -f "$part"' EXIT
  for url; do
    if curl -fsSL --proto '=https' --retry 5 --connect-timeout 20 --max-time 600 -o "$part" "$url" && right "$part"; then break; fi
  done
  right "$part" || { echo "fetch.sh: cannot fetch $name, or it is not the file that it was" >&2; exit 1; }
  chmod 644 "$part"
  mv "$part" "$folder/$name"
fi
echo "$folder/$name"
