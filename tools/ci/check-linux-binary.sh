#!/usr/bin/env bash
# Says what a Linux program needs from the computer it starts on, and fails if that is more than a player can be expected to have.
#
#   tools/ci/check-linux-binary.sh PROGRAM [GLIBC]     newest glibc it may need, by default 2.31
#
#   NO_AVX=1   also fail if it holds a single AVX instruction, for builds with BLOOD_CPU=x86-64
set -euo pipefail
file=$1 max=${2:-2.31} bad=0
fail() { echo "FAIL  $*"; bad=1; }
newest() { printf '%s\n' "$@" | sort -V | sed -n '$p'; }

# readelf and not objdump -T: GLIBC_ABI_DT_RELR, which means glibc 2.36, belongs to no symbol, so objdump does not show it.
versions=$(readelf -VW "$file" | grep -oE 'GLIBC_[A-Z0-9_.]+' | sort -Vu || true)
glibc=$(sed -nE 's/^GLIBC_([0-9.]+)$/\1/p' <<< "$versions" | sort -V | sed -n '$p')
if grep -q DT_RELR <<< "$versions"; then glibc=$(newest "${glibc:-0}" 2.36); fi
dynamic=$(readelf -dW "$file")
needed=$(sed -nE 's/.*\(NEEDED\).*\[(.*)\].*/\1/p' <<< "$dynamic" | xargs)
runpath=$(sed -nE 's/.*\((RUNPATH|RPATH)\).*\[(.*)\].*/\2/p' <<< "$dynamic")
# All of them have names that begin with v, also those that touch only the lower half of a register.
avx=$(objdump -d --no-show-raw-insn "$file" | grep -cE '^ *[0-9a-f]+:[[:space:]]+v[a-z]' || true)
echo "$(basename "$file"): $(stat -c %s "$file") bytes, glibc ${glibc:-none}, needs ${needed:-nothing}, AVX instructions $avx"

[ "$(newest "$max" "${glibc:-0}")" = "$max" ] || fail "it needs glibc $glibc, the limit is $max"
for lib in $needed; do
  case $lib in
    libc.so.6 | libm.so.6 | libdl.so.2 | libpthread.so.0 | librt.so.1 | ld-linux-x86-64.so.2) ;;
    *) fail "it needs $lib, which a player may not have" ;;
  esac
done
[ -z "$runpath" ] || fail "it looks for libraries in $runpath"
grep -q 'FLAGS_1.*PIE' <<< "$dynamic" || fail "it is not position independent (PIE)"
grep -q 'FLAGS_1.*NOW' <<< "$dynamic" || fail "its calls are not bound at the start (BIND_NOW)"
segments=$(readelf -lW "$file")
grep -q 'GNU_STACK.* RW ' <<< "$segments" || fail "its stack is executable"
if [ -n "${NO_AVX:-}" ] && [ "$avx" -gt 0 ]; then fail "it holds $avx AVX instructions"; fi
# Only whole paths. ~/.steam/root/steamapps is a place where the game looks for Quake. /work is the folder of a system, see system.sh.
paths=$(LC_ALL=C grep -aoE '(^|[^A-Za-z0-9_./-])/(home|root|Users|work)/[A-Za-z0-9_.-]+' "$file" | sed 's|^[^/]||' | grep -vx /root/steamapps | sort -u | sed -n 1,5p | xargs || true)
[ -z "$paths" ] || fail "it names folders of the computer that built it: $paths"
[ "$bad" = 0 ]
