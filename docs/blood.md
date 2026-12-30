# What this port says about Blood

[Blood](https://blood-lang.org) is a young systems language, a few weeks old and by its own words pre-alpha: nothing is promised to stay the
same before 1.0. Qooked is also a test of it. Can somebody write a whole game in it, with the exact behaviour of a C program from 1996, a
sound mixer, network play and a modern renderer? This page is for people who ask themselves the same about their own project.

**In short**

- Yes, it works. The game gives the same results as the C program, bit for bit, and we never saw the compiler make a wrong
  program from a clean start.
- It is fast: a check of the whole project takes a few seconds, a release build about ten, and the game logic runs about as fast as C.
- Broken files and packets end in an error message, not in damaged memory. That came for free.
- The price is a dozen spellings that compile and do something else than they say. They are all known to the Blood project and all open.
- One of these is serious: a rebuild can link old code. Set `BLOOD_QUERY_V2_COLD=1` for everything that counts.

## How we know

Qooked was written on 24 December 2026 with Blood 0.0.22 on Linux, by a group of AI agents (Claude), each with a package of its own. They
learnt the language from the guide that comes with the compiler (`.claude/skills/blood`), and each wrote down what worked and what did not. This page
is made of those reports. What only one of them suspected was tried again or left out.

- Numbers were measured on a desktop computer with 12 threads that others used at the same time. Compare them with each other, not with yours.
- The traps below are tests in this repository: `pkg/q/src/language_tests.blood`. When a new compiler cures one, its test fails and this
  page has to change.
- `#1234` is an issue in [Blood's tracker](https://github.com/anomalyco/blood/issues). All of them were open on that day.

## What worked very well

**Floating point is the same as in C.** Quake's monsters, demos and saved games depend on the last bit of every calculation. Nine scripted
games with 18,800 frames, and the first 200 frames of 54 maps, give the same entities, network messages, sounds and view as
[QuakeSpasm](https://github.com/sezero/quakespasm) compiled with gcc -O2, apart from a few wanted differences that [parity.md](parity.md) lists. Development and release builds agree with each other: 80 float
functions with 300,000 inputs each gave the same bits in eleven kinds of build.

**No wrong code.** 3,000 random QuakeC programs with 471 million calls of builtins, 54 random programs generated in both Blood and C, 480,000
collision traces: we found no difference that was the compiler's fault, as long as it built from a clean start (see [below](#a-rebuild-can-link-old-code-2519)).

**Bad input is harmless.** The loaders of maps, models and sprites took 800,000 randomly damaged files, the network code 60,000 hostile
packets. A wrong index can't read foreign memory: it ends the program with file, line, index and length. After a few repairs none of the
damaged files or packets did even that.

**Checked arithmetic finds real bugs.** Overflow ends the program in release builds too. That showed a jump to statement -1 in the QuakeC machine, a
light at a distance of 10^30 units, and a picture size whose product did not fit. C goes on in all three cases.

**The checker is fast enough to run after every edit.** After a small change it needs a tenth of a second for all 15 packages. Its messages name the place, say
what was expected, and often how to write it.

**Tests are cheap.** They stand beside the code and need no framework, and the results of pure tests are remembered until something they use changes.
`@budget(max_heap_allocs: 0)` turns "this must not allocate" into a test. The comparison with C above takes ten seconds, so everybody ran it all the time.

**The operating system is a parameter.** A function that wants files or the clock says `needs { std.sys.Fs }`, and only `main` or a test can
provide it. So the whole game, server, client, sound and menus, runs in tests without a window, and it is visible in each signature what a function can touch.

**C libraries are easy to use.** SDL3 and Vulkan sit behind 4,000 lines of C with a Blood signature for each function. The compiler builds the C files
itself, and a call costs about 2 nanoseconds.

**The result is small and self-contained.** An empty program has 163 KB, the game without its window 2.2 MB, and neither needs more than the C library. The
standard library had what the port wanted: gzip, UDP that does not block, conversions between floats and bits, exact number parsing.

**No unsafe code was needed.** Blood has `std.Unsafe`; no package of Qooked uses it.

## Speed against C

The QuakeC machine and the collision code are ported line by line, so they can be compared with the C they come from (QuakeSpasm, one core, best of three
runs, lower is better):

| | Blood | gcc -O2 | clang -O3 |
|---|---|---|---|
| QuakeC: a loop with arithmetic, ns per statement | 0.73 | 1.33 | 1.73 |
| QuakeC: entities and vectors | 1.35 | 1.54 | 1.99 |
| QuakeC: recursive Fibonacci | 3.20 | 3.04 | 3.63 |
| QuakeC: a loop that calls a builtin | 2.20 | 1.50 | 1.91 |
| QuakeC: 1,877 functions of LibreQuake's game code | 4.85 | 3.54 | 4.08 |
| Moving a box through the map `start`, ns per move | 512 | 501 | |
| Moving a box through the map `lq_e1m1` | 762 | 751 | |

The two rows where Blood wins say something about our program, not about the compiler: it does frequent pairs of statements in one step. The rows where it
loses are honest too: leaving the machine for a builtin costs more than in C. On the box moves, which are the same algorithm on both sides with all checks of
Blood switched on, the difference is 1 to 2 percent; when the computer was busier it was up to 25.

```sh
tools/heavy tools/vmref/build.sh <quakespasm>/Quake bench
tools/heavy blood test pkg/sv --release --show-output -k "moves allocate nothing"
```

Some other numbers: the largest map (46,434 faces) loads in 8 milliseconds. The server needs 4 to 65 microseconds for a frame of physics, the client 6 for a scene. The
music decoder runs at 460 to 800 times the speed of the music.

To get there you have to know a few things. Each is worth a factor, not a percent:

- **Hot loops take a slice, never a `Vec`.** Filling a picture of 640 x 360 takes 182 to 249 µs through `mut v: Vec<u32>` and 27 to 31 µs through
  `mut v: [u32]`. Only the signature changes; callers can still pass a `Vec`.
- **Checked arithmetic costs a factor of 10 in loops that could use vector instructions**, nothing elsewhere. `@overflow(wrap)` on the function, or a mask that proves that nothing
  can overflow, brings it back.
- **Bounds checks cost almost nothing when the compiler can see the length.** `blood profile --prove FILE` says which ones stay. A slice of a fixed size
  (`mut g[0..65538]`, indexed with 16 bits) more than doubled the speed of the QuakeC machine.
- `a.min(b)` on floats takes 0.43 ns and `if a < b { a } else { b }` 0.08. Conversions from float to integer are not done with vector instructions.

## Build times

This project on the 12 threads, when it had 37,000 lines in 13 packages:

| | Nothing kept | After a change in one function | After a change in a struct that all use |
|---|---|---|---|
| `blood check` | 1.9 s | 0.05 s | 1.2 s |
| release build of the game without window | 6.6 s | 1.2 s | 5.5 s |
| the same with `BLOOD_QUERY_V2_COLD=1` | 9.8 s | | |

Some hours later it had 53,000 lines in 15 packages, and other programs kept the computer busy. Then a check from nothing took 6 seconds and one after a change in a function 0.1,
a release build 10 to 15 seconds and 5 after such a change.

The store in `.blood` takes 100 to 200 MB for each checkout. Bigger projects take longer: another project of 140,000 lines needed 300 seconds and 4.8 GB of memory for its
first release build.

## Spellings that do something else

All of these pass `blood check`. If you remember only two rules: **never change a value inside an expression that also reads it**, and **`let` copies**.

```blood
let e = ents[0]
e.hp -= 10                  // changes a copy, ents[0] keeps its hp (#649)
ents[0].hp -= 10            // right. Also: `for e in mut ents { .. }`, or a function that takes `mut e: Ent`

at += read_byte(mut at)     // loses what read_byte did to `at` (#1215)
let n = read_byte(mut at)   // right: one call per line
at += n

length(v, add(mut v))       // `length` sees v after `add` (#917)

fill(mut if left { a } else { b })     // fills a copy (#1982)

v[5] + next()?              // if next fails, the bad index is never noticed (#3996)

loop {
    if n == 3 { return n }
    n += 1
    log(n)                  // if `log` returns a value, the loop ends after one round (#2119)
}

hours ?? (return -1) * unit // drops the `* unit` (#4009)
-5i64.abs()                 // 5: the minus belongs to the number (#1740)
"$args[0]"                  // prints the whole list, then [0]. Write "${args[0]}" (#2768)
let a: f32 = 7.038531e-26   // rounded twice, one bit off. Write 7.038531e-26f32 (#535)
```

The first two cost a C port the most, because `e = &ents[i]` and `x += f(&x)` are how C is written. There is no way to name an element of a list and
change it through that name. `blood check` says nothing about it, `blood lint` only in some cases.

### A rebuild can link old code (#2519)

This is the one to be afraid of. Take a function that calls `aaa` and then `bbb`, let the two change places, and build again: `blood build` says ok and the program does
what it did before. It happens when both names have the same length. `blood test` can pass a test that has to fail. Deleting `.blood` does not help.

```sh
BLOOD_QUERY_V2_COLD=1 blood build --release -o game      # this does, and costs a few seconds
```

We set it for every proof, for `tools/check.sh` and for releases.

## Different from C, on purpose

Not mistakes, but a port of C runs into each of them:

- `x.to_i32()` stops at the largest number and turns "not a number" into 0. C on x86 gives -2147483648 for both. Quake depends on it: `c_int` in `pkg/progs/src/exec.blood` does what C does.
- `for i in 0..v.len()` reads the length once. A C loop over a list that grows while it runs is a `while`.
- `-x` in C is `-x` in Blood, not `0.0 - x`: for x = 0 the sign differs. That one bit showed in the first frame of every comparison.
- There are no global variables. Everything C keeps in globals became a struct that is passed along. That is more typing, but now a server, a client and
  a test can live side by side.

## What cost time

- **All files of a package share one namespace, private functions and test helpers included.** Two people who both write `priv fn near` break the package when their
  branches meet (`duplicate_definition`). Nearly everybody ran into it. Give helpers a prefix.
- **Merges can be clean and wrong.** Git joined two branches that had both added the same call, `blood check` was content, and the work was done twice. Only the tests against C noticed.
- **`blood check` does not promise that it builds** (#2614). Functions with `needs`, generic functions and layers are only looked at by `blood build` and `blood test`.
- **Number literals need a type more often than one expects.** `let x = 3` alone is refused, `0..3` counts in `u64`, and a 32-bit index wants `0i32..3`.
- `priv fn Type.method` can only be called in its own file, and the message then says that there is no such method. A plain `priv fn` is visible in the whole package.
- Functions that can fail do not fit into tables of functions. `match` on a number does the job and is faster (6 ns against 18).
- A test that fails with an error says `returned error Bad (tag 1)`: no line and none of the error's fields. Put what you need to know into an `assert`.
- After a build that failed the old program is still there. Scripts must look at the exit code.
- A test may take 30 seconds. For whole games say `@timeout(ms: 120000)` or `blood test --timeout 300`.

## What is missing

- A formatter: `blood fmt` says "formatting is not implemented yet".
- An editor that helps. There is a language server (`blood lsp`) with types and definitions, but without completion or renaming.
- Files inside the program. C23's `#embed` in a C file does it; we load ours from folders.
- Libraries for games. The Blood repository has good packages for mathematics, pictures and tests, but nothing for Vulkan, SPIR-V, Ogg Vorbis or the mixing
  of game sound. We wrote ours. Qooked uses no package besides the standard library.
- Broadcasts in `std.sys.Net`. Manifests refuse most flags of the C compiler and linker, `$ORIGIN` among them, which finds libraries beside the program.
- Careful defaults for programs that are given away: a release build uses AVX2 (x86-64-v3) and stops on older CPUs, unless `BLOOD_CPU=x86-64` was set for the build, as we do for downloads.
- Time. The language changes nearly every day, and packages are tied to the version of the compiler. We pin one version and update on purpose.

## Would we do it again?

For a game or a tool of this size: yes, with two habits. Tests that compare with something outside of the program, because the traps above are silent, and cold builds for everything
that counts. The parts that hurt are things a compiler can learn to refuse. The parts that are good, results one can trust, speed, tests and builds within seconds, are the hard ones.

We would not yet choose it for something that has to be maintained for years, or where strangers' secrets are at stake: Blood's own documentation says that its
cryptography is not audited and that the language will change.
