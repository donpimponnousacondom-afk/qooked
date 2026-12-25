# Releases

How to check a version of Qooked that you downloaded, and how to make a new one. GitHub builds and tries it. A person decides when, and has the last look.

## Check a download

Every [release](https://github.com/donpimponnousacondom-afk/qooked/releases) for Linux comes with a file `SHA256SUMS`. Put it beside the archive. This tells whether the download is complete:

```sh
sha256sum -c --ignore-missing SHA256SUMS
```

GitHub also signs these archives. This tells whether one was made from the code in this repository, by its release workflow and by nobody else:

```sh
gh attestation verify qooked-0.1.0-linux-x86_64.tar.gz --repo donpimponnousacondom-afk/qooked
```

It needs the [GitHub CLI](https://cli.github.com) and an account that is logged in (`gh auth login`). The answer names the tag.

The alphas for Windows are not signed yet. Their checksum stands at the end of the text of the release, and `Get-FileHash NAME.zip` in PowerShell shows the one of your download.

## Versions

The numbers are those of [Semantic Versioning](https://semver.org), seen by a player:

| Example | What changed |
|---|---|
| 0.1.0 to 0.1.1 | faults are gone, everything of yours goes on working |
| 0.1.1 to 0.2.0 | something new. Before 1.0.0 that may break old saved games or settings; the changelog then says so |
| 0.2.0-rc1 | a try before 0.2.0. The release workflow marks its draft as a pre-release |

A tag is the number with a `v` in front: `v0.1.0`.

## Changelog

[CHANGELOG.md](../CHANGELOG.md) is written by hand, for players, along with the change itself. The newest section is on top and says "unreleased" until its day comes. Its text becomes the text of the release, so read it as a player would.

## Make a release

1. Everything is in `main`, and [CI](https://github.com/donpimponnousacondom-afk/qooked/actions) is green.
2. Do what no machine does: play a map on a real computer, with sound. Save, load, change the quality, take a picture. After large changes let the [random player](development.md#tests) run for a night.
3. Make one commit with
   - the number in `pkg/ui/src/screen.blood` (`VERSION`), which the console and `--version` show. It has to be that of the tag, with all three parts: `0.1.0`,
   - the date in the changelog instead of "unreleased". The heading has to look exactly like this: `## [0.1.0] - 2026-12-24`,
   - what is no longer true in the readme and the [roadmap](roadmap.md).
4. Rehearse on the branch, before it goes into `main`: on GitHub open Actions, Release, "Run workflow" and choose the branch, or type `gh workflow run release.yml --ref BRANCH`. It does everything except the signature and the draft. The archives stay with the run for seven days. If the tag then has exactly the same files, [nobody waits for the tests and the trial a second time](#what-has-passed-already).
5. Tag it:

   ```sh
   git tag -a v0.1.0 -m "Qooked 0.1.0"
   git push origin v0.1.0
   ```

6. After about three minutes, or four without a rehearsal, there is a draft under [Releases](https://github.com/donpimponnousacondom-afk/qooked/releases) that only the maintainers see. Read its text, download an archive, start it. Then press "Publish release".
7. Begin the next section of the changelog.

## What the workflow does

`.github/workflows/release.yml` starts with a tag that begins with `v`. Each step waits for the ones it needs, and any fault ends it.

| Step | What happens |
|---|---|
| Tests | all that CI does on every push: types, tests, the comparison with the C program, network games with it, real keys in a window, pictures |
| Build | first compares three numbers: tag, `VERSION` and the changelog, which must have a date for it. Then compiles SDL3 and the game from nothing on Debian 11, for any 64-bit PC. A program built there starts on every Linux since 2020 (glibc 2.31). A script checks that it needs nothing but the C library, and that no path of the building machine is in it. The program without a window that tries the archives is built beside it in the same way |
| Shaders, skies | compiles the shaders, fetches four photographed skies and compares their checksums, and looks for an earlier rehearsal |
| Pack | fetches LibreQuake and compares its checksum, collects the licences, and makes two archives, one with LibreQuake and one without. The same files give the same archives, byte for byte: everything in them has the date of the version in the changelog |
| Play in a window | on a bare Ubuntu 24.04, drawn by the CPU, and keeps a picture of it. It takes longest, so it does not wait until everything is compressed: it plays from the tar inside the archive, and a run in which the two differ fails |
| Try | unpacks both archives on a bare Ubuntu, 24.04 and 22.04. Fetches the data as a player would, adds the menu entry, plays three demos, runs a server |
| Draft | only for a tag, and only if everything has passed: signs the archives and puts them with `SHA256SUMS` and the text into a draft |

Nothing that was compiled earlier gets into an archive; only the tests take SDL3 from a cache. Every download has its checksum in the script that fetches it, `apt` checks its packages itself, and the actions of others are named by commit, not by tag.

### What has passed already

A tag usually has exactly the files of the branch that was merged before it, and all of them have been tested there. So the workflows ask GitHub whether that is so, and leave out what would only be repeated:

| What is left out | When |
|---|---|
| the tests, for a tag or a rehearsal | CI has passed with the same files |
| the trial of the archives for Linux, for a tag | a rehearsal has passed with the same files **and** made archives with the same checksums |
| building and trying the zip for Windows, when it is published | `windows.yml` has passed with the same files in the last 14 days, and its zip has all skies. That zip is published |

"The same files" means that git has the same checksum for all files together, the workflows among them. `tools/ci/proven.sh` looks for the run and believes only what GitHub says about it: it belongs to this repository and to no fork, its commit has these files, and every job has passed. One changed letter, a job that failed or a question without an answer, and everything runs as if there had been no rehearsal. The archives for Linux are always built from nothing and signed in the run of the tag.

So the shortest way is: let CI, the rehearsal and `windows.yml` pass on the last commit of an up-to-date branch, merge it, and tag the merge.

All of this is for Linux on x86-64. Windows is on the [roadmap](roadmap.md), but it already gets the alphas.

## Alphas

An alpha is a version for testers. It has a number like `0.3.0-alpha.7`. For Linux it is made like every other version: number, changelog and tag as above. We publish it as the latest release, not as a pre-release: the front page of the repository shows only the latest one, and players took an old version from there.

The zip for Windows comes from a workflow of its own, `.github/workflows/windows.yml`. It takes about three and a half minutes:

| Step | What happens |
|---|---|
| Build, Shaders, Pack | builds the game on Windows, compiles the shaders and fetches LibreQuake on Linux, and makes the zip that players get. Meanwhile another computer builds the player without a window for the trials |
| Test | the tests of all packages on Windows, on three computers, except `pkg/gpu` and `pkg/render`, which need a graphics driver and the validation layer |
| Try | `tools/release/windows/try.ps1` unpacks the zip and plays with real keys, on a software driver for Vulkan. Each part has a computer of its own. `play`, `title`, `mode`, `window`, `errors` and `measure` start one program at a time. `net` starts two: one lets others join from its menu, the other finds that game and joins it. `join` does the same with a server, and ends with a player who signs out of Windows. `server` does with `-dedicated` what people do: types into its console window and marks text there, leads text and commands into and out of files, starts a second server, lets players come and be killed, and ends it in every way from Ctrl+C to signing out. It also measures the pace of the server, and looks whom a search asks |
| Publish | only if you ask for it. Then a first job looks for [a run that has passed with the same files](#what-has-passed-already), and if there is one, its zip is published after half a minute, or as soon as the draft is there |

What only Linux checks: `pkg/gpu` and `pkg/render`, nine games and every map against the C program, network games with it, the demos and the whole campaign of LibreQuake, and `tools/play-check.sh`.

1. Put the number into `VERSION` in that file, and what is new into `tools/release/windows/NOTES.md`: it becomes the text of the release. If the number is forgotten, publishing stops: the zip goes only to a tag with exactly the same files.
2. Rehearse on the last commit of the branch: `gh workflow run windows.yml --ref BRANCH`, or push it to `project/windows`. Nothing is published. Look at the pictures of the trials: if the tag gets the same files, this is the zip that players get.
3. Bring it into `main` and push the tag as above. That makes the draft with the archives for Linux.
4. At once ask for the zip of the same tag, beside the archives: `gh workflow run windows.yml --ref v0.3.0-alpha.7 -f publish=true`. It takes the zip of the rehearsal, or builds and tries one if no run has passed with these files. Then it waits for the draft, adds the zip and replaces the text, which names the commit that the zip was built from.
5. Read the text, download everything, compare the checksums, and publish the draft as the latest release: `gh release edit v0.3.0-alpha.7 --draft=false --prerelease=false --latest`.

An alpha for Windows alone needs no tag, only a new number in `VERSION`. Push a commit whose message holds `[publish]` to `project/windows`, and the zip becomes a pre-release of its own, with a new tag. It is a draft until zip and checksum are in it. If the run fails in between, repeat it and it goes on with that draft. If you give the number up instead, delete the draft: `gh release delete v0.3.0-alpha.7 --yes`.

## When something goes wrong

- **A step fails.** If only a download or a machine of GitHub's failed, repeat that step: "Re-run failed jobs" on the page of the run, or `gh run rerun RUN --failed` with the number of the run. The steps that waited for it follow. The steps that fill a release may run as often as you like: what is there stays, and what is missing is added. If the fault is ours, take the tag back, for nothing is published yet: `git push --delete origin v0.1.0`, then `git tag -d v0.1.0`. If the draft is there already, delete it too: `gh release delete v0.1.0 --yes`. Repair `main` and tag again.
- **A fault shows after the release.** A published archive never changes, not even for a small thing, and the workflows refuse to replace one. Release the next number, and add a sentence to the text of the old one.
- **It is a security hole.** Follow [SECURITY.md](../SECURITY.md): prepare the new version in private, publish it, then the advisory.

## Newer versions of what we build with

They stay as they are until a person changes them, each in a commit of its own that says why.

| What | Where |
|---|---|
| Blood | `toolchain` in `workspace.blood`, and the checksum in `tools/ci/blood.sh`. On Windows its own installer compares the checksum. The skill in `.claude/skills/blood` has to be the one of the same version |
| SDL3 | `tools/deps/sdl3.sh`, and for Windows `tools/release/windows/tools.sh` and `pack.sh` |
| the software driver and the Vulkan loader for the trials on Windows | `tools/release/windows/try.ps1` |
| shader compiler, Vulkan headers, validation layer | `tools/deps/vulkan.sh` |
| the QuakeC compiler FTEQCC | `tools/deps/qcc.sh`. Compile `progs.dat` again in the same commit |
| LibreQuake | `tools/get-data.sh`: version, checksums and the list of its files. Its maps are what the tests play, so expect new expected values |
| GitHub's actions | Dependabot opens a pull request once a week |
