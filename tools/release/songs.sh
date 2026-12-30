#!/usr/bin/env bash
# Are the songs of ULTRAQOOKED exactly those that the game knows? None may be missing in a release, and none may be passed on that somebody
# only tries here.
#
#   tools/release/songs.sh
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
known=$(sed -n '/^priv const SONGS/,/^]/s/^ *("\([a-z0-9_]*\)", .*/\1.ogg/p' pkg/q/src/songs.blood | sort)
[ -n "$known" ] || { echo "songs.sh: there is no table of songs in pkg/q/src/songs.blood" >&2; exit 1; }
diff <(echo "$known") <(find assets/qooked/music -mindepth 1 -printf '%P\n' | sort) ||
  { echo "songs.sh: < is missing in assets/qooked/music, > is there and the game does not know it" >&2; exit 1; }
[ -z "$(find assets/qooked/music -type f -size -100k)" ] || { echo "songs.sh: a song is too small to be one" >&2; exit 1; }
