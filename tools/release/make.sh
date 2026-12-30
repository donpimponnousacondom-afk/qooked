#!/usr/bin/env bash
# Makes everything that a release consists of, from nothing, and tries it:
#
#   tools/release/make.sh VERSION OUT [-j N] [PART...]
#
#   OUT/qooked-VERSION-linux-x86_64-librequake.tar.gz   for Linux, ready to play
#   OUT/qooked-VERSION-linux-x86_64.tar.gz              for Linux, the game alone
#   OUT/qooked-vVERSION-windows-x64.zip                 for Windows 11, ready to play
#   OUT/SHA256SUMS                                      their checksums
#   OUT/NOTES.md                                        the text of the release, from CHANGELOG.md and tools/release/windows/NOTES.md
#   OUT/trial                                           pictures and logs of the trials: look at them
#
#   REHEARSAL=1   also with changes that are not committed, and before the version has its date in CHANGELOG.md
#   PART          only these parts of tools/release/parts.sh and what they need, for finding a fault: `text` makes the archives and tries nothing.
#                 That is no release, so OUT gets no archives; they lie in build/release/archives
#
# The archives come into OUT only if everything went well. This publishes nothing: docs/releasing.md says what comes before and after.
#
# The same files give the same archives, byte for byte: every program is built from a copy of the source, by the compiler that workspace.blood
# names, the ones for Linux on Debian 11, and everything has the date of the version. Whoever wants to know whether an archive was made from
# this source makes it again and compares SHA256SUMS.
#
# It takes five to ten minutes with 12 threads. Once `tools/deps/all.sh release` has been here it needs no network. It needs no Docker, and nobody
# has to be root. tools/release/parts.sh has the steps; tools/check.sh runs them side by side and says what is missing.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
stop() { echo "make.sh: $1" >&2; exit 1; }
[ $# -ge 2 ] && [[ $1 != -* && $2 != -* ]] || { sed -n '2,/^set /s/^# \{0,1\}//p' "$0" | sed '$d' >&2; exit 64; }
version=$1 out=$2
shift 2

says=$(sed -nE 's/^pub const VERSION: str = "([^"]+)"$/\1/p' pkg/ui/src/screen.blood)
[ "$says" = "$version" ] || stop "the program calls itself \"$says\" and not $version, see VERSION in pkg/ui/src/screen.blood"
tools/release/notes.sh "$version" > /dev/null || stop "the text of the release is not ready. With REHEARSAL=1 that is no matter"
if git rev-parse --git-dir > /dev/null 2>&1; then
  if [ -n "$(git status --porcelain)" ]; then
    git status --short | head >&2
    [ -n "${REHEARSAL:-}" ] || stop "not everything is committed. With REHEARSAL=1 the last commit is taken as it is"
    echo "make.sh: these changes are not in the archives, only the last commit is" >&2
  fi
else echo "There is no git here. The part source says which files these are: compare that with your commit."; fi

mkdir -p "$out" build
out=$(cd "$out" && pwd)
export VERSION=$version MADE=$PWD/build/release
export ARCHIVES=$MADE/archives
rm -rf "${MADE:?}"
mkdir -p "$ARCHIVES"
# What an earlier attempt has left there would pass for the archives of this one.
for old in "$out"/qooked-*.tar.gz "$out"/qooked-*.zip "$out"/SHA256SUMS "$out"/NOTES.md; do
  if [ -f "$old" ]; then rm "$old"; fi
done
code=0
PARTS=tools/release/parts.sh tools/check.sh -o "$out/trial" "$@" || code=$?
[ $code != 69 ] || exit 69   # something is missing here, and that is said already
[ $code = 0 ] || stop "there is no release. What was made is in ${MADE#"$PWD"/}"
if [ ! -f "$ARCHIVES/SHA256SUMS" ] || [ -n "$(sed -E 's/-j ?[0-9]+//; s/ //g' <<< "$*")" ]; then
  echo "Only some parts have run, so this is no release. What they made is in ${MADE#"$PWD"/}."
  exit 0
fi
mv "$ARCHIVES"/* "$out/"
rm -rf "${MADE:?}"
echo
cat "$out/SHA256SUMS"
echo "Qooked $version is in $out. Look at the pictures in trial before anybody gets it."
