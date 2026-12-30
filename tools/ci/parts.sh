# shellcheck shell=bash
# The parts of tools/check.sh, which reads this file. One line for each part says what it needs, and a function does it: do_types the part
# `types`, and do_test with the word `base` the part `test-base`. In a function $here is the folder for what the part keeps, for example
# pictures. A line "note: ..." in its output stands in the table, also when all was good.
#
# The names of the tests, of the plays with keys and of the network games come from the scripts that run them. So nothing that is added there
# can be forgotten here.

# shellcheck source=tools/ci/things.sh
. tools/ci/things.sh

# The code ------------------------------------------------------------------------------------

part types 5 "" "blood" "types and ownership of all Blood code"
do_types() { blood_apart; blood check; }

part hints 10 "" "blood" "what Blood's linter says, only for information"
do_hints() {
  local code=0
  blood_apart
  # It has opinions that a port of C does not always share, such as "do not drop a failure" where Quake does just that.
  blood lint > "$here/lint.txt" 2>&1 || code=$?
  grep -oE '(advice|warning|error) lint\[[a-z_]+\]' "$here/lint.txt" | sort | uniq -c | sort -rn
  [ $code -le 1 ] || { tail -20 "$here/lint.txt"; exit 1; }
  echo "note: $(grep -cE '(advice|warning|error) lint\[' "$here/lint.txt") hints, see ${here#"$PWD"/}/lint.txt"
}

part scripts 10 "" "shellcheck" "the shell scripts, those for a release, and this check itself with parts that go wrong on purpose"
do_scripts() {
  tools/ci/lint.sh
  scratch
  tools/ci/check-tests.sh "$here/work/check"
  tools/release/release-tests.sh "$here/work/release"
}

part shaders 15 "" "vulkan-tools" "the shaders compile and are valid, and those of the tests in the repository belong to their sources"
do_shaders() {
  tools/shaders.sh
  scratch
  tools/shaders.sh -f pkg/gpu/test "$here/work/test"
  diff -r -x '*.glsl' -x '*.comp' -x '*.vert' -x '*.frag' "$here/work/test" pkg/gpu/test ||
    { echo "Run tools/shaders.sh -f pkg/gpu/test pkg/gpu/test and commit what it changes."; exit 1; }
}

part c 10 "" "gcc clang SDL3 vulkan-tools" "the C code compiles without a single warning"
do_c() { tools/ci/c-warnings.sh; }

part quakec 5 "" "FTEQCC" "the game code in the repository, progs.dat, is what qc/ gives"
do_quakec() {
  scratch
  tools/assets/build_progs.sh "$here/work/progs.dat"
  cmp "$here/work/progs.dat" assets/qooked/progs.dat || { echo "Run tools/assets/build_progs.sh and commit progs.dat together with qc/."; exit 1; }
}

# The tests -----------------------------------------------------------------------------------

while IFS=: read -r group packages; do
  # Those that draw.
  case $group in
    rest | scenes | vulkan) part "test-$group" 100 "shaders" "blood SDL3 LibreQuake vulkan-tools lavapipe libvulkan.so.1" "tests:$packages" ;;
    *) part "test-$group" 60 "" "blood SDL3 LibreQuake vulkan-tools" "tests:$packages" ;;
  esac
done < <(tools/ci/tests.sh --list)
do_test() { blood_apart; draws; tools/ci/tests.sh "$1"; } # GROUP

# The programs --------------------------------------------------------------------------------

part build-game 30 "" "blood SDL3 vulkan-tools" "the game, as players get it, into build/qooked"
part build-headless 30 "" "blood SDL3 vulkan-tools" "the game without a window, into build/headless"
part build-soak 30 "" "blood SDL3 vulkan-tools" "the player for the campaign, into build/soak"
part build-film 30 "" "blood SDL3 vulkan-tools" "the program that draws a game into files, into build/film"
part build-mp 30 "" "blood SDL3 vulkan-tools gcc QuakeSpasm GL/gl.h" "the players for network games, Qooked's and QuakeSpasm's, into build/mpcheck"
do_build() { # PROGRAM
  blood_apart
  case $1 in
    game) blood build qooked.main --release -o build/qooked ;;
    mp) blood build qooked.mp.main --release -o build/mpcheck/mp; tools/mpcheck/build.sh ;;
    *) blood build "qooked.$1.main" --release -o "build/$1" ;;
  esac
}

part linux 5 "build-game" "readelf objdump" "what the game for Linux needs from a computer"
do_linux() { tools/ci/check-linux-binary.sh build/qooked "$(getconf GNU_LIBC_VERSION | cut -d' ' -f2)"; }

part windows 30 "" "blood SDL3-for-Windows vulkan-tools clang ld.lld mingw-w64 gcc-for-mingw objdump" "the game for Windows, into build/windows, and what it needs from a computer"
do_windows() {
  blood_apart
  tools/windows/build.sh qooked.main build/windows/qooked.exe
  tools/ci/check-windows-binary.sh build/windows/qooked.exe build/windows/SDL3.dll
}

# Whole games ---------------------------------------------------------------------------------

part parity 30 "build-headless" "python3 LibreQuake" "nine games and every map go as in the C program, frame by frame"
do_parity() { tools/parity/check.py build/headless -basedir "$(librequake)"; }

part demos 20 "build-headless" "LibreQuake" "LibreQuake's three demos, to their end"
do_demos() { for d in demo1 demo2 demo3; do build/headless -basedir "$(librequake)" --demo $d --frames 100000 --quiet; done; }

part campaign 60 "build-soak" "LibreQuake" "the whole campaign, from the first hall to the end"
do_campaign() { build/soak --campaign --basedir "$(librequake)"; }

# They run in real time and need little of the processor, so each half plays eight games at once.
for k in 1 2; do part "network-$k" 170 "build-mp" "python3 LibreQuake" "network games between Qooked and QuakeSpasm, half $k of 2"; done
do_network() { # HALF
  DATA=$(librequake) MP=$PWD/build/mpcheck/mp MPREF=$PWD/build/mpcheck/mpref PART=$1/2 tools/ci/network.sh "$here"
}

for k in $(tools/play-check.sh --list); do
  part "keys-$k" 90 "build-game shaders" "Xvfb xdotool openbox ffmpeg python3 LibreQuake vulkan-tools lavapipe libvulkan.so.1" "real keys in a window: the part \"$k\" of tools/play-check.sh"
done
do_keys() { # PART
  local code=0
  draws
  QOOKED_DATA=$(librequake) VK_LAYER_PATH=${VK_LAYER_PATH:-$PWD/pkg/gpu/.deps/vulkan/layer} tools/play-check.sh "$here" "$1" || code=$?
  rm -f "$here"/*/{sound.raw,keys}   # the sound is large and was listened to, and a pipe is nothing to keep
  return $code
}

for k in $(tools/windows/try.sh --list); do
  part "wine-$k" 70 "windows shaders" "wine wineserver Xvfb xdotool openbox import python3 LibreQuake SDL3-source lavapipe libvulkan.so.1" "the game for Windows, played with Wine: the part \"$k\" of tools/windows/try.sh"
done
do_wine() { # PART
  draws
  scratch
  # The folder that players get in the zip.
  UNPACKED=1 tools/release/windows/pack.sh 0 build/windows/{qooked.exe,SDL3.dll} "$(librequake)/id1" "$here/work"
  tools/windows/try.sh "$here/work/qooked-v0-windows-x64" "$here" "$1"
}

part draw 60 "build-film shaders" "LibreQuake vulkan-tools lavapipe libvulkan.so.1" "pictures drawn by the processor, without a word from Vulkan's validation layer"
do_draw() {
  draws
  export VK_LAYER_PATH=${VK_LAYER_PATH:-$PWD/pkg/gpu/.deps/vulkan/layer}
  # Any message of the layer ends it with an error, and so does a layer that is not there.
  draw() { build/film -basedir "$(librequake)" --size 480x270 --warm 8 --validate --speeds --out "$here/$1" "${@:2}"; }
  draw demo --demo demo1 --from 400 --to 401
  draw start --map start --from 40 --to 41
  draw light-maps --map start --from 40 --to 41 --set "r_quality 0"
}

# The songs -----------------------------------------------------------------------------------

# Only the finished songs belong to the game, so this is for changes in tools/music and assets/qooked/music. Its packages come from crates.io.
part music 200 "" "cargo ffmpeg" "the program that writes the songs of ULTRAQOOKED, and the songs" "by-name online"
do_music() {
  local target=$PWD/build/music
  cd tools/music
  cargo fmt --check
  cargo clippy --release --all-targets --locked --target-dir "$target" -- -D warnings
  cargo test --release --locked --target-dir "$target"
  # Every note is in its key, every loop has whole bars.
  cargo run --release --locked --target-dir "$target" -- check
}
