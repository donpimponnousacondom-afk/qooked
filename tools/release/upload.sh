#!/usr/bin/env bash
# Puts files into the release of a tag, whether it is a draft or public. release.yml and windows.yml use it.
#
#   GH_REPO=OWNER/NAME tools/release/upload.sh TAG FILE...
#
# What is there already, byte for byte, stays untouched, so a second start after a failure only adds what is missing. A different file of the same
# name is replaced in a draft. If the release is public, nothing is changed and this fails.
#
# `gh release upload` alone cannot do that. With --clobber it takes away files that are public too, and a person may publish the draft at any
# moment. Without it, it adds nothing at all if one of the files is there.
set -euo pipefail
tag=$1; shift
# The first line says whether it is a draft. After an upload that broke off the state of a file is "starter": nobody can download that one.
there=$(gh release view "$tag" --json isDraft,assets --jq '.isDraft, (.assets[] | "\(.name) \(.state) \(.digest)")')
new=()
for file; do
  name=${file##*/} sum=$(sha256sum < "$file")
  case $there in
    *$'\n'"$name uploaded sha256:${sum%% *}"*) echo "$name is there already, byte for byte" ;;
    false*$'\n'"$name uploaded "*) echo "::error::$tag is public and has another $name. What is public is never replaced"; exit 1 ;;
    *) new+=("$file") ;;
  esac
done
[ ${#new[@]} = 0 ] || gh release upload "$tag" --clobber "${new[@]}"
