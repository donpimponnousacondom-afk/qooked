#version 460
#extension GL_GOOGLE_include_directive : require
// Hot air bends what lies behind it: a ring that runs outward from an explosion, or a flicker above a flame.
#include "common.glsl"
#include "fx_struct.glsl"
FX_PUSH
#include "view.glsl"
#include "fx_item.glsl"
layout(location = 0) in vec2 i_uv;
layout(location = 1) in float i_z;
layout(location = 2) flat in uint i_i;
layout(location = 0) out vec4 o;
void main() {
  FxItem p = pc.items.at[i_i];
  float r = length(i_uv);
  if (r >= 1.0) discard;
  ivec2 px = ivec2(gl_FragCoord.xy);
  float see = fx_visible(px, i_z, 16.0);
  if (see <= 0.0) discard;
  vec2 out_way = r > 1e-3 ? i_uv / r : vec2(0);
  vec2 bend;
  if (p.a == 0u) {
    float x = (r - 0.80) / 0.17;                   // squeezed before the front, stretched behind it
    bend = out_way * -x * exp(-x * x * 2.0) * 2.3;
  } else {
    vec4 n = fx_noise(vec3(i_uv * 0.35, F.time * 1.3) + vec3(0, -F.time * 0.9, 0));
    bend = (n.ra - 0.5) * 2.0 * sq(1.0 - r * r);
  }
  // glow: how far, in hundredths of the height of the picture.
  vec2 uv = (vec2(px) + 0.5) / vec2(F.size);
  vec2 to = uv + vec2(bend.x, -bend.y) * p.glow * 0.01 * see * vec2(float(F.size.y) / float(F.size.x), 1.0);
  to = clamp(to, vec2(0.002), vec2(0.998));
  // Where nothing bends, the pixel keeps its past: what is drawn here has none.
  if (length((to - uv) * vec2(F.size)) < 0.25) discard;
  // Never pull something that stands in front of the air into it.
  if (FETCH(F.img.gb_viewz, ivec2(to * vec2(F.size))).r < i_z) discard;
  o = vec4(textureLod(S2D(pc.copy, LINEAR_CLAMP), to, 0.0).rgb, 1.0);
}
