#!/usr/bin/env bash
# Installs parts of a desktop on one of GitHub's Ubuntu computers:
#
#   tools/ci/apt.sh begin SET...     in the background, and it goes on while other steps run
#   tools/ci/apt.sh wait SET...      until that is done. What it said comes now, and it fails if that failed
#   tools/ci/apt.sh idle             until nothing goes on in the background, for whoever wants to use apt then
#
#   lavapipe   Vulkan on the CPU, with ray queries. The steps after the one that waits find it through VK_DRIVER_FILES
#   desktop    a screen in memory, a window manager, keys from a script, pictures of the screen
#   gl         the headers of OpenGL, for QuakeSpasm
#
# PACKAGES=<folder>: what is needed lies there from the last time, or stays there for the next, see .github/actions/packages. Ubuntu's servers
# need between 10 seconds and more than a minute. If the packages there do not fit, they are fetched as ever.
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
# A computer that is thrown away after an hour does not have to be safe from a power cut: no waiting for the disk after every file.
apt() { sudo env NEEDRESTART_SUSPEND=1 DEBIAN_FRONTEND=noninteractive apt-get -qy --no-install-recommends -o Dpkg::Options::=--force-unsafe-io "$@"; }
install() {
  local kept
  # Nobody reads manuals here, and no program has to start again after an update.
  sudo rm -f /var/lib/man-db/auto-update
  kept=("${PACKAGES:-/nowhere}"/*.deb)
  # What Ubuntu's servers have in the same version, apt fetches from there even if it is given the file. Only a file in apt's own cache saves
  # that. Usually nobody notices, but once the 99 MB took ten minutes.
  if [ -f "${kept[0]}" ] && sudo cp "${kept[@]}" /var/cache/apt/archives/ && apt --no-download install "${kept[@]}" &&
    dpkg-query -W "${packages[@]}" > /dev/null; then return; fi
  # Every line says what follows a fault: here `set -e` does nothing, because somebody asks how this function ended.
  sudo apt-get -q update || return
  sudo apt-get clean || return
  apt -o APT::Keep-Downloaded-Packages=true install "${packages[@]}" || return
  if [ -n "${PACKAGES:-}" ]; then
    rm -rf "$PACKAGES"
    mkdir -p "$PACKAGES"
    cp /var/cache/apt/archives/*.deb "$PACKAGES/"
  fi
}
ended() { for ((i = 0; i < 3000; i++)); do if [ ! -f "$log.log" ] || [ -f "$log.code" ]; then return; fi; sleep 0.2; done; }
case $what in
  begin)
    rm -f "$log".*
    (
      code=0
      install || code=$?
      echo "It took $SECONDS seconds."
      echo $code > "$log.part"
      mv "$log.part" "$log.code"   # it is there with its content or not at all
    ) > "$log.log" 2>&1 < /dev/null & ;;
  wait)
    [ -f "$log.log" ] || { echo "apt.sh: nobody has begun" >&2; exit 1; }
    ended
    cat "$log.log"
    [ "$(cat "$log.code" 2> /dev/null)" = 0 ] || { echo "apt.sh: not installed: ${packages[*]}" >&2; exit 1; }
    dpkg-query -W "${packages[@]}"
    case " $* " in
      *" lavapipe "*)
        driver=$(ls /usr/share/vulkan/icd.d/lvp_icd*.json)
        echo "VK_DRIVER_FILES=$driver" >> "$GITHUB_ENV" ;;
    esac ;;
  idle) ended ;;
  *) sed -n '2,/^set /s/^# \{0,1\}//p' "$0" | sed '$d' >&2; exit 64 ;;
esac
