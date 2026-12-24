# QuakeC of Qooked

LibreQuake's game code (folder `qcsrc`, tag v0.09-beta, commit d1515ca9bc01e590f2d54dc496f55c9a4ed72369) plus the chainsaw.
GPL-2.0-or-later. `README` is LibreQuake's own.

The unchanged sources, compiled by `tools/deps/qcc.sh`'s FTEQCC with `-D__LIBREQUAKE__ -O3`, give LibreQuake's `progs.dat`
byte for byte. So every difference between the two files is one we made. See it with

```sh
tools/assets/progs_diff.py data/progs.dat assets/qooked/progs.dat
```

Build: `tools/heavy tools/assets/build_progs.sh`. Our code is in `chainsaw.qc`; hooks elsewhere are marked `// QOOKED`.
