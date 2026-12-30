#!/usr/bin/env bash
# Unpacks an archive for Linux on a bare system, as a player does, and starts everything in it that needs no screen. Whatever it needs and does
# not say shows here. make.sh runs it in two systems:
#
#   tools/release/system.sh run SYSTEM FOLDER ./try-bare.sh VERSION ARCHIVE
#
# It works in the folder that it is started in. ARCHIVE lies there, `headless`, the game without a window that build.sh makes, and librequake.zip,
# which get-data.sh fetches otherwise: there is no network. For an archive without the data the system has to have unzip.
set -euo pipefail
version=$1 archive=$2
sed -n 's/^PRETTY_NAME="\(.*\)"$/\1/p' /etc/os-release
ldd --version | sed -n 1p
mkdir game
tar -xzf "$archive" -C game --strip-components=1

said=$(game/qooked --version)
echo "$said"
[[ $said == "Qooked $version,"* ]] || { echo "that is not $version" >&2; exit 1; }

if [ ! -d game/id1 ]; then
  echo "== Without any data"
  code=0
  game/qooked || code=$?
  [ $code = 3 ] || { echo "it ends with $code instead of 3" >&2; exit 1; }
  echo "== The data, as README.txt says"
  ZIP=$PWD/librequake.zip game/get-data.sh
fi
# Wherever the script has put them: in the folder of the game or in that of the player.
base=$(dirname "$(find game "$HOME" -name pak0.pak -printf '%h\n' | sed -n 1p)")
echo "== The demos, without a window"
for demo in demo1 demo2 demo3; do ./headless -basedir "$base" --demo $demo --frames 100000 --quiet; done
echo "== A server"
{ sleep 4; echo status; sleep 1; echo quit; } | timeout 60 game/qooked -dedicated 2 +map lq_e1m1 | tee server.log
grep -qE '^map: +lq_e1m1' server.log
echo "$archive starts here."
