#!/usr/bin/env bash
# Puts on a bare Ubuntu 24.04 what a desktop has and the game asks for: a Vulkan driver, here one for the processor, and the libraries of an X
# server. Behind them what a trial needs: a screen in memory, a program that takes a picture of it, and one that checks the entry for a menu.
# tools/release/system.sh runs this in it, with the network.
#
# Whatever else the game needs and does not say shows in a trial, so nothing goes on this list only because the game wants it.
# Not Ubuntu 22.04: its driver for the processor never finishes one of our shaders, LLVM 15 hangs in it. The drivers of real cards compile
# without LLVM.
set -euo pipefail
apt-get -q update
apt-get -qy --no-install-recommends install mesa-vulkan-drivers libvulkan1 \
  libx11-6 libxext6 libxcursor1 libxi6 libxfixes3 libxrandr2 libxss1 libxkbcommon0 \
  xvfb imagemagick desktop-file-utils unzip
dpkg-query -W mesa-vulkan-drivers
