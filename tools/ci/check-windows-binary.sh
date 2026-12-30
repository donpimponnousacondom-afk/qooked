#!/usr/bin/env bash
# Says what a Windows program needs from the computer it starts on, and fails if that is more than Windows 11 comes with.
#
#   tools/ci/check-windows-binary.sh PROGRAM [DLL...]     the DLLs are those that lie beside the program; they are looked at too
set -euo pipefail
bad=0
fail() { echo "FAIL  $*"; bad=1; }
beside=' '
for f in "${@:2}"; do beside+="$(basename "$f" | tr '[:upper:]' '[:lower:]') "; done
for f; do
  about=$(objdump -p "$f")
  needed=$(sed -nE 's/^[[:space:]]*DLL Name: (.*)$/\1/p' <<< "$about" | tr '[:upper:]' '[:lower:]' | sort -u | xargs)
  echo "$(basename "$f"): $(stat -c %s "$f") bytes, needs $needed"
  [ -n "$needed" ] || fail "that is no program for Windows"
  for dll in $needed; do
    case $dll in
      # Parts of every Windows 11. api-ms-win-crt-* is its C library.
      api-ms-win-*.dll | kernel32.dll | user32.dll | gdi32.dll | advapi32.dll | shell32.dll | ole32.dll | oleaut32.dll | imm32.dll | version.dll | winmm.dll | \
        setupapi.dll | ws2_32.dll | bcrypt.dll) ;;
      *) [[ $beside == *" $dll "* ]] || fail "$(basename "$f") needs $dll, which a player may not have" ;;
    esac
  done
done
about=$(objdump -p "$1")
grep -qE '^Subsystem[[:space:]]+0*2[[:space:]]' <<< "$about" || fail "it would open a black window beside the game"
grep -qE '^SizeOfStackReserve[[:space:]]+0*1000000$' <<< "$about" || fail "its stack is not 16 MB"
grep -qE 'HIGH_ENTROPY_VA|DYNAMIC_BASE' <<< "$about" || fail "it always lies at the same address in memory"
# A part of the manifest that Blood puts in.
LC_ALL=C grep -aq '>PerMonitorV2<' "$1" || fail "on a screen with large letters Windows would blow up its picture"
paths=$(LC_ALL=C grep -aoE '(^|[^A-Za-z0-9_./-])/(home|root|Users|var|tmp)/[A-Za-z0-9_./-]+' "$1" | sed 's|^[^/]||' | grep -vx /root/steamapps | sort -u | sed -n 1,5p | xargs || true)
[ -z "$paths" ] || fail "it names folders of the computer that built it: $paths"
[ "$bad" = 0 ]
