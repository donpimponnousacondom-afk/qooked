#!/usr/bin/env bash
# Installs the Blood compiler that workspace.blood names, checked against the SHA-256 below. Made for CI and the release
# build; on your own computer use Blood's installer, it does the same.
#
#   tools/ci/blood.sh FOLDER        then: export PATH="FOLDER:$PATH"
#
#   DOWNLOADS=FOLDER   keep the archive (126 MB) there and use it the next time
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
to=$1
version=$(sed -nE 's/.*toolchain: *"([0-9.]+)".*/\1/p' "$root/workspace.blood")
case $version in
  0.0.22) sum=f2189452575967f00d754e8a9c67dc6a915f9d8e8110b65514dcf52547e20b7b ;;
  *) echo "blood.sh: no SHA-256 for Blood '$version'. Add the one from its release page to this file." >&2; exit 1 ;;
esac
if [ -n "$(ls -A "$to" 2> /dev/null)" ] && [ ! -x "$to/blood" ]; then
  echo "blood.sh: $to holds other things, name an empty or a new folder" >&2; exit 1   # everything in it would be deleted
fi
name=blood-$version-linux-x86_64.tar.gz
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
file=${DOWNLOADS:-$work}/$name
if ! { [ -f "$file" ] && echo "$sum  $file" | sha256sum -c --status -; }; then
  mkdir -p "$(dirname "$file")"
  curl -fsSL --proto '=https' --retry 3 -o "$file.part" "https://github.com/anomalyco/blood/releases/download/v$version/$name"
  echo "$sum  $file.part" | sha256sum -c --quiet -
  mv "$file.part" "$file"
fi
rm -rf "$to"
mkdir -p "$to"
tar -xzf "$file" -C "$to"
"$to/blood" --version
