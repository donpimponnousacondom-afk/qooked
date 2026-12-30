#!/usr/bin/env bash
# Gets the archive of LibreQuake, the free game data that a release is packed with, and prints where it lies (116 MB). For playing and for the tests
# take tools/get-data.sh. That one goes to players and has to work alone, so its version and its SHA-256 stand there.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
version='' url='' zip_sum=''
eval "$(grep -E '^(version|url|zip_sum)=' tools/get-data.sh)"
exec tools/deps/fetch.sh "librequake-$version.zip" "$zip_sum" "$url"
