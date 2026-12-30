# Architecture

Qooked is one program made of small Blood packages. Most of them are Quake's game rules and know nothing about the computer they run on. A thin layer at the top opens the window and carries things in and out.

That border is the most important idea here. Because the game itself never touches the disk, the clock, the network or the graphics card, a test can run a whole match without a window, and two runs with the same input give the same bytes.

## Packages

```mermaid
flowchart TD
    app["app<br>window loop, folders, dedicated server"]
    subgraph game["The game: plain Blood, no operating system"]
        host["host<br>one frame, commands, saved games"]
        sv["sv<br>server: world, physics, monsters"]
        cl["cl<br>client: view, effects, demos"]
        ui["ui<br>console, menu, status bar"]
        snd["snd<br>mixer, music"]
        net["net<br>connections"]
        progs["progs<br>QuakeC machine"]
        model["model<br>maps, monsters, pictures"]
    end
    subgraph machine["The computer"]
        plat["plat<br>window, input, sound card (SDL3)"]
        render["render<br>picture"]
        gpu["gpu<br>Vulkan"]
    end
    app --> host
    app --> plat
    app --> render
    host --> sv & cl & ui & snd & net
    sv --> progs & model
    cl --> model
    ui --> cl
    render --> model
    render --> gpu
```

An arrow means "uses"; if a package also uses what stands further behind, that arrow is missing. Two packages are left out: `q`, which all of the game uses (vectors, text, messages, settings, commands, files, the protocol, the types that cross borders), and `parity`, which writes the traces for [comparisons with the C program](parity.md).

The table in [porting.md](porting.md) says which C file became which package. In the folder `app` there are also programs for tests and pictures without a window, and `pkg/shot` draws single pictures for people who write shaders.

## One frame

```mermaid
sequenceDiagram
    participant A as app
    participant P as plat
    participant H as host
    participant C as cl
    participant S as sv
    participant U as ui
    participant M as snd
    participant R as render

    A->>P: poll
    P-->>A: keys, mouse, gamepad
    A->>H: key, mouse, sticks, then frame(dt)
    H->>H: run the commands of the console buffer
    H->>C: build a move
    C-->>H: packet "move"
    H->>S: packets of all players
    S->>S: players, QuakeC, physics
    S-->>H: packets: what changed, sounds
    H->>C: packets of the server
    C-->>H: q.Scene, sound commands
    H->>U: draw
    U-->>H: list of q.Quad
    H->>M: sound commands, place of the ears
    A->>R: scene, quads
    R->>P: picture in the window
    A->>M: mix
    M-->>A: samples
    A->>P: play
```

`app/src/play.blood` is the outer loop, `Game.frame` in `pkg/host/src/frame.blood` the inner one. It keeps the order of `_Host_Frame` in the C source, because monsters, demos and random numbers depend on it.

**Two rhythms.** Quake's physics change a little with the frame rate, even a jump gets higher. So with `host_maxfps` above 72 the server does not follow every picture: it runs about 72 times a second, always at the picture that is nearest to that time (at 144 Hz every second one), and the client blends between the last two states of the world. Up to 72 there is one server frame for each picture, exactly as in the original. The idea is from vkQuake.

In single player the world stands still while the menu or the console is open.

## Why server and client are separate

Quake has always been a network game that also runs alone. The server knows the truth: where everything is, how much health a monster has. The client knows only what the server tells it, draws that and sends back keys and view angles. In single player both live in one program and talk through a connection inside of it, with the same messages as over a network.

This separation costs a little work in every frame, and it pays for that:

- Network games and demos come for free. A demo is a file with the messages of a server.
- Each half can be tested alone against QuakeSpasm's code: feed the server recorded messages of a client, or the client a recorded demo.
- A dedicated server is the same program without `render` and `snd`, and without the window of `plat`.
- Nothing in the renderer can change the game, because it never sees the game. It gets a `q.Scene`.

## What crosses which border

| From, to | What | Where it is defined |
|---|---|---|
| server, client | bytes of Quake's protocol, as `q.Packet` (reliable or not) | `pkg/q/src/msg.blood`, `proto.blood` |
| server, QuakeC | cells of 4 bytes, as in the original: globals and entity fields | `pkg/progs/src/types.blood` |
| client, renderer | `q.Scene`: camera, things to draw, lights, particles, fog | `pkg/q/src/scene.blood` |
| ui, renderer | list of `q.Quad`: rectangles with a picture and a colour | `pkg/q/src/scene.blood` |
| server and client, mixer | list of `q.SndCmd`: start, stop, music | `pkg/q/src/scene.blood` |
| host, app | `wants`: write this file, load that one, take a picture | `pkg/host/src/host.blood` |
| net, app | datagrams that wait in a list; `net.pump` moves them through sockets | `pkg/net/src/socket.blood` |
| app, window | `plat.Host`: events in, sound out, a clock | `pkg/plat/src/host.blood` |
| render, graphics card | `gpu.Vk`: about 70 calls with numbers as handles | `pkg/gpu/src/gpu.blood` |

Each of these is plain data. No package keeps a pointer into another one, and nothing is global: the state is in structs (`Server`, `Client`, `Ui`, `Mixer`, `Renderer`) that are passed along. What nearly everybody needs (settings, command buffer, files, printed text, random numbers, clock) is `q.Ctx`, always the first parameter `cx`.

Blood writes down what a function may do to the outside as part of its type: `needs { gpu.Vk }`. A function without `needs` cannot open a file, even by accident. The compiler checks the border for us.

## Where C is used, and why

Two packages contain C, about 5,000 lines together:

- `pkg/plat/src/shim.c` talks to SDL3: window, keyboard, mouse, gamepad, sound card. `log.c` beside it writes the [log](#the-log), and `about.c` knows the system, the processor and the memory for its first lines. `windows.c` is for Windows alone: a console window for a server, a goodbye to the others when somebody signs out, a message after a crash, a larger stack.
- `pkg/gpu/c/` talks to Vulkan: memory, images, pipelines, ray structures, frames. `gone.c` handles a card that gives up.

Both libraries describe themselves in C headers, with nested structs full of pointers, unions and callbacks. Blood can call C functions, but it does not read headers. Writing all those structs again in Blood would be a second, unchecked copy of them, in the part of the language where the compiler no longer helps (`Unsafe`). A small C file knows them exactly, and Blood sees a few functions with numbers, slices and flat structs. For the structs that both sides share a test compares every offset.

The rules for that C: it holds no game logic, it returns an error instead of ending the program, it compiles with gcc and clang without a single warning, and the rest of Blood code contains no `Unsafe`.

## Errors

| What happens | How it is written | Result |
|---|---|---|
| the running game cannot go on (`Host_Error` in C) | `fail .Error("...")`, type `q.Stop` | back to the console, the program goes on; a server without a window ends |
| a demo ends, the server says goodbye | `q.Stop.EndGame` | the next demo of the loop, or else the console |
| quit | `q.Stop.Quit` | settings are saved, the program ends |
| a broken file or packet | `.None`, or a failure of its own such as `q.BadPack` | a message; the file or packet is left out |
| the window or the graphics card says no | `plat.HostError`, `render.RenderError` | a message in words, exit code 1 |
| the graphics card is lost while playing | `gpu.FRAME_LOST` | [the renderer starts again](#when-the-graphics-card-gives-up), at most twice within a minute |
| a mistake of ours: bad index, integer overflow | Blood ends the program | a report of the bug, please |

`fails { q.Stop }` in the type of a function and `?` at each call take the place of C's `longjmp`. All of them end in `Game.stop`.

Files and packets are never trusted: whoever reads one checks the length first. Tests feed the loaders and the network with thousands of damaged ones.

### When the graphics card gives up

A shader ran for too long, a driver has a fault, or somebody installs a new one: the system stops the driver and starts it again. Every call of Vulkan fails from then on, and some never return. `app/src/play_card.blood` has the way back:

1. The log gets what is known: the call, the `VkResult`, how many jobs the card has done, the pass that it was busy with, and what was in the picture.
2. The settings are written, and the game of a single player is saved as `rescue`. The page Load shows it as a line of its own. One from an earlier start gets another name first.
3. The card is closed in a thread, because the driver may take its time or hang. After ten seconds nobody waits for it any more.
4. Every half second another thread asks whether there is a card, for up to 15 seconds. In a computer with two it asks for the one that was lost, and only after ten seconds for any. Then the renderer starts again and loads the map anew.

Meanwhile the window answers. Alone the world waits; a game with others goes on without a picture, so nobody is thrown out. The third loss within a minute ends the program with a message, and so does a driver that does not come back. A good picture in between does not count, for a fault that comes back every few seconds shows many of them.

`--lose` pretends all of this, see [development.md](development.md#finding-a-fault).

## Random numbers

The game has one stream, `cx.rng`: `seed = seed * 1103515245 + 12345`, result `(seed >> 16) & 0x7fff`. It is called exactly where the C code calls `rand()`, in the same order. One call more or less and every monster acts differently from then on, which is what makes the comparison with C so sharp: a single wrong call shows within a few frames.

Particles have a stream of their own, so that the number of sparks does not decide what a monster does. The renderer has its own as well. The mixer draws from the stream of the game, as in C, but only when the same sound starts twice in one frame.

## Time

- `cx.realtime` and the server's time are `f64` seconds, as in C. Positions and speeds are `f32`, as in C. Changing either changes the game.
- `app` measures the time between two frames and hands it to `Game.frame(dt)`. The game never asks a clock. Tests and films pass a constant.
- A frame counts for 0.001 to 0.1 seconds. After a longer pause the game goes on where it was.
- Outside, `app/src/pace.blood` spaces the frames evenly for `host_maxfps`, and about 50 ms of sound are kept in stock.

## Text

Quake's text is bytes, and the upper half of them are bronze letters and symbols of its font. In Blood that is a `str` with one character U+0000 to U+00FF for each byte. `q.from_bytes` and `q.to_bytes` convert at the edges.

## Files

When a game starts, `app/src/gamedir.blood` reads its folders into memory, in layers:

1. `id1`, the game data
2. `assets/qooked`, our own files: the chainsaw with its QuakeC, and the compiled shaders
3. the player's folder for `id1`, with settings and demos: `player/id1` beside the program
4. for a mod its folder, and then the player's folder for it: `player/<game>`

A later layer wins. Only compiled shaders come from `assets/qooked` alone, because the driver of a graphics card trusts them. Inside of a folder `pak` files win over loose files, as in Quake. After that the game reads only from memory (`cx.files`); what it wants to write goes through `wants`. That goes into the player's folder and nowhere else.

**The player's folder** is `player` beside the program, on every system, or the one that `-savedir` names. The game writes into no other: whoever deletes the folder of the game has removed everything. `app/src/folders.blood` finds it. On Windows the log begins before Blood does, so `pkg/plat/src/windows.c` finds it too, and both have to agree. At the start the game tries whether it can write there. If not, it says so and ends; it never takes another place by itself. `tools/release/own-folder.sh` watches with `strace` that all of this is so, also for the libraries that we link and for the graphics driver, and `tools/windows/own-folder.sh` does the same for Windows with Wine.

Versions up to 0.3.0-alpha.10 wrote into `~/.local/share/qooked` and `%APPDATA%\qooked`. `app/src/old_files.blood` copies the files of the player from there when there are none in the new folder. Until all of them are there, a mark lies beside them, so a copy that was cut off is done again and never counts as complete.

## The log

A player sends `qooked.log` with a report, so it has to say by itself what somebody would otherwise ask him. `app/src/report.blood` writes the head (version, time, system, processor, memory, command line, folders), `play_log.blood` the rest: the card with its driver and memory, the screens, every setting that is not as it comes, the quality, each map and how long it took. The text of the console goes in as it is. Lines of the log's own begin with the time.

`pkg/plat/src/log.c` writes the file, for the program and for the other parts in C:

- **A text is in the file when the call returns**, so no crash takes it away. A thread then has the system bring it to the disk, for a graphics driver can freeze the whole computer. No picture waits for the disk.
- **It goes straight into the file, not through stdout.** The Explorer sets a flag in `STARTUPINFO` after a double click, and Windows 11 then gives a program no stdout, whatever it does. Up to 0.3.0-alpha.11 most of the log was lost that way.
- **stderr leads into it as well.** There Blood says why it stops the program, in the same moment. On Linux a small process of ours, `qooked-log`, listens to that and ends with the game.
- **A fault is written once and then counted**, after 10, 100 and 1000 times and at the end. The text of the console has 448 KB and 8 KB more for each minute. So an hour of play stays below a megabyte, whatever a mod prints. A server on Windows has no such limit, for its window shows what stands in the log.
- **The home folder becomes `~`**, because it often holds the name of the player.

## Threads

Game, renderer and mixer run after each other in one thread, and the graphics card works on up to two frames beside it. That keeps runs repeatable and the code simple. When a map loads, five seconds of sound are mixed ahead. Music that goes on afterwards takes up what nobody has heard of them, so it has no gap.

At the start there are helpers: up to 16 threads have the graphics driver translate the shaders (`pkg/gpu/c/pipe.c`). Whoever uses a shader waits until it is there, so nothing depends on their order. The result stays in `player/shaders.bin` for the next start. Mesa and NVIDIA's driver would keep it a second time, in the player's home, so on Linux `plat_leave_nothing` in `shim.c` switches those stores off for our process.

One thread waits for the disk in the place of the game, which only [writes its log](#the-log). And two short ones talk to a driver that may never answer, [after the card gave up](#when-the-graphics-card-gives-up).

## How we know that it works

- **Against C:** [parity.md](parity.md) describes how scripted games are compared with QuakeSpasm, frame by frame and bit by bit.
- **Without a window:** `plat.Host.Null` is a pretend window, `qooked.headless.main` plays whole games on a terminal.
- **Pictures:** lavapipe, Mesa's Vulkan for the CPU, draws with ray queries. Tests of the renderer read the pictures back and compare numbers.
- [development.md](development.md) says how to run all this.
