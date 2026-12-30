# shellcheck shell=bash
# The parts of tools/release/make.sh, which has tools/check.sh run them. tools/ci/parts.sh explains how this file is read. From make.sh come
#
#   $VERSION    of the release
#   $ARCHIVES   the folder for what players get
#   $MADE       scratch files, on the disk, until the end
#
# Everything is made from two copies of the source, so that nothing gets in that was compiled before: $MADE/linux/source and
# $MADE/windows/source. Of this computer a system sees only $MADE/linux, and a trial only its own folder, see system.sh.
# shellcheck source=tools/ci/things.sh
. tools/ci/things.sh

part source 5 "" "blood git vulkan-tools SDL3-source SDL3-for-Windows skies" "copies of the source, and of what it is built with"
do_source() {
  local to blood tree=("git" "--git-dir" "$MADE/git" "--work-tree")
  mkdir -p "$MADE"/{source,windows,linux/downloads}
  git init -q --bare "$MADE/git"
  # Where git is, exactly what is committed. Elsewhere everything but what git would ignore.
  if git rev-parse --git-dir > /dev/null 2>&1; then git archive HEAD | tar -xf - -C "$MADE/source"
  else "${tree[@]}" . ls-files -z --others --exclude-standard | tar --null -T - -cf - | tar -xf - -C "$MADE/source"; fi
  # The checksum that git gives to all these files together. So whoever tags a commit can see whether the archives were made from it.
  "${tree[@]}" "$MADE/source" add -A -f
  echo "note: the files of $("${tree[@]}" "$MADE/source" write-tree), as \`git rev-parse HEAD^{tree}\` calls them"
  blood=$(dirname "$(readlink -f "$(command -v blood)")")
  grep -qF "toolchain: \"$("$blood/blood" --version | cut -d' ' -f2)\"" workspace.blood || { echo "This Blood is not the one that workspace.blood names."; exit 1; }
  cp -R "$blood" "$MADE/linux/blood"
  cp "$(tools/deps/sdl3.sh --source)" "$MADE/linux/downloads/"
  for to in linux windows; do
    cp -R "$MADE/source" "$MADE/$to/source"
    mkdir -p "$MADE/$to/source/pkg/gpu/.deps/vulkan" "$MADE/$to/source/assets/qooked/gfx/env"
    cp -R pkg/gpu/.deps/vulkan/{include,bin} "$MADE/$to/source/pkg/gpu/.deps/vulkan/"
    cp assets/qooked/gfx/env/*.hdr "$MADE/$to/source/assets/qooked/gfx/env/"
  done
  mkdir -p "$MADE/windows/source/pkg/plat/.deps/sdl3"
  cp -R pkg/plat/.deps/sdl3/{include,windows-x64} "$MADE/windows/source/pkg/plat/.deps/sdl3/"
}

part shaders 15 "source" "" "all shaders, compiled anew"
do_shaders() {
  "$MADE/linux/source/tools/shaders.sh"
  cp -R "$MADE/linux/source/assets/qooked/shaders" "$MADE/windows/source/assets/qooked/"
}

part data 5 "" "LibreQuake-archive unzip" "LibreQuake, unpacked from its archive"
do_data() { ZIP=$(tools/deps/librequake.sh) tools/get-data.sh "$MADE/librequake"; }

part build-linux 100 "source" "system:debian-11-build unshare ip hostname" "SDL3 and the programs for Linux, built on Debian 11, and what they need from a computer"
part build-windows 30 "source" "clang ld.lld mingw-w64 gcc-for-mingw objdump" "the program for Windows, and what it needs from a computer"
do_build() { # SYSTEM
  case $1 in
    linux)
      tools/release/system.sh run debian-11-build "$MADE/linux" env PATH=/work/blood:/usr/bin:/bin DOWNLOADS=/work/downloads \
        source/tools/release/build.sh programs ;;
    windows)
      cd "$MADE/windows/source"
      BLOOD_QUERY_V2_COLD=1 tools/windows/build.sh qooked.main ../programs/qooked.exe
      tools/ci/check-windows-binary.sh ../programs/qooked.exe ../programs/SDL3.dll ;;
  esac
}

part pack-linux 40 "build-linux shaders data" "" "both archives for Linux"
part pack-windows 40 "build-windows shaders data" "zip unzip" "the zip for Windows"
do_pack() { # SYSTEM
  export BLOOD=$MADE/linux/blood DOWNLOADS=$MADE/linux/downloads
  case $1 in
    linux) "$MADE/linux/source/tools/release/package.sh" "$VERSION" "$MADE/linux/programs/qooked" "$ARCHIVES" "$MADE/librequake/id1" ;;
    windows) "$MADE/windows/source/tools/release/windows/pack.sh" "$VERSION" "$MADE"/windows/programs/{qooked.exe,SDL3.dll} "$MADE/librequake/id1" "$ARCHIVES" ;;
  esac
}

part text 2 "pack-linux pack-windows" "" "SHA256SUMS and the text of the release"
do_text() {
  (cd "$ARCHIVES" && sha256sum -- *.tar.gz *.zip | tee SHA256SUMS)
  "$MADE/linux/source/tools/release/notes.sh" "$VERSION" > "$ARCHIVES/NOTES.md"
}

# The trials ----------------------------------------------------------------------------------

part try-debian-11 20 "pack-linux" "system:debian-11 unshare ip hostname" "the archive with LibreQuake on a bare Debian 11, the oldest system: demos and a server"
part try-ubuntu-24.04 20 "pack-linux" "system:ubuntu-24.04 LibreQuake-archive unshare ip hostname" "the archive without data on Ubuntu 24.04: its words, get-data.sh, demos, a server"
part try-window 90 "pack-linux" "system:ubuntu-24.04 unshare ip hostname" "the archive with LibreQuake in a window on Ubuntu 24.04"
for k in $(tools/windows/try.sh --list); do
  part "try-windows-$k" 80 "pack-windows" "wine wineserver Xvfb openbox xdotool import unzip python3 lavapipe libvulkan.so.1" "the zip for Windows with Wine: the part \"$k\" of tools/windows/try.sh"
done
# Whoever deletes the folder of the game has removed everything. strace sees every file that the game, a server or a script writes.
part try-folder-linux 330 "pack-linux" "strace Xvfb xdotool xwininfo python3 LibreQuake-archive lavapipe libvulkan.so.1" "the archives for Linux write only into their own folder, see tools/release/own-folder.sh"
part try-folder-windows 260 "pack-windows" "wine wineserver strace Xvfb xdotool xwininfo unzip python3 lavapipe libvulkan.so.1" "and so does the zip for Windows, see tools/windows/own-folder.sh"
do_try() { # WHERE
  local folder=$MADE/try-$1 all=qooked-$VERSION-linux-x86_64-librequake.tar.gz alone=qooked-$VERSION-linux-x86_64.tar.gz
  mkdir "$folder"
  case $1 in
    debian-11)
      ln "$ARCHIVES/$all" "$MADE/linux/programs/headless" "$folder/"
      cp tools/release/try-bare.sh "$folder/"
      tools/release/system.sh run debian-11 "$folder" ./try-bare.sh "$VERSION" "$all" ;;
    ubuntu-24.04)
      ln "$ARCHIVES/$alone" "$MADE/linux/programs/headless" "$folder/"
      cp tools/release/try-bare.sh "$folder/"
      cp "$(tools/deps/librequake.sh)" "$folder/librequake.zip"
      tools/release/system.sh run ubuntu-24.04 "$folder" ./try-bare.sh "$VERSION" "$alone" ;;
    window)
      mkdir "$folder/game"
      tar -xzf "$ARCHIVES/$all" -C "$folder/game" --strip-components=1
      cp tools/release/try.sh "$folder/"
      tools/release/system.sh run ubuntu-24.04 "$folder" env LOAD=600 PLAY=20 ./try.sh game pictures || { cp "$folder"/pictures/* "$here/"; exit 1; }
      cp "$folder"/pictures/* "$here/" ;;
    windows-*) tools/windows/try.sh "$ARCHIVES/qooked-v$VERSION-windows-x64.zip" "$here" "${1#windows-}" ;;
    folder-linux)
      draws
      mkdir "$folder"/{all,alone}
      tar -xzf "$ARCHIVES/$all" -C "$folder/all" --strip-components=1
      tar -xzf "$ARCHIVES/$alone" -C "$folder/alone" --strip-components=1
      tools/release/own-folder.sh "$folder/all" "$here"
      ZIP=$(tools/deps/librequake.sh) tools/release/own-folder.sh "$folder/alone" "$here" data ;;
    folder-windows)
      draws
      unzip -q "$ARCHIVES/qooked-v$VERSION-windows-x64.zip" -d "$folder"
      tools/windows/own-folder.sh "$folder/qooked-v$VERSION-windows-x64" "$here" ;;
  esac
}
