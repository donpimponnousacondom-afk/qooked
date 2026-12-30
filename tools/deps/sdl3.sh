#!/bin/bash
# Builds SDL3 as a static library for Linux x86-64 and puts it where pkg/plat looks for it.
#
#   tools/heavy tools/deps/sdl3.sh [WORK_DIR]
#   tools/deps/sdl3.sh --source                 only fetches SDL's source and prints where the archive lies
#
# WORK_DIR takes about 300 MB of sources and objects and is deleted at the end. It takes about two
# minutes. Nothing is installed: development packages that the system lacks are unpacked into WORK_DIR.
# Needs curl, cmake, ninja, a C compiler, pkg-config and apt (Debian 13 was used). KEEP=1 keeps WORK_DIR, JOBS=4 is
# the number of files that are compiled at once.
# It has to lie inside the package: Blood refuses links and `..` in the paths of C libraries.
# To use the result in a second checkout: cp -rl A/pkg/plat/.deps B/pkg/plat/.deps
set -euo pipefail
ver=3.4.22
sum=60311d7eb782ba4db8dcf29c01c25e04071973a464a31dd96016dcdbe3ec9427
url=https://github.com/libsdl-org/SDL/releases/download/release-$ver/SDL3-$ver.tar.gz

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
source=$("$root/tools/deps/fetch.sh" "SDL3-$ver.tar.gz" $sum "$url")
if [ "${1:-}" = --source ]; then echo "$source"; exit 0; fi
deps=$root/pkg/plat/.deps/sdl3
work=${1:-/var/tmp/qooked-sdl3-$$}
mkdir -p "$work"
work=$(cd "$work" && pwd)
[ -n "${KEEP:-}" ] || trap 'rm -rf "$work"' EXIT

mkdir -p "$work"/{src,debs,sysroot,build}
cd "$work/src"
rm -rf x && mkdir x && tar -xzf "$source" -C x

# The development packages that SDL's manual names for Debian, those that are not installed.
cd "$work/debs"
list=$(apt-get -s install --no-install-recommends libasound2-dev libpulse-dev libfribidi-dev libjack-jackd2-dev \
  libsndio-dev libx11-dev libxext-dev libxrandr-dev libxcursor-dev libxfixes-dev libxi-dev libxss-dev libxtst-dev \
  libxkbcommon-dev libdrm-dev libgbm-dev libgl1-mesa-dev libgles2-mesa-dev libegl1-mesa-dev libdbus-1-dev \
  libibus-1.0-dev libudev-dev libthai-dev libusb-1.0-0-dev libpipewire-0.3-dev libwayland-dev libdecor-0-dev \
  liburing-dev wayland-protocols | awk '/^Inst/{print $2}' |
  { grep -Ev '^(dbus|libexpat|libcap2|gir|libpciaccess)' || true; } | sort -u)
if [ -n "$list" ]; then
  # shellcheck disable=SC2086
  apt-get download $list
  for d in *.deb; do dpkg-deb -x "$d" "$work/sysroot"; done
fi
sr=$work/sysroot
lib=$sr/usr/lib/x86_64-linux-gnu
mkdir -p "$lib"
for f in "$lib"/pkgconfig/*.pc "$sr"/usr/share/pkgconfig/*.pc; do
  if [ -f "$f" ]; then sed -i "s|=/usr/|=$sr/usr/|; s|=/usr\$|=$sr/usr|; s|=/include|=$sr/usr/include|" "$f"; fi
done
# The links for the linker point at libraries that are installed in the system, not in the sysroot.
find "$lib" -maxdepth 1 -type l -name '*.so*' | while read -r l; do
  [ -e "$l" ] && continue
  b=$(basename "$(readlink "$l")")
  if [ -e "/usr/lib/x86_64-linux-gnu/$b" ]; then ln -sf "/usr/lib/x86_64-linux-gnu/$b" "$lib/$b"
  else echo "no runtime library for $l"; fi
done

export PKG_CONFIG_PATH=$lib/pkgconfig:$sr/usr/share/pkgconfig PATH=$sr/usr/bin:$PATH
cmake -S "$work/src/x/SDL3-$ver" -B "$work/build/full" -G Ninja -DCMAKE_BUILD_TYPE=Release \
  -DCMAKE_PREFIX_PATH="$sr/usr" -DCMAKE_INCLUDE_PATH="$sr/usr/include" -DCMAKE_LIBRARY_PATH="$lib" \
  -DCMAKE_C_FLAGS="-isystem $sr/usr/include" -DSDL_SHARED=OFF -DSDL_STATIC=ON \
  -DSDL_TESTS=OFF -DSDL_TEST_LIBRARY=OFF -DSDL_EXAMPLES=OFF > "$work/build/configure.log" 2>&1 ||
  { tail -40 "$work/build/configure.log"; exit 1; }
# SDL leaves out what it does not find without a word, so say here what must be there.
for want in SDL_VIDEO_DRIVER_X11 SDL_VIDEO_DRIVER_X11_XINPUT2 SDL_VIDEO_DRIVER_WAYLAND SDL_VIDEO_VULKAN \
  HAVE_LIBDECOR_H SDL_AUDIO_DRIVER_ALSA SDL_AUDIO_DRIVER_PULSEAUDIO SDL_AUDIO_DRIVER_PIPEWIRE; do
  grep -rqE "^#define $want 1" "$work/build/full/include-config-release/" ||
    { echo "sdl3.sh: SDL was configured without $want" >&2; exit 1; }
done
cmake --build "$work/build/full" -j"${JOBS:-4}" > "$work/build/build.log" 2>&1 || { tail -40 "$work/build/build.log"; exit 1; }
cmake --install "$work/build/full" --prefix "$work/out" > /dev/null

rm -rf "$deps/include" "$deps/linux-x64"
mkdir -p "$deps/include" "$deps/linux-x64" "$deps/licenses"
cp -R "$work/out/include/SDL3" "$deps/include/"
cp "$work/out/lib/libSDL3.a" "$deps/linux-x64/"
cp "$work/out/share/licenses/SDL3/LICENSE.txt" "$deps/licenses/SDL3-LICENSE.txt"
# Parts by others whose terms ask for their notice beside a program. (HIDAPI, miniz and stb_image ask for nothing, the rest has SDL's terms.)
cd "$work/src/x/SDL3-$ver"
{
  echo "SDL $ver holds parts by others. These are their notices."
  for f in src/video/yuv2rgb/LICENSE src/events/imKStoUCS.c src/video/x11/edid-parse.c src/video/x11/xsettings-client.c src/libm/e_pow.c \
    src/filesystem/unix/SDL_sysfilesystem.c wayland-protocols/*.xml; do
    case $f in
      */SDL_sysfilesystem.c) notice=$(sed -n '/Copyright (c) 2007 Red Hat/,/\*\//p' "$f") ;;   # in the middle of the file
      *.c) notice=$(awk '/\/\*/ { on = 1 } on { print } on && /\*\// { exit }' "$f") ;;
      *.xml) notice=$(sed -n '/<copyright>/,/<\/copyright>/{/copyright>/!p}' "$f") ;;
      *) notice=$(cat "$f") ;;
    esac
    case $notice in
      *[Cc]opyright*) printf '\n\n%s\n\n%s\n' "$f" "$notice" ;;
      *) [ "$f" = wayland-protocols/pointer-gestures-unstable-v1.xml ] || { echo "sdl3.sh: found no notice in $f" >&2; exit 1; } ;;   # that one has none
    esac
  done
} > "$deps/licenses/SDL3-PARTS.txt"
echo "SDL $ver is in $deps"
