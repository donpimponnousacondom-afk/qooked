#!/usr/bin/env bash
# Stands in for clang while Blood compiles for Windows on Linux: tools/windows/build.sh puts it into BLOOD_CC.
#
# - Blood's own code comes as LLVM IR for the target x86_64-pc-windows-msvc and is compiled as it is.
# - C is compiled with the headers of mingw-w64, for the C library of Windows 10 and 11 (UCRT). In C both targets call functions and lay out
#   structures alike.
# - The program is linked with the libraries of mingw-w64 instead of Microsoft's, which nobody may pass on.
#
#   CROSS_CLANG   another clang     CROSS_LOG=<file>   writes down every call that links
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
clang=${CROSS_CLANG:-clang}
gnu=(--target=x86_64-w64-windows-gnu)
# clang finds mingw-w64 beside its GCC. Without that one it has to be told.
command -v x86_64-w64-mingw32-gcc > /dev/null || [ ! -d /usr/x86_64-w64-mingw32/lib ] || gnu+=(--sysroot=/usr)
case "${!#}" in
  *.ll) exec "$clang" "$@" ;;
  *.c)
    args=()
    for a; do
      case $a in
        --target=*) args+=("${gnu[@]}") ;;
        -fms-runtime-lib=*) ;;
        *) args+=("$a") ;;
      esac
    done
    # `#pragma comment(linker, ...)` in pkg/plat/src/windows.c is one of Microsoft's extensions.
    exec "$clang" -D_UCRT -fms-extensions "${args[@]}" ;;
esac
case " $* " in
  *" -fuse-ld=lld "*)
    [ -z "${CROSS_LOG:-}" ] || echo "$*" >> "$CROSS_LOG"
    args=()
    for a; do
      case $a in
        --target=* | -fms-runtime-lib=* | -Wl,/Brepro | -Wl,/NODEFAULTLIB* | -Wl,/OPT* | -Wl,/DEBUG* | -Wl,/MANIFEST*) ;;
        -lmsvcrt | -lucrt | -lvcruntime | -llegacy_stdio_definitions) ;;
        -Wl,/STACK:*) args+=("-Wl,--stack,${a##*:}") ;;
        *) args+=("$a") ;;
      esac
    done
    exec "$clang" "${gnu[@]}" -static-libgcc "${args[@]}" "$here/names.S" -lucrt -Wl,--gc-sections -Wl,-s -Wl,--no-insert-timestamp ;;
esac
exec "$clang" "$@"
