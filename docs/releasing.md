# Releases

How to check a version of Qooked that you downloaded, and how to make a new one. A script builds and tries it on a computer of ours. A person decides when, and has the last look. GitHub only keeps the files.

## Check a download

Every [release](https://github.com/donpimponnousacondom-afk/qooked/releases) comes with a file `SHA256SUMS`. Put it beside the archive. This tells whether the download is complete:

```sh
sha256sum -c --ignore-missing SHA256SUMS
```

On Windows `Get-FileHash NAME.zip` in PowerShell shows the checksum of your download; compare it with the one in the file.

The files are not signed. (Up to 0.3.0 alpha 10 GitHub built those for Linux and signed a record of it.) But the same source gives the same archives, byte for byte. So whoever wants to know that a file was made from the source here, and from nothing else, makes it again and compares the checksums. For the zip that holds only with the same versions of clang, LLD and mingw-w64: ours are those of Debian 13.

```sh
git clone --branch v0.3.0-alpha.12 https://github.com/donpimponnousacondom-afk/qooked && cd qooked
tools/deps/all.sh release
tools/release/make.sh 0.3.0-alpha.12 out/release text      # makes the archives and leaves out the trials
cat build/release/archives/SHA256SUMS
```

[Development](development.md#set-up-a-computer) says what your computer needs for that, and the script names what is missing.

## Versions

The numbers are those of [Semantic Versioning](https://semver.org), seen by a player:

| Example | What changed |
|---|---|
| 0.1.0 to 0.1.1 | faults are gone, everything of yours goes on working |
| 0.1.1 to 0.2.0 | something new. Before 1.0.0 that may break old saved games or settings; the changelog then says so |
| 0.3.0-alpha.12 | a version for testers on the way to 0.3.0 |

A tag is the number with a `v` in front: `v0.1.0`.

We publish an alpha as the latest release, not as a pre-release: the front page of the repository shows only the latest one, and players took an old version from there.

## Changelog

[CHANGELOG.md](../CHANGELOG.md) is written by hand, for players, along with the change itself. The newest section is on top and says "unreleased" until its day comes. Its text goes into the text of the release, so read it as a player would.

The rest of that text is `tools/release/windows/NOTES.md`, for Windows and Linux: which file to take, how to start, what was checked. Read it before every release, for some of it gets old. `REHEARSAL=1 tools/release/notes.sh VERSION` prints both together.

## Make a release

1. Everything is in `main`, and [`tools/check.sh`](development.md#everything-before-a-merge) is green there.
2. Do what no machine does: play a map on a real computer, with sound. Save, load, change the quality, take a picture. After large changes let the [random player](development.md#tests) run for a night.
3. Make one commit with
   - the number in `pkg/ui/src/screen.blood` (`VERSION`), which the console and `--version` show, with all its parts: `0.3.0-alpha.12`,
   - the date in the changelog instead of "unreleased". The heading has to look exactly like this: `## [0.1.0] - 2026-12-24`,
   - what is no longer true in the readme, the [roadmap](roadmap.md) and `NOTES.md`.
4. Make the archives:

   ```sh
   tools/release/make.sh 0.3.0-alpha.12 out/release
   ```

   It takes five to ten minutes and ends with an error if anything is wrong. Before the changelog has its date, `REHEARSAL=1` in front of it does the same.
5. Look at the pictures in `out/release/trial`. Take the zip to a computer with Windows if you have one, unpack it and play.
6. Tag the commit that the archives were made from. If they were made on another computer, `git rev-parse HEAD^{tree}` has to say the same as the part `source` there: that is the checksum of all files together.

   ```sh
   git tag -a v0.3.0-alpha.12 -m "Qooked 0.3.0-alpha.12"
   git push origin v0.3.0-alpha.12
   ```

7. Make a draft with them, read it on the page of the [releases](https://github.com/donpimponnousacondom-afk/qooked/releases), download one file and compare its checksum, and publish it as the latest release:

   ```sh
   cd out/release
   gh release create v0.3.0-alpha.12 --verify-tag --draft --title "Qooked 0.3.0 alpha 12" --notes-file NOTES.md ./*.tar.gz ./*.zip SHA256SUMS
   gh release edit v0.3.0-alpha.12 --draft=false --latest
   ```

8. Begin the next section of the changelog.

## What the script does

`tools/release/make.sh` first compares three numbers: the one that you gave, `VERSION`, and the changelog, which must have a date for it. It also wants everything to be committed. Then `tools/check.sh` runs these parts side by side, one line for each, and any fault ends in no release:

| Part | What happens |
|---|---|
| `source` | copies the source as it is committed, twice. Nothing that was compiled before is in these copies |
| `build-linux` | compiles SDL3 and the game on Debian 11, for any 64-bit PC. A program built there starts on every Linux since 2020 (glibc 2.31). A script checks that it needs nothing but the C library, and that no path of the building computer is in it |
| `build-windows` | compiles the game [for Windows](development.md#the-version-for-windows), and checks that it needs only what is part of Windows 11, besides SDL3 |
| `shaders`, `data` | compiles the shaders, and unpacks LibreQuake from its archive |
| `pack-linux`, `pack-windows` | collects the licences and makes the archives: two for Linux, one with LibreQuake and one without, and the zip for Windows. Everything in them has the date of the version |
| `text` | `SHA256SUMS` and `NOTES.md` |
| `try-debian-11` | unpacks the archive on a bare Debian 11, plays three demos and runs a server |
| `try-ubuntu-24.04` | the same with the archive without data, on Ubuntu 24.04: does it say what is missing, and does `get-data.sh` bring it? |
| `try-window` | plays in a window there, drawn by the processor, and keeps a picture |
| `try-windows-...` | the parts of `tools/windows/try.sh` play from the zip with Wine: the first and the second start, the title, ULTRAQOOKED from the menu, two games that find each other, a server with commands, `measure.bat`, and the messages when something is missing. Then it looks whether anything is left behind outside of the folder |
| `try-folder-linux`, `try-folder-windows` | play whole sessions as somebody who had an older version, while `strace` notes every file. Whatever the game, a server or a script writes outside of its own folder is a fault: `tools/release/own-folder.sh`, `tools/windows/own-folder.sh` |

The other systems are folders with the files of Debian and Ubuntu, in `.deps/systems`. `tools/release/system.sh` gets them from Docker's public registry and starts commands in them, without Docker and without anybody being root. They see nothing of the computer but one folder, and have no network. So whatever an archive needs and does not say shows there.

Every download has its checksum in the script that fetches it, and `apt` checks its packages itself. `tools/deps/all.sh release` fetches everything beforehand; after that a release needs no network.

### What nobody has tried then

Wine is not Windows. It does not show whether Windows itself starts the program, what a double click in the Explorer does differently, how windows behave there while somebody drags them, what the firewall asks, and how a real graphics driver takes the shaders. The top of `tools/windows/try.sh` has the list. `tools/release/windows/try.ps1` does these trials on a real computer with Windows; whoever has one can run it by hand:

```powershell
tools\release\windows\try.ps1 -Part play -Zip qooked-v0.3.0-alpha.12-windows-x64.zip -Out pictures
```

## When something goes wrong

- **A part fails.** Its log is in `out/release/trial`, and its end on the screen. The programs and archives as far as they were made are in `build/release`. `out/release` gets no archives.
- **The upload breaks off.** `GH_REPO=donpimponnousacondom-afk/qooked tools/release/upload.sh v0.3.0-alpha.12 FILE...` adds what is missing to the draft, as often as you like. What is there already stays, and in a public release it refuses to replace anything.
- **The fault shows only in the draft.** Nothing is published yet: `gh release delete v0.3.0-alpha.12 --yes`, take the tag back with `git push --delete origin v0.3.0-alpha.12` and `git tag -d v0.3.0-alpha.12`, repair `main` and begin again.
- **A fault shows after the release.** A published archive never changes, not even for a small thing. Release the next number, and add a sentence to the text of the old one.
- **It is a security hole.** Follow [SECURITY.md](../SECURITY.md): prepare the new version in private, publish it, then the advisory.

## Newer versions of what we build with

They stay as they are until a person changes them, each in a commit of its own that says why.

| What | Where |
|---|---|
| Blood | `toolchain` in `workspace.blood`. Its own installer compares the checksum. The skill in `.claude/skills/blood` has to be the one of the same version |
| SDL3 | `tools/deps/sdl3.sh`, and for Windows `tools/deps/sdl3-windows.sh` |
| shader compiler, Vulkan headers, validation layer | `tools/deps/vulkan.sh` |
| the QuakeC compiler FTEQCC | `tools/deps/qcc.sh`. Compile `progs.dat` again in the same commit |
| LibreQuake | `tools/get-data.sh`: version, checksums and the list of its files. Its maps are what the tests play, so expect new expected values |
| the systems for building and trying | the images in `tools/release/system.sh`, their packages in `tools/release/systems` |
| ShellCheck | `tools/ci/lint.sh` |
| mingw-w64 and Wine | those of your computer. `tools/release/windows/mingw-w64.txt` has to be the notice of the same version. Another version gives another zip |
