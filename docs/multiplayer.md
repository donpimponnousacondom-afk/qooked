# Multiplayer: how it is tested

`tools/mpcheck.sh` plays network games over UDP on 127.0.0.1 between Qooked and QuakeSpasm, the C program it is ported from. Every
program writes a report: the server what is true, each player what he was told and shown. A script compares them message by message:
place, angles, model, frame, skin, colours, health, armour, items, weapon, ammunition, scores, names. It also reads the console texts.

```sh
# tools/deps/quakespasm.sh gets the source of QuakeSpasm, exactly one version. It is only read.
DATA=<folder with LibreQuake's id1> tools/mpcheck.sh                           # everything; with JOBS=8 in five minutes
DATA=... KEEP=build/mpcheck/out tools/mpcheck.sh mix saw talk-q                # groups or single games, reports are kept
tools/mpcheck.sh --list
tools/mpcheck/smooth.py build/mpcheck/out                                      # how evenly each client showed the players
```

| Games | What they play |
|---|---|
| `mix`, `listen`, `full` | each program as server, both as players, protocols 15, 666 and 999, 15 players |
| `maps` | all deathmatch maps, the largest campaign maps in coop, everybody stays connected |
| `exit`, `twice` | a player walks through an exit; the map changes again while the players are on their way into it, also on a server with five frames a second |
| `rules`, `talk` | teamplay, time and frag limit, restart; say, say_team, tell, name, color, ping, status, pause, kill |
| `leave`, `hang`, `crowd`, `kick`, `ban`, `ask` | leaving and coming back, dying without a goodbye, full servers, what other machines ask |
| `line` | delay, jitter, loss, duplicates, wrong order, three seconds of nothing, changes of map over such a line (`relay.py`) |
| `join` | what brings a player into the game gets lost by plan: his request, the answer, both, and then the end of every message until he plays, or what confirms it |
| `foes` | damaged messages, garbage, commands a client may not use, floods of data and of commands, seats taken and never used (`hostile.py`) |
| `stranger` | a server that wants to harm its players: it types into their consoles, never ends the signon, sends nonsense (`stranger.py`) |
| `saw` | the chainsaw: who dies, who hears it and where, and that it falls silent |
| `mode` | [ULTRAQOOKED](playing.md#ultraqooked) with players of both kinds: QuakeSpasm reads its line as a comment |

The two programs are `app/src/mp.blood` and `tools/mpcheck/mpref.c`; the first describes the format of the reports. The games are in
`tools/mpcheck/games.py`. A name that ends in `-q` or `-c` tells which of them is the server.

Besides the comparison these rules hold in every game (`check.py`):

- Whom the server has let in comes into every map within two seconds. From then on he hears of the game at least once a second, until the
  map ends or he leaves, and he goes along into the next map. Over a bad line he has more time.
- Messages come in the right order. Each of them shows him himself and whoever touches him.
- His screen shows the players of the last message, on their way to where it has them, and nobody else.
- What a player says arrives at the server and at all others, once and in the right order. Only what he says in the last two seconds of a
  map may get lost on the way to the server.
- In a tour through several maps the planned changes of map happen, and no others.
- No program of ours stands still for more than five seconds, or computes for more than three without a break.

A rule that has gone blind looks like a good game. So `spoil.py` puts faults into copies of the reports of some good games, at least one for
every rule, and the comparison has to find each of them. It also makes changes that do no harm, such as a lost message, and there it has to
find nothing.

No game may fail by chance. A script does not count on a fast machine: its clock starts when everybody is in the game and stands still at
every change of map until everybody has arrived (`players 3 lq_e1m1`). When a busy machine stops a program for a while, its report says
so, and that time does not count, nor does the second until a message comes again that got lost meanwhile. The time that the program
computes does count. What a test needs happens on purpose: the relay loses the messages of joining by plan, and somebody walks into the
chainsaw. `STOPS=2 tools/mpcheck.sh` puts that to the test: it stops the programs again and again for up to two seconds, and every game has
to be good. If one fails now and then all the same, its logs have the reason. `tools/check.sh` plays it once more and keeps the logs.

The copy of QuakeSpasm for these games differs from the original in two places (`build.sh`). The original takes everybody with the same
address for one player who comes back; the copy looks at the port too. And while a player loads a map, the original sends a sign of life
even if his last message is not confirmed yet. That takes the place of the message, and nothing he says arrives any more, on any server.
The copy waits.

QuakeSpasm's `slist` needs a real network and is not tested. Tests without sockets and real time: `pkg/host/src/lan_*tests.blood`.

## On Windows

`mpcheck` runs on Linux. With every zip for Windows `tools/windows/try.sh` plays two shorter games, `net` and `server`, with Wine in the place of
Windows: with real keys in the menus of two programs, and against a server in its console window. What follows was found on real Windows
computers in December 2026, with `tools/release/windows/try.ps1`, which does the same there and more.

Once, in December 2026, the games of the table above ran on Windows as well, all whose server is not QuakeSpasm, and with Qooked in its
place among the players. All were good. The scripts had to be changed for that: they end programs with signals, which Windows does not
have, and Python writes other line ends there.

What Windows does differently, and why it does no harm here:

- For every message to a program that was killed, Windows hands an error back, and who takes that for the end of the socket stops listening.
  Blood switches it off. The trial `server` kills a player, and the others go on.
- A wait for a signal ends there in steps of 16 ms, too coarse for an even pace. The server sleeps in another way and is exact to a
  millisecond.
- Blood's `Poll` watches only sockets there, no console and no pipe. A thread in `pkg/plat/src/windows.c` waits for what is typed, so that
  the server need not.
- Whoever writes into a console window has to wait while somebody marks text there, and after the key Pause. So the server writes only into
  its log, and another thread copies the text into the window, and into the file or the pipe that it is led to.
- When somebody signs out, Windows ends a program as soon as its windows have answered. Those of a console and of SDL answer at once. One
  more, which nobody sees, keeps Windows waiting until the program has said goodbye and ended.

## Playing with people who have QuakeSpasm

Qooked servers run our game program with the chainsaw. Another engine needs its files, or it stops with "Model progs/v_saw.mdl not
found": copy `assets/qooked` beside `id1` and start it with `-game qooked`. Qooked itself joins servers of either kind as it is.

## Where Qooked differs from QuakeSpasm on purpose

- One socket and one port for all players of a server, so that a router has to forward one port only.
- Two players behind the same router can play together.
- A connection that never says a word loses its seat to others after five seconds if the server is full.
- When another program has the port of a server, the server tries again every five seconds. A dedicated server that finds it taken at the
  start ends instead.
- `connect` with an address or with a name that has a dot goes there at once. Any other name is looked for in the local network first, and
  `connect` alone takes the only server there is, both as in QuakeSpasm.
- `changelevel` to a map that does not exist does not end a dedicated server. If the last exit leads there, the same map starts again.
- When the map changes again while a player is still on his way into it, the server waits for the answer that he owes from the first
  change. QuakeSpasm may take that answer for one about the second map. Then the player waits for ever or plays on in the wrong map, and
  one with QuakeSpasm who is still loading is thrown out ("CL_KeepaliveMessage: received a message").
- Players of a coop game cannot use `ban`.
- What a server on another machine, or a demo, types into the player's console runs only if nothing of it lasts ([SECURITY.md](../SECURITY.md)). A
  server that wants to bind keys or save settings for its players cannot do it; `developer 1` shows what was left out.
- A player far away may send 100 commands at once and 20 more a second; whoever sends more is thrown out. `spawn` counts once a map,
  `kill` once a moment, and talk is left out for those whose line is full.
- Line breaks in names become blanks.
- The noise of a chainsaw moves with its owner.
- A server that plays [ULTRAQOOKED](playing.md#ultraqooked) types the line `//ultraqooked 1` into the console of every player, before the
  music track of each map. Qooked then plays the songs of that mode. Every other program reads a comment and does nothing. A server of a
  normal game sends the same bytes as ever.
