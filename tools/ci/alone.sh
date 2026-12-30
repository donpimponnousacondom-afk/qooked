#!/usr/bin/env bash
# Runs a command with a network of its own, which holds nothing but this computer (127.0.0.1), and with a folder of its own for the sockets of X
# servers. So two games that run at the same time never meet on the same port, two X servers that each take the first free number (-displayfd)
# never take each other's windows away, and a check that needs the network without saying so shows itself.
#
#   tools/ci/alone.sh COMMAND...
#
# The command stays the same person as before. Where a computer does not allow this to ordinary people, as Ubuntu since 23.10, or has no program
# `ip`, the command runs in the network that there is.
set -euo pipefail
PATH=$PATH:/usr/sbin:/sbin
ways=(--net --mount)
# In a container somebody may be root already, and then the kernel does not let him begin a new one.
[ "$(id -u)" = 0 ] || ways=(--user --map-current-user --keep-caps "${ways[@]}")
begin='ip link set lo up && mkdir -p -m 1777 /tmp/.X11-unix && mount -t tmpfs -o mode=1777 tmpfs /tmp/.X11-unix'
if ! unshare "${ways[@]}" bash -c "$begin" 2> /dev/null; then exec "$@"; fi
exec unshare "${ways[@]}" bash -c "$begin"' && exec setpriv --ambient-caps=-all --inh-caps=-all "$@"' alone.sh "$@"
