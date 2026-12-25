#!/usr/bin/env bash
# Turns a bare debian:11 container into the machine that release programs are built on. Run it as root, in a container only.
#
#   tools/ci/debian-11.sh compiler   the C compiler and what the scripts need that fetch things
#   tools/ci/debian-11.sh sdl3       after that, and even while something is compiled: what SDL3 is built against
#
# Why Debian 11: a program starts only on systems whose C library is at least as new as the one it was built with. Debian 11
# has glibc 2.31 from 2020 and still a compiler that Blood accepts, Clang 19. Other Blood games build this way too, see
# https://github.com/nearbycoder/bloodcraft.
set -euo pipefail
grep -q '^VERSION_CODENAME=bullseye$' /etc/os-release || { echo "debian-11.sh: this is no Debian 11, I leave it as it is" >&2; exit 1; }
export DEBIAN_FRONTEND=noninteractive
case ${1:-} in
  compiler)
    # Debian 11 is no longer updated, so take it from the archive, where it stays as it is. apt still checks all signatures.
    # The archive's lists have run out, which is no surprise there.
    cat > /etc/apt/sources.list <<'S'
deb http://archive.debian.org/debian bullseye main
deb http://archive.debian.org/debian bullseye-updates main
deb http://archive.debian.org/debian bullseye-backports main
deb http://archive.debian.org/debian-security bullseye-security main
S
    printf '%s\n' 'Acquire::Check-Valid-Until "false";' 'Acquire::Retries "5";' > /etc/apt/apt.conf.d/90archive
    apt-get -q update
    apt-get -qy --no-install-recommends install ca-certificates curl binutils clang-19 lld-19 libc6-dev
    clang-19 --version | sed -n 1p
    ldd --version | sed -n 1p ;;
  sdl3)
    apt-get -qy --no-install-recommends install cmake ninja-build pkg-config \
      libasound2-dev libpulse-dev libfribidi-dev libjack-jackd2-dev libsndio-dev libx11-dev libxext-dev libxrandr-dev \
      libxcursor-dev libxfixes-dev libxi-dev libxss-dev libxtst-dev libxkbcommon-dev libdrm-dev libgbm-dev libgl1-mesa-dev \
      libgles2-mesa-dev libegl1-mesa-dev libdbus-1-dev libibus-1.0-dev libudev-dev libthai-dev libusb-1.0-0-dev libwayland-dev \
      liburing-dev wayland-protocols
    # SDL3 wants a newer PipeWire than Debian 11 came with, and libdecor for window frames on GNOME. It opens both at run time.
    apt-get -qy --no-install-recommends -t bullseye-backports install libpipewire-0.3-dev libdecor-0-dev ;;
  *) echo "debian-11.sh: compiler or sdl3?" >&2; exit 64 ;;
esac
