# QuakeC of Qooked

LibreQuake's game code (folder `qcsrc`, tag v0.09-beta, commit d1515ca9bc01e590f2d54dc496f55c9a4ed72369) plus the chainsaw, room for a party in coop, and a few repairs.
GPL-2.0-or-later. `README` is LibreQuake's own.

The unchanged sources, compiled by `tools/deps/qcc.sh`'s FTEQCC with `-D__LIBREQUAKE__ -O3`, give a `progs.dat` with the same
header counts, globals, fields and the same code in all 2,084 functions as the shipped one (only the order of tables differs). So every difference between the two files is one we made. See it with

```sh
tools/assets/progs_diff.py data/progs.dat assets/qooked/progs.dat
```

Build: `tools/heavy tools/assets/build_progs.sh`. Our code is in `chainsaw.qc` and `coop.qc`; hooks and repairs elsewhere are marked `// QOOKED`.
