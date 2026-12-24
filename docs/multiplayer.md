# Multiplayer: how it is tested

`tools/mpcheck.sh` plays network games over UDP on 127.0.0.1 between Qooked and QuakeSpasm, the C program it is ported from. Every
program writes a report: the server what is true, each player what he was told and shown. A script compares them message by message:
place, angles, model, frame, skin, colours, health, armour, items, weapon, ammunition, scores, names. It also reads the console texts.

```sh
# QuakeSpasm's source lies in build/quakespasm and is only read. docs/development.md says which version, and how to get it.
DATA=<folder with LibreQuake's id1> tools/mpcheck.sh                           # everything, about five minutes
DATA=... KEEP=build/mpcheck/out tools/mpcheck.sh mix saw talk-q                # groups or single games, reports are kept
tools/mpcheck.sh --list
tools/mpcheck/smooth.py build/mpcheck/out                                      # how evenly each client showed the players
```

| Games | What they play |
|---|---|
| `mix`, `listen`, `full` | each program as server, both as players, protocols 15, 666 and 999, 15 players |
| `maps` | all deathmatch maps, the largest campaign maps in coop, everybody stays connected |
| `rules`, `talk` | teamplay, time and frag limit, restart; say, say_team, tell, name, color, ping, status, pause, kill |
| `leave`, `hang`, `crowd`, `kick`, `ban`, `ask` | leaving and coming back, dying without a goodbye, full servers, what other machines ask |
| `line` | delay, jitter, loss, duplicates, wrong order, three seconds of nothing (`relay.py`) |
| `foes` | damaged messages, garbage, commands a client may not use, floods of data and of commands, seats taken and never used (`hostile.py`) |
| `stranger` | a server that wants to harm its players: it types into their consoles, never ends the signon, sends nonsense (`stranger.py`) |
| `saw` | the chainsaw: who dies, who hears it and where, and that it falls silent |

The two programs are `app/src/mp.blood` and `tools/mpcheck/mpref.c`; the first describes the format of the reports. The games are in
`tools/mpcheck/games.py`. A name that ends in `-q` or `-c` tells which of them is the server.

QuakeSpasm takes everybody with the same address for one player who comes back, so its copy for these games looks at the port too.
Its `slist` needs a real network and is not tested. Tests without sockets and real time: `pkg/host/src/lan_*tests.blood`.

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
- Players of a coop game cannot use `ban`.
- What a server on another machine, or a demo, types into the player's console runs only if nothing of it lasts ([SECURITY.md](../SECURITY.md)). A
  server that wants to bind keys or save settings for its players cannot do it; `developer 1` shows what was left out.
- A player far away may send 100 commands at once and 20 more a second; whoever sends more is thrown out. `spawn` counts once a map,
  `kill` once a moment, and talk is left out for those whose line is full.
- Line breaks in names become blanks.
- The noise of a chainsaw moves with its owner.
