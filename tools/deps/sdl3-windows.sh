#!/usr/bin/env bash
# Gets SDL3 for Windows, as SDL's own people compile it, and puts it where pkg/plat looks for it. The headers are those that the build for Linux
# uses too, and come along only if that one has not brought them.
#
#   tools/deps/sdl3-windows.sh
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
sdl=SDL3-3.4.22 to=pkg/plat/.deps/sdl3
[ ! -f $to/windows-x64/SDL3.dll ] || [ ! -d $to/include ] || exit 0
zip=$(tools/deps/fetch.sh SDL3-devel-3.4.22-VC.zip 8e2abf2c6a0d91593b1cc9af6da5368f916da7fc8defae1bb1921247ba30954b \
  https://github.com/libsdl-org/SDL/releases/download/release-3.4.22/SDL3-devel-3.4.22-VC.zip)
mkdir -p $to
new=$(mktemp -d $to/.new.XXXXXX)
trap 'rm -rf "$new"' EXIT
unzip -q "$zip" "$sdl/include/*" "$sdl/lib/x64/SDL3.lib" "$sdl/lib/x64/SDL3.dll" -d "$new"
[ -d $to/include ] || mv "$new/$sdl/include" $to/include
rm -rf $to/windows-x64
mv "$new/$sdl/lib/x64" $to/windows-x64
echo "$sdl for Windows is in $to"
