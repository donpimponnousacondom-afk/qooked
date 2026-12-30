#!/usr/bin/env bash
# Builds Qooked for Windows 11 on Linux.
#
#   tools/windows/build.sh [ENTRY [OUT]]     default: qooked.main dist/qooked.exe, and dist/SDL3.dll beside it
#
# It needs clang 16 or newer, LLVM's linker, and the headers and libraries of mingw-w64. On Debian and Ubuntu:
#
#   sudo apt install clang lld mingw-w64-x86-64-dev gcc-mingw-w64-x86-64-posix
#
# tools/windows/wine.sh starts the result. The program uses the C library that is part of Windows 10 and 11 and needs nothing else.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
entry=${1:-qooked.main} out=${2:-dist/qooked.exe}
clang=${CROSS_CLANG:-$(command -v clang || command -v clang-19 || true)}
mkdir -p dist
[ -n "$clang" ] || { echo "build.sh: clang is missing, see the top of this file" >&2; exit 1; }
# The same way that the game takes, with a program of one line.
echo 'int main(void) { return 0; }' > dist/.try.c
CROSS_CLANG=$clang tools/windows/cc.sh --target=x86_64-pc-windows-msvc -c -o dist/.try.o -- dist/.try.c && CROSS_CLANG=$clang tools/windows/cc.sh dist/.try.o -o dist/.try.exe -fuse-ld=lld -lkernel32 ||
  { echo "build.sh: lld or the libraries of mingw-w64 are missing, see the top of this file" >&2; exit 1; }
rm -f dist/.try.*

# SDL's own files for Windows. The headers are those that the build for Linux uses too.
sdl=SDL3-3.4.22 at=pkg/plat/.deps/sdl3/windows-x64
if [ ! -f $at/SDL3.dll ]; then
  mkdir -p $at.new
  curl -fsSL --retry 5 --retry-delay 10 -o $at.new/sdl.zip "https://github.com/libsdl-org/SDL/releases/download/release-${sdl#SDL3-}/SDL3-devel-${sdl#SDL3-}-VC.zip"
  echo "8e2abf2c6a0d91593b1cc9af6da5368f916da7fc8defae1bb1921247ba30954b  $at.new/sdl.zip" | sha256sum -c --quiet
  unzip -q -j $at.new/sdl.zip "$sdl/lib/x64/SDL3.lib" "$sdl/lib/x64/SDL3.dll" -d $at.new
  [ -d pkg/plat/.deps/sdl3/include ] || unzip -q $at.new/sdl.zip "$sdl/include/*" -d $at.new
  [ ! -d "$at.new/$sdl" ] || mv "$at.new/$sdl/include" pkg/plat/.deps/sdl3/include
  rm -rf $at $at.new/sdl.zip "${at:?}.new/$sdl"
  mv $at.new $at
fi
mkdir -p "$(dirname "$out")"
CROSS_CLANG=$clang BLOOD_CC=$PWD/tools/windows/cc.sh blood build "$entry" --release --target windows-x64 -o "$out"
cp $at/SDL3.dll "$(dirname "$out")/"
