#!/usr/bin/env bash
# Builds the programs of a release for Linux from nothing: SDL3, the game, and the game without a window, which tries the archives and is not
# part of them. make.sh runs this in the system debian-11-build, in a copy of the source that holds nothing compiled.
#
#   tools/release/system.sh run debian-11-build FOLDER source/tools/release/build.sh OUT
#
# Needs Blood in PATH, the Vulkan headers in the source, and SDL's source in the folder DOWNLOADS, for there is no network.
set -euo pipefail
out=$(realpath -m "$1")
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
# Any 64-bit PC. Built for CPUs with AVX2 the game logic is 1 to 4 % faster, a few microseconds of a frame.
export BLOOD_CPU=x86-64 BLOOD_QUERY_V2_COLD=1
mkdir -p "$out"
start=$SECONDS
CC=clang-19 JOBS=$(nproc) tools/deps/sdl3.sh "$out/sdl3"
echo "SDL3 took $((SECONDS - start)) seconds."
blood build qooked.main --release -o "$out/qooked"
blood build qooked.headless.main --release -o "$out/headless"
tools/ci/check-linux-binary.sh "$out/qooked" 2.31
# SDL3 picks AVX code by itself where there is a CPU for it, but this program calls nothing of SDL3 and so holds none of it.
NO_AVX=1 tools/ci/check-linux-binary.sh "$out/headless" 2.31
