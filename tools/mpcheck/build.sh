#!/usr/bin/env bash
# Builds the C side of tools/mpcheck.sh: QuakeSpasm's code with its network, without window, sound and GPU.
#   tools/mpcheck/build.sh [folder]     default: build/mpcheck, result: <folder>/mpref
# QS=<folder of quakespasm> (default .deps/quakespasm) is only read.
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/../.." && pwd)
to=${1:-$root/build/mpcheck}
qs=${QS:-$root/.deps/quakespasm}
[ -f "$qs/Quake/host.c" ] || { echo "no QuakeSpasm source in $qs: run tools/deps/quakespasm.sh, or set QS" >&2; exit 1; }
rm -rf "$to/src" "$to/obj"
mkdir -p "$to/src" "$to/obj"
cp "$qs"/Quake/*.[ch] "$qs"/Quake/progdefs.q1 "$to/src/"
cp "$root"/tools/parity/src/{null_gl.c,null_sys.c,SDL.h,SDL_opengl.h} "$here/mpref.c" "$to/src/"
cd "$to/src"
# The clock of the parity build stands still between frames; here it is real.
sed -i '/^double Sys_DoubleTime/d; /^void Sys_Sleep/d' null_sys.c
# C takes everybody with the same address for one player who comes back (net_dgrm.c), so all players of a test on one machine would
# throw each other out. The port has to be the same as well.
[ -n "${ONE_PER_ADDRESS:-}" ] || sed -i '/see if this guy is already connected/,/duplicate connection/ s/if (ret >= 0)/if (ret == 0)/' net_dgrm.c
# While a player of C loads a map he sends a sign of life, even if his last message is not confirmed yet. It takes the place of that
# message, and nothing he says arrives any more, whoever the server is. On a bad line that would end a game by chance.
sed -i '/^void CL_KeepaliveMessage/,/^}/ s/if (time - lastmsg < 5)/if (time - lastmsg < 5 || !NET_CanSendMessage (cls.netcon))/' cl_parse.c
grep -q '|| !NET_CanSendMessage (cls.netcon))' cl_parse.c || { echo "CL_KeepaliveMessage has changed" >&2; exit 1; }
files="strlcat strlcpy gl_refrag gl_rlight gl_rmain gl_fog gl_rmisc r_part r_world gl_screen gl_sky gl_warp gl_draw image
  gl_texmgr gl_mesh r_sprite r_alias r_brush gl_model net_bsd net_udp net_dgrm net_loop net_main chase cl_demo cl_input cl_main
  cl_parse cl_tent console keys menu sbar view wad cmd common miniz crc cvar cfgfile host host_cmd mathlib pr_cmds pr_edict
  pr_exec sv_main sv_move sv_phys sv_user world zone null_gl null_sys mpref"
grep -q 'include "lodepng.c"' image.c || files+=" lodepng"
flags="-O2 -g -std=gnu11 -w -DNDEBUG -ffp-contract=off -fno-fast-math -fno-strict-aliasing -fwrapv -ftrivial-auto-var-init=zero -I."
printf '%s\n' $files | xargs -P 4 -I{} sh -c "${CC:-gcc} $flags ${OPT:-} -c {}.c -o ../obj/{}.o || exit 255"
${CC:-gcc} ${OPT:-} -o ../mpref ../obj/*.o -Wl,--wrap=SV_SendClientMessages,--wrap=Sys_Printf -lm
echo "$to/mpref"
