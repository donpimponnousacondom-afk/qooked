# shellcheck shell=bash
# What the parts of tools/check.sh and of tools/release/make.sh need from a computer: is it here, and who has it? And a few lines that several parts
# share. Read by tools/ci/parts.sh and tools/release/parts.sh.

has() { # THING
  case $1 in
    clang) command -v clang || command -v clang-19 ;;
    ld.lld) command -v ld.lld || command -v ld.lld-19 ;;
    wine) command -v wine64 || command -v wine || [ -x /usr/lib/wine/wine64 ] ;;
    wineserver) command -v wineserver || [ -x /usr/lib/wine/wineserver64 ] ;;
    lavapipe) [ -n "$(lavapipe)" ] ;;
    libvulkan.so.1) ldconfig=$(PATH=$PATH:/sbin:/usr/sbin ldconfig -p) && [[ $ldconfig == *libvulkan.so.1* ]] ;;
    GL/gl.h) [ -f /usr/include/GL/gl.h ] ;;
    mingw-w64) [ -f /usr/x86_64-w64-mingw32/lib/libucrt.a ] ;;
    gcc-for-mingw) compgen -G '/usr/lib/gcc/x86_64-w64-mingw32/*/libgcc.a' ;;
    SDL3) [ -f pkg/plat/.deps/sdl3/linux-x64/libSDL3.a ] ;;
    SDL3-for-Windows) [ -f pkg/plat/.deps/sdl3/windows-x64/SDL3.dll ] ;;
    vulkan-tools) [ -f pkg/gpu/.deps/vulkan/layer/VkLayer_khronos_validation.json ] ;;
    LibreQuake) [ -f data/maps/start.bsp ] && [ -d "$(librequake)/id1" ] ;;
    QuakeSpasm) [ -f .deps/quakespasm/Quake/host.c ] ;;
    FTEQCC) [ -x .deps/qcc/fteqcc ] ;;
    shellcheck) [ -x .deps/lint/shellcheck ] ;;
    SDL3-source) compgen -G '.deps/downloads/SDL3-[0-9]*.tar.gz' ;;
    LibreQuake-archive) compgen -G '.deps/downloads/librequake-*.zip' ;;
    skies) compgen -G 'assets/qooked/gfx/env/*.hdr' ;;
    system:*) tools/release/system.sh has "${1#system:}" ;;
    *) PATH=$PATH:/usr/sbin:/sbin command -v "$1" ;;
  esac > /dev/null 2>&1
}
from() { # THING: the package of Debian, or the script that gets it
  case $1 in
    blood) echo "see docs/development.md" ;;
    gcc | clang | git | zip | unzip | openbox | ffmpeg | xdotool | python3 | cargo | hostname | strace) echo "package $1" ;;
    unshare) echo "package util-linux" ;;
    ip) echo "package iproute2" ;;
    import) echo "package imagemagick" ;;
    xwininfo) echo "package x11-utils" ;;
    ld.lld) echo "package lld" ;;
    readelf | objdump) echo "package binutils" ;;
    Xvfb) echo "package xvfb" ;;
    wine | wineserver) echo "package wine64" ;;
    lavapipe) echo "package mesa-vulkan-drivers" ;;
    libvulkan.so.1) echo "package libvulkan1" ;;
    GL/gl.h) echo "package libgl-dev" ;;
    mingw-w64) echo "package mingw-w64-x86-64-dev" ;;
    gcc-for-mingw) echo "package gcc-mingw-w64-x86-64-posix" ;;
    SDL3) echo "tools/deps/sdl3.sh" ;;
    SDL3-for-Windows) echo "tools/deps/sdl3-windows.sh" ;;
    vulkan-tools) echo "tools/deps/vulkan.sh" ;;
    LibreQuake) echo "tools/get-data.sh --dev" ;;
    QuakeSpasm) echo "tools/deps/quakespasm.sh" ;;
    FTEQCC) echo "tools/deps/qcc.sh" ;;
    shellcheck) echo "tools/ci/lint.sh" ;;
    SDL3-source) echo "tools/deps/sdl3.sh --source" ;;
    LibreQuake-archive) echo "tools/deps/librequake.sh" ;;
    skies) echo "tools/get-skies.sh" ;;
    system:*) echo "tools/release/system.sh get ${1#system:}" ;;
    *) echo "unknown" ;;
  esac
}
# Mesa's Vulkan driver for the processor. Everybody has the same results with it, whatever graphics card is in the computer.
lavapipe() { ls "${VK_DRIVER_FILES:-/nowhere}" /usr/share/vulkan/icd.d/lvp_icd*.json 2> /dev/null | sed -n 1p; }
librequake() { echo "$(dirname "$(readlink -f data)")/full"; }

scratch() { mkdir -p "$here/work"; trap 'rm -rf "$here/work"' EXIT; }
blood_apart() { # Several Blood commands at once get in each other's way in one checkout. So each part has a store of its own, and begins with nothing in it.
  scratch
  export BLOOD_DB=$here/work/store BLOOD_QUERY_V2_COLD=1
}
draws() { VK_DRIVER_FILES=$(lavapipe); export VK_DRIVER_FILES; }

