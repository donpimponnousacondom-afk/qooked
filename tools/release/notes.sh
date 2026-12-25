#!/usr/bin/env bash
# Prints the text of a release: what CHANGELOG.md says about this version, which file to take and how to check it.
#
#   tools/release/notes.sh VERSION
#
#   REHEARSAL=1   if this version has no date in CHANGELOG.md yet, take its section without one, or the newest
#
# Without that it fails if CHANGELOG.md has no section `## [VERSION] - DATE`.
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
version=$1
wanted=$version
if ! grep -qE "^## \[${wanted//./\\.}\] - [0-9]{4}-[0-9]{2}-[0-9]{2}$" "$root/CHANGELOG.md"; then
  echo "notes.sh: CHANGELOG.md has no heading \"## [$version] - YEAR-MONTH-DAY\"" >&2
  [ -n "${REHEARSAL:-}" ] || exit 1
  grep -qE "^## \[?${wanted//./\\.}(\]| |$)" "$root/CHANGELOG.md" || wanted=''
fi
changes=
if [ -f "$root/CHANGELOG.md" ]; then
  changes=$(awk -v wanted="$wanted" '
    /^## / {
      title = $2; gsub(/[][]/, "", title); sub(/^v/, "", title)
      if (on) exit
      if (wanted == "" || title == wanted) { on = 1; next }
    }
    /^\[[^]]*\]: / { next }   # the addresses at the end of the file
    on' "$root/CHANGELOG.md" | sed '/./,$!d')
fi
if [ -z "${changes//[[:space:]]/}" ]; then
  [ -z "$wanted" ] || { echo "notes.sh: CHANGELOG.md says nothing about $version" >&2; exit 1; }
  changes="(CHANGELOG.md has no section yet.)"
fi
# A paragraph stays on one line: in the text of a release GitHub shows every line break.
cat <<E2
$changes

## Which file

| File | What is in it |
|---|---|
| \`qooked-$version-linux-x86_64-librequake.tar.gz\` | Ready to play: Qooked and the free game LibreQuake |
| \`qooked-$version-linux-x86_64.tar.gz\` | Qooked alone, if you own Quake or fetch LibreQuake with \`./get-data.sh\` |

Unpack it and start \`./qooked\`. It runs on 64-bit Linux with glibc 2.31 or newer (Debian 11, Ubuntu 20.04, Fedora 32 or later) and needs a graphics card with Vulkan 1.3 and a driver from 2023 or later. For Windows 11 there are only trial versions so far: the pre-releases with "alpha" in the name.

\`SHA256SUMS\` holds the checksums. To see that a file was built from this tag by this repository's workflow and by nobody else:

    gh attestation verify FILE --repo donpimponnousacondom-afk/qooked
E2
