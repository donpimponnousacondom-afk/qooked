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

tools/deps/sdl3-windows.sh
mkdir -p "$(dirname "$out")"
CROSS_CLANG=$clang BLOOD_CC=$PWD/tools/windows/cc.sh blood build "$entry" --release --target windows-x64 -o "$out"
cp pkg/plat/.deps/sdl3/windows-x64/SDL3.dll "$(dirname "$out")/"
