#!/usr/bin/env bash
# Runs a command with a network of its own, which holds nothing but this computer (127.0.0.1). So two games that run at the same time never meet
# on the same port, and a check that needs the network without saying so shows itself.
#
#   tools/ci/alone.sh COMMAND...
#
# The command stays the same person as before. Where a computer does not allow this to ordinary people, as Ubuntu since 23.10, or has no program
# `ip`, the command runs in the network that there is.
set -euo pipefail
PATH=$PATH:/usr/sbin:/sbin
ways=(--net)
# In a container somebody may be root already, and then the kernel does not let him begin a new one.
[ "$(id -u)" = 0 ] || ways=(--user --map-current-user --keep-caps --net)
if ! unshare "${ways[@]}" ip link set lo up 2> /dev/null; then exec "$@"; fi
# shellcheck disable=SC2016 # another shell reads this
exec unshare "${ways[@]}" bash -c 'ip link set lo up; exec setpriv --ambient-caps=-all --inh-caps=-all "$@"' alone.sh "$@"
