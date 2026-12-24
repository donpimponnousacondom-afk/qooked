# Demos for the tests of the client

`play15.dem` (map `lq_e0m1`), `play666.dem` and `play999.dem` (map `lq_e1m1`) hold about 17 seconds of LibreQuake each, in the
protocol of their name. The reference build of QuakeSpasm (`tools/parity`) played them after `play.script` and recorded them:

    tools/parity/run.sh out -protocol 666 -script play.script -frames 1200     # the script starts with "0 record play666 lq_e1m1"

The numbers in `src/trace_tests.blood` are hashes (`hash.py`) of what the same build traces when it plays a demo (`-demo play666`), reduced to
time, signon, visible things, lights, statistics, the random number of each frame, and sounds. In that build `r_part.c` had a `rand()`
of its own that starts with 77, because the particles of `pkg/cl` have one.
