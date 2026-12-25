# Loops for the tests of the music

Both files hold 30011 samples of two tones that go on from the end to the beginning without a step: 275 waves on the left, 1613 on the right.

`loop.ogg` was made like the songs in `assets/qooked/music`, by ffmpeg with libvorbis:

    ffmpeg -f lavfi -i "aevalsrc=0.5*sin(2*PI*275*n/30011)|0.5*sin(2*PI*1613*n/30011):s=48000,atrim=end_sample=30011" \
      -map_metadata -1 -fflags +bitexact -flags:a +bitexact -c:a libvorbis -q:a 10 -page_duration 100000 loop.ogg

`cut.ogg` comes from the middle of a longer file. No block begins or ends there: the first page says that 200 samples lie before the start,
the last page that a part of the last block does not belong to the file.

    ffmpeg -f lavfi -i "aevalsrc=0.5*sin(2*PI*275*(n-5000)/30011)|0.5*sin(2*PI*1613*(n-5000)/30011):s=48000,atrim=end_sample=40011" long.wav
    oggenc -q 10 -s 1 -o long.ogg long.wav
    vcut long.ogg before.ogg rest.ogg 5000
    vcut rest.ogg cut.ogg after.ogg 30011
