#!/usr/bin/env bash
# Fetches what pkg/gpu and the shaders need, without root, into pkg/gpu/.deps/vulkan:
#
#   tools/capped tools/deps/vulkan.sh            everything (Linux x86-64), about 15 MB to download
#   tools/deps/vulkan.sh headers                 only the headers, for systems without vulkan/vulkan.h (Windows)
#   . pkg/gpu/.deps/vulkan/env.sh                PATH, and the validation layer for tests
#
#   include/      Vulkan headers       Apache-2.0 or MIT, Khronos
#   bin/          glslang, spirv-val   BSD and others, Apache-2.0
#   layer/        validation layer     Apache-2.0
# Nothing of it ends up in the game. Every file is checked against its SHA-256.
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
out=$root/pkg/gpu/.deps/vulkan
work=$out/work
mkdir -p "$work"
trap 'rm -rf "$work"' EXIT
cd "$work"

get() { # FILE SHA256 URL...
  local file=$1 sum=$2 url
  shift 2
  for url; do
    curl -fsSL --retry 2 --max-time 180 -o "$file" "$url" && echo "$sum  $file" | sha256sum -c --quiet && return
  done
  echo "vulkan.sh: cannot fetch $file" >&2
  exit 1
}

ver=1.4.309
if [ ! -f "$out/include/vulkan/vulkan_core.h" ]; then
  get headers.tgz 437925ada160d86ed763d29dcb9318c1bb0d024d7deaf77bc7c170b8eb6b6f10 \
    https://github.com/KhronosGroup/Vulkan-Headers/archive/refs/tags/v$ver.tar.gz
  mkdir -p "$out/include"
  # Only what the C code includes; the C++ headers would add 15 MB.
  tar -xzf headers.tgz --strip-components=2 -C "$out/include" --exclude='*.hpp' --exclude='*.cppm' "Vulkan-Headers-$ver/include"
fi
if [ "${1:-}" = headers ]; then exit 0; fi

if [ ! -x "$out/bin/glslang" ]; then
  get glslang.tgz d0b5b4e5c49555481787cbe609dc1852e5b3c2c077d2ff2c1c1286f2d8697b9c \
    https://github.com/KhronosGroup/glslang/releases/download/16.7.0/glslang-16.7.0-linux-x86_64-release.tar.gz
  tar -xzf glslang.tgz -C "$out" bin/glslang
fi

deb() { # FILE SHA256 POOL: from Debian, or from its archive once Debian has moved on
  get "$1" "$2" "https://deb.debian.org/debian/pool/main/$3/$1" "https://snapshot.debian.org/archive/debian/20250801T000000Z/pool/main/$3/$1"
  mkdir -p x && (cd x && ar x "../$1" && tar -xf data.tar.*)
}
if [ ! -x "$out/bin/spirv-val" ]; then
  deb 'spirv-tools_2025.1~rc1-1_amd64.deb' 2cc272ef1340cf0b47de6c5fcccaf91574d7a8f4061abb718d6c639463e85aab s/spirv-tools
  cp x/usr/bin/spirv-val "$out/bin/"
fi
if [ ! -f "$out/layer/VkLayer_khronos_validation.json" ]; then
  deb vulkan-validationlayers_1.4.309.0-1_amd64.deb ff7e18ef011ff448ac799daf16134a676ccf9c5987e1a9f4b779611ed5fc3b0d v/vulkan-validationlayers
  mkdir -p "$out/layer"
  cp x/usr/lib/x86_64-linux-gnu/libVkLayer_khronos_validation.so "$out/layer/"
  # The loader looks for a name with a slash beside the manifest.
  sed 's|"library_path": "[^"]*"|"library_path": "./libVkLayer_khronos_validation.so"|' \
    x/usr/share/vulkan/explicit_layer.d/VkLayer_khronos_validation.json > "$out/layer/VkLayer_khronos_validation.json"
fi
cat > "$out/env.sh" <<END
export PATH="$out/bin:\$PATH"
export VK_LAYER_PATH="$out/layer"
END
"$out/bin/glslang" --version | head -1
"$out/bin/spirv-val" --version | head -1
