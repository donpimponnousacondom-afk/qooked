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
  { grep -m1 -E '^flags=' "${BASH_SOURCE[0]}"; printf '%s\n' "${!seen[@]}" | sort | xargs -d '\n' cat; } | sha256sum | cut -d' ' -f1
}

compile() { # FILE OUT [DEFINES...]
  local f=$1 to=$2
  shift 2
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
echo "shaders: $made of ${#files[@]} compiled, $bad failed"
[ "$bad" = 0 ]
