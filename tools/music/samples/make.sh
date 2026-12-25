#!/bin/bash
# Speaks the words that the songs use, with eSpeak NG (https://github.com/espeak-ng/espeak-ng, GPL-3.0-or-later; what it says
# is ours). Needs espeak-ng 1.52 and sox. Run it here after you changed the list, and commit the files.
set -eu
cd "$(dirname "$0")"
say() { # NAME WORDS: male voice, slowly, without the silence around it. [[...]] are eSpeak's phonemes
  espeak-ng -v en-us+m3 -s 108 -p 28 -a 180 -w "$1.raw.wav" "$2"
  sox "$1.raw.wav" -r 24000 -b 16 -c 1 "$1.wav" silence 1 0.002 0.05% reverse silence 1 0.002 0.05% reverse gain -n -1
  rm "$1.raw.wav"
}
while IFS='|' read -r name words; do
  [ -n "$name" ] && say "$name" "$words"
done <<'WORDS'
ultra|[['VltrA:]]
qooked|cooked
ultraqooked|[['VltrA:]], cooked
lets_cook|let's cook
overcooked|over, cooked
well_done|well done
preheat|pre, heat
fire|fire
flambe|[[flA:m'beI]]
hot|hot
order_up|ordder, up
stay_sharp|stay sharp
more_heat|more heat
kitchen|welcome, to the kitchen
raw|raw
rocket_jump|rocket, jump
bite|bite
burn|burn
acid_bath|acid, bath
pressure_cooker|pressure, cooker
do_not|do not
open|open
WORDS
{ echo '&['; for f in *.wav; do n=${f%.wav}; echo "    (\"$n\", include_bytes!(\"../samples/$f\") as &[u8]),"; done; echo ']'; } > words.in
