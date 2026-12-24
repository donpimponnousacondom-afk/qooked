#!/usr/bin/env bash
# Builds the reference: QuakeSpasm's C code without window, sound and GPU. See docs/parity.md.
#   tools/parity/build.sh [folder]      default: build/parity, result: <folder>/qsref
# QS=<folder of quakespasm> (default build/quakespasm) is only read.
# OPT="-O0" builds with other compiler flags, CC=clang with another compiler.
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/../.." && pwd)
to=${1:-$root/build/parity}
qs=${QS:-$root/build/quakespasm}
[ -f "$qs/Quake/host.c" ] || { echo "no QuakeSpasm source in $qs: put it there or set QS, see docs/development.md" >&2; exit 1; }
rm -rf "$to/src" "$to/obj"
mkdir -p "$to/src" "$to/obj"
cp "$qs"/Quake/*.[ch] "$qs"/Quake/progdefs.q1 "$to/src/"
(cd "$to/src" && patch -s -p1 < "$here/quakespasm.patch")
cp "$here"/src/*.[ch] "$to/src/"
cd "$to/src"
# Particles have random numbers of their own, as in the port: the number of particles must not decide what monsters do.
sed -i 's/\brand *()/Parity_ParticleRand ()/g' r_part.c
# Beams stand still in a pause. QuakeSpasm gives rand() the same start in every frame for that; the port has numbers of their own for it.
sed -i 's/^\tsrand ((int) (cl.time \* 1000));/\tParity_StillSeed (cl.time * 1000);/; s/= rand()%360/= (cl.paused ? Parity_StillRand () : rand ())%360/' cl_tent.c
grep -q Parity_StillRand cl_tent.c
# The picture under the loading plaque moves the view, tints and particles by one more step. The port draws no extra picture for it.
sed -i '/^void SCR_BeginLoadingPlaque/,/^}/s/SCR_UpdateScreen ();/;/' gl_screen.c
# Beams, lights, particles and the kick of the last hit would outlive the old map, with random numbers, until the new one is announced. The port forgets them at once.
sed -i 's/^\tmemset (&cl, 0, sizeof(cl));$/&\n\tmemset (cl_beams, 0, sizeof(cl_beams));\n\tmemset (cl_dlights, 0, sizeof(cl_dlights));\n\tR_ClearParticles ();\n\t{ extern float v_dmg_time; v_dmg_time = 0; }/' host.c
sed -i 's/^static float v_dmg_time/float v_dmg_time/' view.c
files="strlcat strlcpy gl_refrag gl_rlight gl_rmain gl_fog gl_rmisc r_part r_world gl_screen gl_sky gl_warp gl_draw image
  gl_texmgr gl_mesh r_sprite r_alias r_brush gl_model net_bsd net_udp net_dgrm net_loop net_main chase cl_demo cl_input cl_main
  cl_parse cl_tent console keys menu sbar view wad cmd common miniz crc cvar cfgfile host host_cmd mathlib pr_cmds pr_edict
  pr_exec sv_main sv_move sv_phys sv_user world zone lodepng null_gl null_sys parity oracle"
# Strict arithmetic: SSE2, nothing fused, nothing reordered. Unset variables are zero, so that runs repeat.
flags="${OPT:--O2} -g -std=gnu11 -w -DNDEBUG -ffp-contract=off -fno-fast-math -fno-strict-aliasing -fwrapv
  -ftrivial-auto-var-init=zero -fno-builtin-rand -Wno-implicit-function-declaration -I."
[ -f lodepng.c ] || files=${files/lodepng/}
grep -q 'include "lodepng.c"' image.c && files=${files/lodepng/}
printf '%s\n' $files | xargs -P 4 -I{} sh -c "${CC:-gcc} $(echo $flags) -c {}.c -o ../obj/{}.o || exit 255"
wrap=
for f in rand NET_SendUnreliableMessage NET_SendMessage SV_SpawnServer SV_ClearDatagram SV_SendClientMessages CL_ReadFromServer \
  PR_ExecuteProgram SV_Move SV_TestEntityPosition; do
  wrap+=" -Wl,--wrap=$f"
done
${CC:-gcc} ${LINK:-} -o ../qsref ../obj/*.o $wrap -lm
echo "$to/qsref"
