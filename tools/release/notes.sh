#!/usr/bin/env bash
# Prints the text of a release: tools/release/windows/NOTES.md, which is for players on Windows and on Linux, with the number of this version in the
# place of @VERSION@ and what CHANGELOG.md says about it in the place of the line @CHANGES@.
#
#   tools/release/notes.sh VERSION
#
#   REHEARSAL=1   if this version has no date in CHANGELOG.md yet, take its section without one, or the newest
#
# Without that it fails if CHANGELOG.md has no section `## [VERSION] - DATE`.
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
version=${1:?see the top of this file}
wanted=$version
if ! grep -qE "^## \[${wanted//./\\.}\] - [0-9]{4}-[0-9]{2}-[0-9]{2}$" "$root/CHANGELOG.md"; then
  echo "notes.sh: CHANGELOG.md has no heading \"## [$version] - YEAR-MONTH-DAY\"" >&2
  [ -n "${REHEARSAL:-}" ] || exit 1
  grep -qE "^## \[?${wanted//./\\.}(\]| |$)" "$root/CHANGELOG.md" || wanted=''
fi
# Its headings go one step down, for they stand below one of ours.
changes=$(awk -v wanted="$wanted" '
  /^## / {
    title = $2; gsub(/[][]/, "", title); sub(/^v/, "", title)
    if (on) exit
    if (wanted == "" || title == wanted) { on = 1; next }
  }
  /^\[[^]]*\]: / { next }   # the addresses at the end of the file
  on { sub(/^###/, "####"); print }' "$root/CHANGELOG.md" | sed '/./,$!d')
if [ -z "${changes//[[:space:]]/}" ]; then
  echo "notes.sh: CHANGELOG.md says nothing about ${wanted:-the next version}" >&2
  [ -n "${REHEARSAL:-}" ] || exit 1
  changes="(CHANGELOG.md has nothing here yet.)"
fi
text=$(sed "s/@VERSION@/$version/g" "$root/tools/release/windows/NOTES.md")
grep -qx '@CHANGES@' <<< "$text" || { echo "notes.sh: NOTES.md has no line @CHANGES@" >&2; exit 1; }
while IFS= read -r line; do
  if [ "$line" = @CHANGES@ ]; then printf '%s\n' "$changes"; else printf '%s\n' "$line"; fi
done <<< "$text"
