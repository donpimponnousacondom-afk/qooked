# How Qooked is ported

Qooked is a port of Quake's C source to Blood. The reference is [QuakeSpasm](https://github.com/sezero/quakespasm)
(GPL-2.0-or-later), which is id Software's GLQuake with twenty years of fixes. When this guide and the C code disagree about
behaviour, the C code wins.

## Packages

| Package | What it is | C files it comes from |
|---|---|---|
| `q` | vectors, text, messages, cvars, command buffer, game files, the protocol, the scene | `common`, `mathlib`, `cvar`, `cmd`, `crc`, `protocol.h` |
| `model` | maps, models, sprites, pictures; what is where in a map | `gl_model`, `wad` |
| `progs` | the QuakeC virtual machine and its entities | `pr_exec`, `pr_edict` |
| `sv` | the server: world, physics, monsters, builtins, clients | `world`, `sv_*`, `pr_cmds`, half of `host_cmd` |
| `cl` | the client: messages, prediction of motion, demos, view, particles, lights | `cl_*`, `view`, `chase`, `r_part` |
| `net` | loopback and UDP connections | `net_*` |
| `snd` | mixer and music | `snd_*`, `bgmusic` |
| `ui` | console, keys, menu, status bar, 2D pieces | `console`, `keys`, `menu`, `sbar`, `gl_draw`, `gl_screen` |
| `host` | frame loop, commands, saved games | `host`, the other half of `host_cmd` |
| `plat` | window, input, sound card, through SDL3 | `gl_vidsdl`, `in_sdl`, `snd_sdl` |
| `gpu` | a thin layer over Vulkan | new |
| `render` | the renderer and its shaders | new |
| `app` | `main` | `main_sdl` |

Only `plat` and `gpu` contain C. Everything above them in the table is plain Blood: it touches no operating system, so tests can run
the whole game without a window.

## Rules

1. **One namespace per package**, the package's name. A C prefix becomes the namespace and the rest snake_case: `SV_LinkEdict` is
   `sv.link_edict`, `PF_setorigin` is `sv.pf_setorigin`. Name the C function in the doc comment when the name differs.
2. **No global state.** What C keeps in globals lives in a struct that is passed along. The first parameter is always
   `mut cx: q.Ctx` where a function needs cvars, the command buffer, files, printed text, random numbers or the clock. Then the
   state of the package: `mut sv: Server`, `mut cl: Client`.
3. **Errors** that end a game (`Host_Error`, `Host_EndGame`, `Sys_Error`) are `fails { q.Stop }`. Bad files give `.None` or a failure of
   their own, never a trap.
4. **Text** is `str` with one character U+0000..U+00FF for each Quake byte (bytes 128 and up are the bronze letters). Convert only at the
   edges, with `q.from_bytes` and `q.to_bytes`.
5. **Port behaviour, not code.** Keep the order of side effects, the constants and the float widths of C (`f32` where C has `float`,
   `f64` where it has `double`), because demos, monsters and saved games depend on them. Leave out what only served old graphics, DOS,
   Windows or 1996. These commands of QuakeSpasm do not exist for that reason: `cd`, `flush`, `gl_describetexturemodes`, `gl_info`,
   `hunk_print`, `imagedump`, `imagelist`, `mcache`, `music_jump`, `pointfile`, `timerefresh` (`--bench` measures better), `vid_test`,
   `vid_unlock`, `vid_describemodes`, `vid_describecurrentmode`, `viewframe`, `viewmodel`, `viewnext`, `viewprev`. Nor do the settings
   `r_fullbright` and `r_lightmap`: `r_debug 1` and `r_debug 11` show the same.
6. **Random numbers** come from `cx.rng`, called exactly where C calls `rand()`. The C reference build uses the same generator.
7. **Never trust a file or a packet.** Check lengths first; a bad index ends the program in Blood.
8. **Comments** say why, or name the C function. A file starts with one line that says what it is and which C file it comes from.

## Traps in Blood 0.0.22 that a port runs into

- `let e = v[i]` then `e.hp = 2` changes a copy, without a warning. Write `v[i].hp = 2`, `for e in mut v`, or call a function that
  takes `mut e: Ent`.
- Never change a value in an expression that also reads it: `x += f(mut x)`, `f(v, g(mut v))`, `v[i] + f()?` give wrong results
  without an error. One call per line, its result in a `let`.
- A write through `if o is .Some(x) { x = .. }` is refused or lost. Assign the whole option.
- A `loop` whose last line is a value runs once. Use `while`.
- `-5i64.abs()` is 5. `a ?? (return b) * c` drops `* c`. `"$args[0]"` prints the list; write `"${args[0]}"`.
- `for i in 0..v.len()` reads the length once. C loops that grow while they run need `while`.
- Integer overflow, a shift that is too large and a bad index end the program, in release builds too. Where C wraps on purpose use
  `wrapping_add` or `@overflow(wrap)`. Float to integer saturates, integer to integer wraps.
- Hot loops take a slice (`mut fb: [u32]`), never a `Vec`: ten times faster.
- `f(if c { a } else { b })` copies the chosen value and all it owns. Write the call twice.
- A const table with `str` or `Vec` in its rows is copied whole at every read. Make rows `@derive(Copy)`.
- **A rebuild can link old code** after two calls with names of the same length change places. If an edit seems to do nothing, and
  always before you call something proven: `BLOOD_QUERY_V2_COLD=1 tools/heavy blood test ...`.

The language itself is described in `.claude/skills/blood/`. Exact signatures of the standard library are in
`~/.blood/toolchains/v0.0.22/share/skill/std.sig`, made for `grep`.

## Working on it

```sh
export PATH="$HOME/.blood/bin:$PATH"
blood check pkg/sv                     # after every edit, a fraction of a second
tools/heavy blood test pkg/sv          # tests live beside the code in *_tests.blood
tools/heavy blood build qooked.main --release -o build/qooked
```

- Run commands from the root of the checkout, one Blood command at a time in each checkout.
- Tests read game files from `data/`: a link to, or a folder with, the unpacked files of LibreQuake (`data/progs.dat`,
  `data/maps/start.bsp`). A missing file must fail the test, not skip it. A test that reads files says
  `provide { std.sys.Host } { ... }` and its package has `test_caps: [.Fs]`.
- `app/src/soak.blood` plays the whole game without a window: the campaign as a table, a random player for hours, nonsense from the
  console, broken files, demos. Its first lines say how. After a change of server, client or host run
  `tools/heavy build/soak --campaign` and `tools/heavy build/soak --minutes 2 --pace jumpy --sound`; each takes two minutes.
- Test what can go wrong: real files, real maps, broken input. Numbers that come from C are the best tests.
