#!/usr/bin/env bash
# Installs parts of a desktop on one of GitHub's Ubuntu computers:
#
#   tools/ci/apt.sh SET...
#
#   lavapipe   Vulkan on the CPU, with ray queries. The steps that follow find it through VK_DRIVER_FILES
#   desktop    a screen in memory, a window manager, keys from a script, pictures of the screen
#   gl         the headers of OpenGL, for QuakeSpasm
set -euo pipefail
packages=()
for set; do
  case $set in
    lavapipe) packages+=(libvulkan1 mesa-vulkan-drivers) ;;
    desktop) packages+=(xvfb xdotool openbox ffmpeg) ;;
    gl) packages+=(libgl-dev) ;;
    *) echo "apt.sh: there is no set $set" >&2; exit 64 ;;
  esac
done
# Nobody reads manuals here, and no program has to start again after an update.
sudo rm -f /var/lib/man-db/auto-update
sudo apt-get -q update
sudo env NEEDRESTART_SUSPEND=1 DEBIAN_FRONTEND=noninteractive apt-get -qy --no-install-recommends install "${packages[@]}"
dpkg-query -W "${packages[@]}"
case " $* " in
  *" lavapipe "*)
    driver=$(ls /usr/share/vulkan/icd.d/lvp_icd*.json)
    echo "VK_DRIVER_FILES=$driver" >> "$GITHUB_ENV" ;;
esac
