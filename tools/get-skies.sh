#!/usr/bin/env bash
# Fetches photographed skies that light the game (menu: Graphics, Sky; or the setting r_skyhdr), 20 MB in all:
#
#   tools/get-skies.sh            all four: moon, night_clouds, storm, dusk
#   tools/get-skies.sh storm      only this one
#
# They are Poly Haven's, licence CC0; CREDITS.md names the photographers. They go to assets/qooked/gfx/env, where git ignores them.
# Any other panorama works too: put it there (or into gfx/env of a game folder) as NAME.hdr, Radiance format, twice as wide as high.
# Every file is checked against its SHA-256. The game runs without them.
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
out=$root/assets/qooked/gfx/env
skies="moon         kloppenheim_02_puresky e06091a38c4c778b06123ba13dca8f2c91a21c13c14eec91048c5003815d21b8
night_clouds kloppenheim_07_puresky e06e7f63d48dbe86a5f5a7f987920fa87fd1bfc9de017ce74ce91617b33161c1
storm        overcast_soil_puresky  5414e1ac0c35e451d28595b2a2cba05e2ca301fdeb755b0a469408443093dafc
dusk         belfast_sunset_puresky 273003109ca1cfb798ce6b96e09ac8440f763d0ef0c376bbe77492613540b4a3"

for want; do
  grep -q "^$want " <<< "$skies" || { echo "get-skies.sh: there is no sky \"$want\", only: $(cut -d' ' -f1 <<< "$skies" | xargs)" >&2; exit 64; }
done
mkdir -p "$out"
part=$(mktemp "$out/.part.XXXXXX")
trap 'rm -f "$part"' EXIT
bad=0
while read -r name file sum; do
  if [ $# -gt 0 ] && [[ " $* " != *" $name "* ]]; then continue; fi
  to=$out/$name.hdr
  if [ -f "$to" ] && echo "$sum  $to" | sha256sum -c --status; then echo "$name: is there"; continue; fi
  if curl -fsSL --retry 2 --max-time 300 -o "$part" "https://dl.polyhaven.org/file/ph-assets/HDRIs/hdr/2k/${file}_2k.hdr" &&
    echo "$sum  $part" | sha256sum -c --status; then
    chmod 644 "$part"
    mv "$part" "$to"
    echo "$name: fetched"
  else
    echo "get-skies.sh: cannot fetch $name, or it is not the file it was" >&2
    bad=1
  fi
done <<< "$skies"
exit $bad
