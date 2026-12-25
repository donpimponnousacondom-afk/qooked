#!/usr/bin/env bash
# Builds a program of a release from nothing, SDL3 and the program side by side. Run it as root in the container of release.yml,
# after `tools/ci/debian-11.sh compiler`.
#
#   tools/release/build.sh ENTRY OUT      ENTRY as for `blood build`: qooked.main
#
# Blood compiles its own files first and comes to SDL3 last, for two C files and to link. SDL3 takes longer, for most of that time with
# work that keeps one processor busy. So both start at once, and the calls of the C compiler that name SDL3 wait until all of it is
# there. The commands are the same as one after the other, and so is the program, byte for byte.
# Needs Blood and the Vulkan headers. It deletes an SDL3 that is there already.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
entry=$1 out=$2
clang=$(command -v clang-19)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# Blood finds the compiler by this name, and takes the linker that belongs to it.
cat > "$work/clang-19" <<END
#!/bin/sh
case " \$*" in
  */.deps/sdl3/* | *" @"*)
    until [ -e "$work/ended" ]; do sleep 0.1; done
    [ "\$(cat "$work/ended")" = 0 ] || { echo "build.sh: there is no SDL3" >&2; exit 1; } ;;
esac
exec "$clang" "\$@"
END
chmod +x "$work/clang-19"

rm -rf pkg/plat/.deps/sdl3
sdl3() {
  local code=0 start=$SECONDS
  { tools/ci/debian-11.sh sdl3 && echo "Its packages took $((SECONDS - start)) seconds." && CC=$clang tools/deps/sdl3.sh /var/tmp/sdl3; } \
    > "$work/log" 2>&1 || code=$?
  echo "SDL3 took $((SECONDS - start)) seconds, exit code $code." >> "$work/log"
  echo $code > "$work/code"
  mv "$work/code" "$work/ended"   # it is there with its content or not at all
}
sdl3 &
code=0 start=$SECONDS
PATH=$work:$PATH blood build "$entry" --release -o "$out" || code=$?
wait
cat "$work/log"
echo "Both took $((SECONDS - start)) seconds."
[ $code = 0 ] && [ "$(cat "$work/ended")" = 0 ]
