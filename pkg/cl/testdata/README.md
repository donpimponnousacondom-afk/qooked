# Demos for the tests of the client

`play15.dem` (map `lq_e0m1`), `play666.dem` and `play999.dem` (map `lq_e1m1`) hold about 17 seconds of LibreQuake each, in the
protocol of their name. The reference build of QuakeSpasm (`tools/parity`) played them after `play.script` and recorded them:

    tools/parity/run.sh out -protocol 666 -script play.script -frames 1200     # the script starts with "0 record play666 lq_e1m1"

`multi.dem` begins on `lq_e1m1` and goes to `lq_e1m2` with `changelevel` in frame 200 (script: `0 record multi lq_e1m1`, `60 +forward`,
`200 changelevel lq_e1m2`, `400 -forward`, `590 stop`).

The numbers in `src/trace_tests.blood` and `src/flow_tests.blood` are hashes (`hash.py`) of what the same build traces when it plays a demo
(`-demo play666`), reduced to time, signon, visible things, lights, statistics, the random number of each frame, and sounds. Particles have random
numbers of their own in that build, as they do in `pkg/cl`.
