#!/usr/bin/env bash
# Installs parts of a desktop on one of GitHub's Ubuntu computers:
#
#   tools/ci/apt.sh begin SET...     in the background, and it goes on while other steps run
#   tools/ci/apt.sh wait SET...      until that is done. What it said comes now, and it fails if that failed
#
#   lavapipe   Vulkan on the CPU, with ray queries. The steps after the one that waits find it through VK_DRIVER_FILES
#   desktop    a screen in memory, a window manager, keys from a script, pictures of the screen
#   gl         the headers of OpenGL, for QuakeSpasm
set -euo pipefail
what=${1:-} log=${RUNNER_TEMP:-/var/tmp}/apt
[ $# -gt 0 ] && shift
packages=()
for set; do
  case $set in
    lavapipe) packages+=(libvulkan1 mesa-vulkan-drivers) ;;
    desktop) packages+=(xvfb xdotool openbox ffmpeg) ;;
    gl) packages+=(libgl-dev) ;;
    *) echo "apt.sh: there is no set $set" >&2; exit 64 ;;
  esac
done
install() {
  # Nobody reads manuals here, and no program has to start again after an update.
  sudo rm -f /var/lib/man-db/auto-update
  sudo apt-get -q update
  sudo env NEEDRESTART_SUSPEND=1 DEBIAN_FRONTEND=noninteractive apt-get -qy --no-install-recommends install "${packages[@]}"
}
case $what in
  begin)
    rm -f "$log".*
    (
      code=0
      (set -e; install) || code=$?
      echo "It took $SECONDS seconds."
      echo $code > "$log.part"
      mv "$log.part" "$log.code"   # it is there with its content or not at all
    ) > "$log.log" 2>&1 < /dev/null & ;;
  wait)
    [ -f "$log.log" ] || { echo "apt.sh: nobody has begun" >&2; exit 1; }
    for ((i = 0; i < 3000; i++)); do [ ! -f "$log.code" ] || break; sleep 0.2; done
    cat "$log.log"
    [ "$(cat "$log.code" 2> /dev/null)" = 0 ] || { echo "apt.sh: not installed: ${packages[*]}" >&2; exit 1; }
    dpkg-query -W "${packages[@]}"
    case " $* " in
      *" lavapipe "*)
        driver=$(ls /usr/share/vulkan/icd.d/lvp_icd*.json)
        echo "VK_DRIVER_FILES=$driver" >> "$GITHUB_ENV" ;;
    esac ;;
  *) sed -n '2,/^set /s/^# \{0,1\}//p' "$0" | sed '$d' >&2; exit 64 ;;
esac
