#!/usr/bin/env bash
# Gets the source of QuakeSpasm, the C program that Qooked is compared with, into .deps/quakespasm. Nothing of it goes into the game.
#
#   tools/deps/quakespasm.sh
#
# It has to be exactly this version: what it does is written down in tools/parity/golden. Git compares the checksum, for that is the name of the
# version. Without its history it is a download of 47 MB instead of 350, and only the code stays here, 4 MB.
set -euo pipefail
commit=45ceb518f0f87c7c3bf141e5c6fb8d22d8251f9f
out=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)/.deps/quakespasm
[ "$(cat "$out/version" 2> /dev/null)" != "$commit" ] || { echo "$out"; exit 0; }
mkdir -p "$(dirname "$out")"
work=$(mktemp -d "$out.new.XXXXXX")
trap 'rm -rf "$work"' EXIT
git init -q --bare "$work/git"
for wait in 5 15 0; do
  if git -C "$work/git" fetch -q --depth 1 https://github.com/sezero/quakespasm "$commit"; then break; fi
  sleep $wait
done
mkdir "$work/source"
git -C "$work/git" archive "$commit" Quake LICENSE.txt | tar -xf - -C "$work/source"
echo "$commit" > "$work/source/version"
chmod 755 "$work/source"
rm -rf "$out"
mv "$work/source" "$out"
echo "$out"
