#!/usr/bin/env bash
# Runs a command in another Linux system, without Docker and without being root: its files lie in a folder, and the command sees nothing else.
# Releases are built in an old system and tried in bare ones, see make.sh.
#
#   tools/release/system.sh get [NAME...]                fetches these, or all. Only this needs the network
#   tools/release/system.sh run NAME FOLDER COMMAND...   runs the command there. FOLDER is /work, and the folder that it starts in
#   tools/release/system.sh has NAME                     is it there, as it would be fetched today? The exit code says so
#
#   debian-11         as it comes: the oldest system that a release has to start on, with glibc 2.31 from 2020
#   debian-11-build   the same with the compiler and what SDL3 is built against, see systems/debian-11-build.sh
#   ubuntu-24.04      a newer one with a Vulkan driver for the processor and a screen in memory, see systems/ubuntu-24.04.sh
#
# They come from Docker's public registry, checked against the SHA-256 below. The packages on top come from Debian and Ubuntu, where apt
# checks who signed them. All of it stays in .deps/systems, which may be copied to another computer: about 310 MB to download, 1.4 GB unpacked.
#
# A command changes nothing but /work: all other files are read-only, and what it writes to /tmp, /home and the like is in memory and gone
# afterwards. It has no network, only itself (127.0.0.1). Whatever it leaves running ends with it. It believes to be root and is not: it can do
# what the person can who called this.
# Needs unshare (util-linux) and ip (iproute2), `get` also curl and python3. Ubuntu forbids it to ordinary people since 23.10; the message says how
# to allow it.
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
systems=${SYSTEMS:-$(cd "$here/../.." && pwd)/.deps/systems}
PATH=$PATH:/usr/sbin:/sbin   # chroot and ip are there, and not everybody looks there
names=(debian-11 debian-11-build ubuntu-24.04)
declare -A image=(
  [debian-11]=debian@sha256:e5b6442dd2e9684cf5e87d8338b5968f3b348636fc0be6d7850a381e3731a2bd
  [debian-11-build]=debian@sha256:e5b6442dd2e9684cf5e87d8338b5968f3b348636fc0be6d7850a381e3731a2bd
  [ubuntu-24.04]=ubuntu@sha256:541f4bc68ba6724c7bbf055e3f8e9fd1be134f690a5521a22e7904249ed82f09
)
stop() { echo "system.sh: $1" >&2; exit 1; }
usage() { sed -n '2,/^set /s/^# \{0,1\}//p' "$0" | sed '$d' >&2; exit 64; }
# A system that was made in another way than it would be today is not there.
stamp() { { echo "${image[$1]}"; if [ -f "$here/systems/$1.sh" ]; then cat "$here/systems/$1.sh"; fi; } | sha256sum | cut -d' ' -f1; }
there() { [ "$(cat "$systems/$1/.made" 2> /dev/null)" = "$(stamp "$1")" ]; }

# Runs a script, which gets the words behind it, where it may put file systems together. In a container somebody may be root already, and then
# the kernel does not let him become it once more.
apart() { # SCRIPT WORD...: the options for unshare stand in `ways`
  if [ "$(id -u)" != 0 ]; then
    unshare --user --map-root-user true 2> /dev/null ||
      stop "this computer does not let you do that. On Ubuntu: sudo sysctl kernel.apparmor_restrict_unprivileged_userns=0"
    ways+=(--user --map-root-user)
  fi
  exec unshare "${ways[@]}" --mount --pid --ipc --fork --kill-child bash -euc "$1" system.sh "${@:2}"
}
# What every system gets from this computer: its processes, and devices that anybody may use.
# shellcheck disable=SC2016 # another shell reads this
devices='
  mount -t proc proc "$s/proc"
  mount -t tmpfs -o mode=755 tmpfs "$s/dev"
  for d in null zero full random urandom tty; do : > "$s/dev/$d"; mount --bind "/dev/$d" "$s/dev/$d"; done
  mkdir -m 1777 "$s/dev/shm"
  mount -t tmpfs -o mode=1777 tmpfs "$s/dev/shm"
  ln -s /proc/self/fd "$s/dev/fd"; ln -s fd/0 "$s/dev/stdin"; ln -s fd/1 "$s/dev/stdout"; ln -s fd/2 "$s/dev/stderr"'
clean=(/usr/bin/env -i PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin LC_ALL=C.UTF-8 TERM=dumb)

registry() { # REPOSITORY PATH FILE: with a SHA-256 in the path, which the file has to have
  curl -fsSL --proto '=https' --retry 3 --max-time 600 -H "Authorization: Bearer $token" \
    -H 'Accept: application/vnd.oci.image.index.v1+json, application/vnd.docker.distribution.manifest.list.v2+json' \
    -H 'Accept: application/vnd.oci.image.manifest.v1+json, application/vnd.docker.distribution.manifest.v2+json' \
    -o "$3" "https://registry-1.docker.io/v2/library/$1/$2"
  echo "${2##*sha256:}  $3" | sha256sum -c --quiet - || stop "$1/$2 is not what it was"
}
read_json() { python3 -I -c "import json, sys; d = json.load(open(sys.argv[1])); $1" "$2"; }
get() { # NAME
  local name=$1 repository=${image[$1]%@*} work token manifest layer
  if there "$name"; then echo "$name: is there"; return; fi
  mkdir -p "$systems"
  work=$(mktemp -d "$systems/.new.XXXXXX")
  # shellcheck disable=SC2064 # the folder of now
  trap "rm -rf '$work'" EXIT
  echo "$name: fetching ${image[$name]}"
  curl -fsSL --proto '=https' --retry 3 --max-time 60 -o "$work/token" \
    "https://auth.docker.io/token?service=registry.docker.io&scope=repository:library/$repository:pull"
  token=$(read_json 'print(d["token"])' "$work/token")
  registry "$repository" "manifests/${image[$name]#*@}" "$work/index"
  manifest=$(read_json 'print(*[m["digest"] for m in d["manifests"] if m["platform"] == {"architecture": "amd64", "os": "linux"}])' "$work/index")
  registry "$repository" "manifests/$manifest" "$work/manifest"
  layer=$(read_json 'print(*[l["digest"] for l in d["layers"]])' "$work/manifest")
  [[ $layer != *" "* ]] || stop "the image of $name has more than one layer, and this script can only unpack one"
  registry "$repository" "blobs/$layer" "$work/layer"
  mkdir "$work/system"
  tar -xpf "$work/layer" --no-same-owner -C "$work/system"
  mkdir "$work/system/work"
  if [ -f "$here/systems/$name.sh" ]; then
    cp "$here/systems/$name.sh" "$work/system/root/packages.sh"
    # There is nobody here but root. So apt must not try to become somebody else, and what a package wants to give to others stays root's.
    echo 'APT::Sandbox::User "root"; DPkg::Path "/usr/local/sbin:/usr/sbin:/usr/bin:/sbin:/bin"; Acquire::Retries "5";' \
      > "$work/system/etc/apt/apt.conf.d/99system"
    ln -s /bin/true "$work/system/usr/local/sbin/chown"
    ln -s /bin/true "$work/system/usr/local/sbin/chgrp"
    # shellcheck disable=SC2016
    (ways=(); apart 's=$1; shift; mount --bind "$s" "$s"; '"$devices"'
      [ -e "$s/etc/resolv.conf" ] || : > "$s/etc/resolv.conf"
      mount --bind "$(readlink -f /etc/resolv.conf)" "$s/etc/resolv.conf"
      exec chroot "$s" "$@"' "$work/system" "${clean[@]}" HOME=/root DEBIAN_FRONTEND=noninteractive \
      /bin/bash -euc 'bash /root/packages.sh; apt-get clean; rm -r /var/lib/apt/lists/* /etc/apt/apt.conf.d/99system /root/packages.sh /usr/local/sbin/ch{own,grp}') < /dev/null
  fi
  stamp "$name" > "$work/system/.made"
  rm -rf "${systems:?}/$name"
  mv "$work/system" "$systems/$name"
  rm -rf "$work"
  trap - EXIT
  echo "$name: is there now, $(du -sm "$systems/$name" | cut -f1) MB"
}

run() { # NAME FOLDER COMMAND...
  local name=$1 folder
  folder=$(cd "$2" && pwd)
  shift 2
  there "$name" || stop "there is no $name here, or an old one: tools/release/system.sh get $name"
  ways=(--net --uts)
  # shellcheck disable=SC2016
  apart 's=$1 folder=$2; hostname "$3"; shift 3
    ip link set lo up
    mount --bind "$s" "$s"; mount -o remount,bind,ro "$s"; '"$devices"'
    mount -t sysfs -o ro sysfs "$s/sys" 2> /dev/null || true
    for d in tmp var/tmp run home; do mount -t tmpfs -o mode=1777 tmpfs "$s/$d"; done
    mkdir "$s/home/player"
    mount --rbind "$folder" "$s/work"
    exec chroot "$s" "$@"' "$systems/$name" "$folder" "$name" "${clean[@]}" HOME=/home/player \
    /bin/bash -c 'cd /work; "$@"; exit $?' "$name" "$@"   # the shell stays, for the first process of a system hears no signal
}

what=${1:-}
[ $# = 0 ] || shift
case $what in
  has) [ -n "${image[${1:-none}]:-}" ] && there "$1" ;;
  get)
    [ $# -gt 0 ] || set -- "${names[@]}"
    for n; do [ -n "${image[$n]:-}" ] || stop "there is no system $n"; done
    for n; do get "$n"; done ;;
  run) [ $# -ge 3 ] || usage; [ -n "${image[$1]:-}" ] || stop "there is no system $1"; run "$@" ;;
  *) usage ;;
esac
