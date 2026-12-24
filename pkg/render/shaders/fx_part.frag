#version 460
#extension GL_GOOGLE_include_directive : require
// The round, soft, ragged or streaky face of a particle. Colour is premultiplied: what it adds, and how much it hides.
#include "common.glsl"
#include "fx_struct.glsl"
FX_PUSH
#include "view.glsl"
#include "fx_item.glsl"
layout(location = 0) in vec3 i_uv;
layout(location = 1) flat in vec4 i_color;
layout(location = 2) flat in vec4 i_glow;
layout(location = 3) in float i_z;
layout(location = 4) flat in uvec2 i_id;
layout(location = 5) flat in vec4 i_air;
layout(location = 6) flat in float i_life;
layout(location = 0) out vec4 o;

// Smooth lumps for the rims of puffs, without a texture.
float lump(vec2 p) {
  vec2 i = floor(p), f = p - i;
  f = f * f * (3.0 - 2.0 * f);
  uvec2 u = uvec2(ivec2(i) + 4096);
  float a = fx_unit(u.x, u.y), b = fx_unit(u.x + 1u, u.y), c = fx_unit(u.x, u.y + 1u), d = fx_unit(u.x + 1u, u.y + 1u);
  return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}

void main() {
  float r = length(vec2(i_uv.x, max(abs(i_uv.y) - i_uv.z, 0.0)));
  if (r >= 1.0) discard;
  float tail = i_uv.z > 0.0 ? clamp(0.5 + 0.5 * i_uv.y / (1.0 + i_uv.z), 0.0, 1.0) : 1.0;   // 0 at the end that it comes from
  float soft = sq(1.0 - r * r);
  float a = soft;
  vec3 lit = i_color.rgb;
  float glow = 0.0;
  if (i_id.x == FX_SMOKE || (i_glow.a == 0.0 && (i_id.x == FX_BLOOD || i_id.x == FX_DOT || i_id.x == FX_FIRE))) {
    vec2 q = i_uv.xy * 1.7 + vec2(i_id.y & 255u, (i_id.y >> 8) & 255u);
    float n = lump(q) * 0.65 + lump(q * 2.3 + 7.0) * 0.35;
    a = soft * smoothstep(0.55 - 0.5 * i_life, 1.0, n + soft * 0.55);
    lit *= 0.75 + 0.5 * n;
    glow = soft * (0.35 + 0.9 * n);
  } else if (i_glow.a >= 1.0) {                    // a body with an edge
    // A flying drop is thick in front and thin behind.
    float thin = i_uv.z > 0.3 ? mix(0.15, 1.0, tail) : 1.0;
    r = length(vec2(i_uv.x / thin, max(abs(i_uv.y) - i_uv.z, 0.0)));
    a = smoothstep(1.0, 0.55, r) * mix(1.0, tail, step(0.01, i_uv.z));
    lit *= 0.7 + 0.6 * clamp(0.5 - 0.5 * i_uv.x, 0.0, 1.0);
    if (i_id.x == FX_BLOOD) lit += i_color.rgb * 2.0 * smoothstep(0.45, 0.0, length(i_uv.xy - vec2(-0.3, i_uv.z + 0.3)));   // wet
    glow = a;
  } else {
    glow = mix(soft * soft, exp(-9.0 * r * r) * (1.0 - r), i_glow.a) * tail;
  }
  float see = fx_visible(ivec2(gl_FragCoord.xy), i_z, 4.0);
  if (see <= 0.0) discard;
  a *= i_color.a * see;
  vec3 add = i_glow.rgb * glow * see;
  o = vec4((lit * a + add) * i_air.a + i_air.rgb * a, clamp(a + 0.25 * min(max3(add), 1.0), 0.0, 1.0));
}
