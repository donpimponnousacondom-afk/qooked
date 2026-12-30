#!/usr/bin/env bash
# Compiles the shaders to SPIR-V 1.6 for Vulkan 1.3 and checks them with spirv-val.
#
#   tools/shaders.sh [-f] [SRC [OUT]]     default: pkg/render/shaders assets/qooked/shaders
#
# Every *.comp, *.vert and *.frag becomes OUT/NAME.comp.spv and so on, keeping subfolders. Shaders may #include files, looked up
# beside the including file and in SRC. Only what changed is compiled again, with everything that includes it; -f compiles all.
# A shader that includes rays.glsl is compiled twice: with RAYS defined for cards that trace rays, and as NAME.comp.norays.spv
# for the others. The game reads the .spv files from its game folder; git ignores them. Fetches the tools on the first run.
# As many shaders at once as the computer has processors, or JOBS=<number>.
#
# A `discard` that takes the graphics driver of an AMD card down is an error; `discards` below says which, and what to do.
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
force=
if [ "${1:-}" = -f ]; then force=1; shift; fi
src=${1:-$root/pkg/render/shaders}
out=${2:-$root/assets/qooked/shaders}
[ -d "$src" ] || { echo "shaders: there is no folder $src" >&2; exit 1; }
src=$(cd "$src" && pwd)
mkdir -p "$out"
out=$(cd "$out" && pwd)
tools=$root/pkg/gpu/.deps/vulkan
if [ ! -x "$tools/bin/glslang" ] || [ ! -x "$tools/bin/spirv-val" ]; then "$root/tools/deps/vulkan.sh" >&2; fi

# What a shader was compiled from: its own text and that of every file it includes, directly or not.
declare -A seen
walk() { # FILE
  local f=$1 name dir
  if [ -n "${seen[$f]:-}" ]; then return; fi
  seen[$f]=1
  dir=$(dirname "$f")
  while IFS= read -r name; do
    if [ -f "$dir/$name" ]; then walk "$(realpath "$dir/$name")"
    elif [ -f "$src/$name" ]; then walk "$(realpath "$src/$name")"; fi
  done < <(sed -nE 's/^[[:space:]]*#[[:space:]]*include[[:space:]]+["<]([^">]+)[">].*/\1/p' "$f")
}
stamp() { # FILE
  seen=()
  walk "$1"
  { grep -m1 -E '^flags=' "${BASH_SOURCE[0]}"; if [ "${1##*.}" = frag ]; then echo "$bad_discards"; fi; printf '%s\n' "${!seen[@]}" | sort | xargs -d '\n' cat; } | sha256sum | cut -d' ' -f1
}

# Reads the words of a compiled shader and names every `discard` that does not stand in main() as `if (...) discard;`, outside of every
# other branch, loop and switch and before the first `return` inside of one.
bad_discards='
  NR <= 5 { next }                                            # the head of the file
  !left { op = $1 % 65536; left = int($1 / 65536); n = 0 }    # an instruction: its number, and how many words it has
  { w[n++] = $1 }
  --left { next }
  op == 7 {                                                   # OpString: the name of a file
    s = ""
    for (i = 2; i < n; i++) for (k = 0; k < 4; k++) { c = w[i] % 256; w[i] = int(w[i] / 256); if (c) s = s sprintf("%c", c) }
    file[w[1]] = s
  }
  op == 8 { at = file[w[1]] ":" w[2] }                        # OpLine
  op == 15 { main = w[2] }                                    # OpEntryPoint
  op == 54 { f = w[2]; depth = 0; gone = "" }                 # OpFunction
  op == 248 { while (depth && over[depth] == w[1]) depth-- }  # OpLabel: a branch or a loop is over
  op == 246 { over[++depth] = w[1]; kind[depth] = "loop" }    # OpLoopMerge
  op == 247 { over[++depth] = w[1]; kind[depth] = "branch" }  # OpSelectionMerge
  op == 251 { kind[depth] = "switch" }                        # OpSwitch
  op == 253 && depth && !gone { gone = at }                   # OpReturn
  op == 252 || op == 4416 || op == 5380 {                     # OpKill, OpTerminateInvocation, OpDemoteToHelperInvocation: discard
    why = ""
    if (depth > 1) why = "inside of a branch"
    for (i = 1; i <= depth; i++) if (kind[i] != "branch") why = "inside of a " kind[i]
    if (gone) why = "after a return inside of a branch, " gone
    if (f != main) why = "in a function that is not main()"
    if (why) print at ": discard " why
  }'
discards() { # FILE [DEFINES...]: is there none of those? Compiled once more, with the numbers of the lines
  local f=$1 lines=${tmp%.spv}.lines.spv found
  shift
  "$tools/bin/glslang" "${flags[@]}" -g "$@" -I"$src" -I"$(dirname "$f")" "$f" -o "$lines" || return
  found=$(od -An -v -tu4 -w4 "$lines" | awk "$bad_discards" | sort -u)
  [ -n "$found" ] || return 0
  sed 's/^/shaders: /' <<< "${found//"$src/"/}" >&2
  touch "$work/discard"
  return 1
}

compile() { # FILE OUT [DEFINES...]
  local f=$1 to=$2
  shift 2
  if [ "${f##*.}" = frag ]; then discards "$f" "$@" || return; fi
  "$tools/bin/glslang" "${flags[@]}" "$@" -I"$src" -I"$(dirname "$f")" "$f" -o "$tmp" &&
    "$tools/bin/spirv-val" --target-env vulkan1.3 --scalar-block-layout "$tmp" && mv "$tmp" "$to"
}
one() { # NUMBER FILE: its line for $sums goes to $work/NUMBER.sum, and only if all went well
  local f=$2 rel=${2#"$src"/} hash spv tmp=$work/$1.spv
  spv=$out/$rel.spv
  hash=$(stamp "$f")
  if [ -z "$force" ] && [ -f "$spv" ] && grep -qxF "$hash  $rel" "$sums"; then echo "$hash  $rel" > "$work/$1.sum"; return; fi
  mkdir -p "$(dirname "$spv")"
  seen=()
  walk "$f"
  if [ -n "${seen[$src/rays.glsl]:-}" ]; then
    compile "$f" "$spv" -DRAYS=1 && compile "$f" "${spv%.spv}.norays.spv" || return
  else
    compile "$f" "$spv" || return
  fi
  echo made > "$work/$1.made"
  echo "$hash  $rel" > "$work/$1.sum"
}

flags=(-V --target-env vulkan1.3 --target-env spirv1.6 --quiet)
sums=$out/sources.sha256   # shader, hash of its sources
touch "$sums"
work=$(mktemp -d "$out/.work.XXXXXX")   # its own for every run: two at once must not mix their results
trap 'rm -rf "$work"' EXIT
jobs=${JOBS:-$(nproc)}
mapfile -d '' -t files < <(find "$src" -type f \( -name '*.comp' -o -name '*.vert' -o -name '*.frag' \) -print0 | sort -z)
for i in "${!files[@]}"; do
  if [ "$i" -ge "$jobs" ]; then wait -n || true; fi
  one "$i" "${files[$i]}" &
done
wait
bad=0 made=0
for i in "${!files[@]}"; do
  if [ -f "$work/$i.made" ]; then made=$((made + 1)); fi
  if [ -f "$work/$i.sum" ]; then cat "$work/$i.sum" >> "$work/sums"
  else echo "shaders: ${files[$i]#"$src"/} failed" >&2; bad=$((bad + 1)); fi
done

# Results of shaders that are gone.
while IFS= read -r -d '' spv; do
  rel=${spv#"$out"/}
  name=${rel%.spv}
  [ -f "$src/${name%.norays}" ] || { echo "shaders: removing $rel, its source is gone" >&2; rm "$spv"; }
done < <(find "$out" -type f -name '*.spv' ! -path '*/.work.*' -print0)
touch "$work/sums"
mv "$work/sums" "$sums"
if [ -f "$work/discard" ]; then
  cat >&2 <<'EOF'
shaders: why not every discard is allowed
  AMD's cards run pixels in groups of 64. After a discard their compiler ends the group only if none of its pixels is left, and it counts
  those that have returned before, or wait in another branch, as left. The group then goes on with nobody at work, whatever looks up an
  image or a table next reads the address out of old registers, and the graphics driver goes down. The chainsaw did that on a Radeon 780M.
  What to do:
  - Where the colour is added to the picture or covers a part of it, leave without discard: `o = vec4(0); return;` changes nothing.
    Look up the images that everybody needs before that. fx_saw.frag does both.
  - Else write `if (...) discard;` in main(), outside of every other branch, loop and switch and before the first return inside of one.
EOF
fi
echo "shaders: $made of ${#files[@]} compiled, $bad failed"
[ "$bad" = 0 ]
