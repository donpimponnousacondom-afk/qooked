#!/usr/bin/env bash
# Tests of the small scripts that make.sh calls: the text of a release, its date, its songs, and commands in another system. The programs and the
# archives are not tested here, make.sh tries those itself.
#
#   tools/release/release-tests.sh FOLDER      FOLDER is for scratch files
set -uo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.." || exit 1
work=$(mkdir -p "${1:?see the top of this file}" && cd "$1" && pwd) || exit 1
bad=0 tests=0 said=''
wrong() { echo "WRONG: $1"; sed 's/^/    /' <<< "$said" | head -20; bad=1; }
says() { grep -qE -- "$1" <<< "$said" || wrong "it does not say: $1"; }
silent() { ! grep -qE -- "$1" <<< "$said" || wrong "it says: $1"; }
run() { # CODE COMMAND...: what it says is in $said
  local want=$1 code=0
  shift
  tests=$((tests + 1))
  said=$("$@" 2>&1) || code=$?
  [ $code = "$want" ] || wrong "$* ends with $code instead of $want"
}

# A small Qooked with a changelog of its own.
small=$work/small
rm -rf "${small:?}"
mkdir -p "$small"/{tools/release/windows,pkg/q/src,pkg/ui/src,assets/qooked/music}
cp tools/release/{notes,day,songs,make}.sh "$small/tools/release/"
cp tools/release/windows/NOTES.md "$small/tools/release/windows/"
cp pkg/q/src/songs.blood "$small/pkg/q/src/"
echo 'pub const VERSION: str = "1.2.0-alpha.3"' > "$small/pkg/ui/src/screen.blood"
cat > "$small/CHANGELOG.md" <<'LOG'
# Changelog

## [Unreleased]

### Added

- A platypus.

## [1.2.0-alpha.3] - 2026-11-30

A version with an axolotl.

### Fixed

- The dog no longer barks at `the axolotl`.

## [1.1.0] - 2026-10-01

- A zebra.

[1.1.0]: https://example.org/1.1.0
LOG

run 0 "$small/tools/release/notes.sh" 1.2.0-alpha.3
says 'qooked-v1\.2\.0-alpha\.3-windows-x64\.zip'
says 'qooked-1\.2\.0-alpha\.3-linux-x86_64-librequake\.tar\.gz'
says '^#### Fixed$'
says '^- The dog no longer barks at `the axolotl`\.$'
silent '@[A-Z]+@|platypus|zebra|example\.org'
run 1 "$small/tools/release/notes.sh" 1.2.0
says 'has no heading "## \[1\.2\.0\] - YEAR-MONTH-DAY"'
run 0 env REHEARSAL=1 "$small/tools/release/notes.sh" 1.2.0        # the newest section stands in for it
says '^- A platypus\.$'
run 0 "$small/tools/release/notes.sh" 1.1.0
silent 'example\.org|axolotl'

run 0 "$small/tools/release/day.sh" 1.1.0
says '^1790812800$'                                                # 1 October 2026
run 0 "$small/tools/release/day.sh" 3.0.0                          # one that the changelog does not know: the newest day
says '^1795996800$'
run 0 env SOURCE_DATE_EPOCH=77 "$small/tools/release/day.sh" 1.1.0
says '^77$'

for song in $(sed -n '/^priv const SONGS/,/^]/s/^ *("\([a-z0-9_]*\)", .*/\1/p' pkg/q/src/songs.blood); do
  head -c 200000 /dev/zero > "$small/assets/qooked/music/$song.ogg"
done
run 0 "$small/tools/release/songs.sh"
echo "somebody tries this" > "$small/assets/qooked/music/mine.ogg"
run 1 "$small/tools/release/songs.sh"
says '^> mine\.ogg$'
rm "$small/assets/qooked/music/mine.ogg" "$small/assets/qooked/music/$song.ogg"
run 1 "$small/tools/release/songs.sh"
says "^< $song\.ogg\$"

# Nothing is built for a version that does not call itself so, or that has no text.
run 1 "$small/tools/release/make.sh" 1.2.0 "$work/release"
says 'calls itself "1\.2\.0-alpha\.3" and not 1\.2\.0'
sed -i 's/^## \[1\.2\.0-alpha\.3\] - .*/## [1.2.0-alpha.3] - soon/' "$small/CHANGELOG.md"
run 1 "$small/tools/release/make.sh" 1.2.0-alpha.3 "$work/release"
says 'the text of the release is not ready'
run 64 "$small/tools/release/make.sh" 1.2.0-alpha.3
[ ! -e "$work/release" ] || wrong "make.sh has begun all the same"

# Only where somebody has fetched a system. Without one make.sh says what is missing.
if tools/release/system.sh has debian-11; then
  mkdir -p "$work/shared"
  echo "from outside" > "$work/shared/letter"
  run 7 tools/release/system.sh run debian-11 "$work/shared" bash -c 'cat letter /etc/debian_version; echo "from inside" > answer; echo x > /tmp/x; echo x > /etc/x; exit 7'
  says '^from outside$'
  says '^11\.'
  says '/etc/x: Read-only file system'
  [ "$(cat "$work/shared/answer" 2> /dev/null)" = "from inside" ] || wrong "a command in a system cannot write into its folder"
  # shellcheck disable=SC2016 # the shell in the system reads this
  run 0 tools/release/system.sh run debian-11 "$work/shared" bash -c 'grep -c : /proc/net/dev; ls /tmp /home/player; sleep 600 > /dev/null 2>&1 & echo "left behind"'
  says '^1$'                                                       # only itself, no network
  silent '^x$'
  run 1 tools/release/system.sh run nothing "$work/shared" true
fi

[ $bad = 0 ] && echo "The scripts for a release do as they should: $tests tests"
exit $bad
