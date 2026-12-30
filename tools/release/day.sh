#!/usr/bin/env bash
# Prints the time that all files of a release get, in seconds since 1970: the day that CHANGELOG.md gives this version, or the newest day in it.
# So the same files give the same archives, byte for byte, whenever they are packed. SOURCE_DATE_EPOCH=TIME is another one.
#
#   tools/release/day.sh VERSION
set -euo pipefail
log=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)/CHANGELOG.md
day=$(sed -nE "s/^## \[${1//./\\.}\] - ([0-9]{4}-[0-9]{2}-[0-9]{2})\$/\1/p" "$log")
[ -n "$day" ] || day=$(sed -nE 's/^## \[.*\] - ([0-9]{4}-[0-9]{2}-[0-9]{2})$/\1/p' "$log" | sort | sed -n '$p')
echo "${SOURCE_DATE_EPOCH:-$(date -u -d "${day:?CHANGELOG.md has no date}" +%s)}"
