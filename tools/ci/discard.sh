#!/usr/bin/env bash
# Does tools/shaders.sh still refuse every `discard` that can take the graphics driver of an AMD card down, and no other? It compiles small
# shaders of both sorts. Needs what tools/shaders.sh needs.
#
#   tools/ci/discard.sh [FILE.frag ...]     these files as well, all of them bad; they may include what lies in pkg/render/shaders
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
work=$(mktemp -d "${TMPDIR:-/var/tmp}/qooked-discard.XXXXXX")
trap 'rm -rf "$work"' EXIT
mkdir "$work/src"

shader() { # NAME LINE BODY [FUNCTIONS]: `discard` is refused in LINE, 0 for nowhere. main() begins in line 8
  printf '%s\n' '#version 460' '#extension GL_GOOGLE_include_directive : require' 'layout(location = 0) in vec4 a;' 'layout(location = 1) flat in ivec2 k;' \
    'layout(location = 0) out vec4 o;' "${4:-}" 'void main() {' "$3" '  o = a;' '}' > "$work/src/$1.frag"
  if [ "$2" != 0 ]; then echo "$1.frag:$2"; fi
}
{
  shader good_plain 0 '  if (a.x > 0.0) discard;'
  shader good_several 0 '  if (a.x > 0.0) discard;
  if (a.y > 0.0 && a.z > 0.0 || a.w > 0.0) { discard; }'
  shader good_else 0 '  if (a.x > 0.0) discard; else o = a * 2.0;'
  shader good_after_all 0 '  for (int i = 0; i < k.x; i++) { if (a[i] > 0.5) break; }
  switch (k.y) { case 1: o = a; break; default: o = -a; }
  if (a.x > 0.0) { o = a * 2.0; }
  if (a.y > 0.0) discard;'
  # Whoever leaves a function early is back when it is over.
  shader good_function 0 '  if (f(a.x) > 0.0) discard;' 'float f(float x) { if (x > 1.0) return x; return x * 2.0; }'
  shader good_return_later 0 '  if (a.x > 0.0) discard;
  if (a.y > 0.0) { o = vec4(0); return; }'
  shader good_none 0 '  if (a.x > 0.0) return;'

  shader bad_branch 9 '  if (a.x > 0.0) {
    if (a.y > 0.0) discard;
  }'
  shader bad_else 9 '  if (a.x > 0.0) o = a;
  else if (a.y > 0.0) discard;'
  shader bad_loop 8 '  for (int i = 0; i < k.x; i++) if (a[i] > 0.0) discard;'
  shader bad_while 9 '  while (a.x > o.x) {
    discard;
  }'
  shader bad_switch 9 '  switch (k.x) {
  case 1: discard;
  }'
  shader bad_after_return 9 '  if (a.x > 0.0) return;
  if (a.y > 0.0) discard;'
  shader bad_after_return_in_switch 9 '  switch (k.x) { case 1: o = -a; return; }
  if (a.y > 0.0) discard;'
  shader bad_function 6 '  f(a.x);' 'void f(float x) { if (x > 0.0) discard; }'
  shader bad_macro 9 '  if (a.x > 0.0) return;
  AWAY(a.y);' '#define AWAY(x) if (x > 0.0) discard'
  shader bad_include 0 '  if (a.x > 0.0) return;
#include "part.glsl"'
  echo 'if (a.y > 0.0) discard;' > "$work/src/part.glsl"
  echo 'part.glsl:1'
} | sort > "$work/want"
for f; do cp "$f" "$work/src/bad_given_$(basename "$f")"; done
[ $# = 0 ] || cp "$root"/pkg/render/shaders/*.glsl "$work/src/"

status=0
"$root/tools/shaders.sh" "$work/src" "$work/out" > "$work/said" 2>&1 || status=$?
bad=
complain() { echo "discard.sh: $*" >&2; bad=1; }
[ $status != 0 ] || complain "tools/shaders.sh found nothing"
diff <(sed -nE 's/^shaders: ([^ ]+:[0-9]+): discard .*/\1/p' "$work/said" | grep -v '^bad_given_\|^fx_\|^gbuffer' | sort) "$work/want" || complain "< is refused, > should be"
for f in "$work"/src/*.frag; do
  name=$(basename "$f")
  if [ -f "$work/out/$name.spv" ] && [[ $name == bad_* ]]; then complain "$name was compiled"; fi
  if [ ! -f "$work/out/$name.spv" ] && [[ $name == good_* ]]; then complain "$name was refused"; fi
done
grep -q 'What to do' "$work/said" || complain "nobody is told what to do"
[ -z "$bad" ] || { cat "$work/said" >&2; exit 1; }
grep 'bad_given_' "$work/said" || true
echo "discard.sh: $(find "$work/src" -name 'bad_*.frag' | wc -l) bad shaders are refused, $(find "$work/src" -name 'good_*.frag' | wc -l) good ones are not"
