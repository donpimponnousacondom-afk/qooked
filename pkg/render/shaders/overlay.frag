#version 460
#extension GL_GOOGLE_include_directive : require
// The 2D layer: palette pictures with hard texels at any size. Where a texel does not fill whole pixels, only the pixel on its border
// is mixed, so nothing swims and nothing gets soft.
#include "common.glsl"
#include "overlay.glsl"
#include "post_curve.glsl"
layout(location = 0) in vec2 at;
layout(location = 1) flat in uint number;
layout(location = 0) out vec4 color;

// Colour times opacity, and opacity: 255 is see-through.
vec4 texel(Pic p, ivec2 t) {
  uint i = p.first + uint(t.y) * p.w + uint(t.x);
  uint n = (pc.texels.at[i >> 2] >> ((i & 3u) * 8u)) & 255u;
  return n == 255u ? vec4(0) : vec4(unpackUnorm4x8(pc.palette.at[n]).rgb, 1.0);
}

void main() {
  Quad k = pc.quads.at[number];
  vec4 c = unpackUnorm4x8(k.color);
  if (k.pic != NONE) {
    Pic p = pc.pics.at[k.pic];
    vec2 size = vec2(p.w, p.h), a = k.uv.xy * size, b = k.uv.zw * size;
    // Letters lie side by side in one picture: never read beyond this piece's part.
    ivec2 lo = clamp(ivec2(floor(min(a, b) + 0.01)), ivec2(0), ivec2(size) - 1), hi = clamp(ivec2(ceil(max(a, b) - 0.01)) - 1, lo, ivec2(size) - 1);
    vec2 t = at * size - 0.5, step_ = max(abs(b - a) / max(abs(k.box.zw), vec2(0.01)), vec2(1e-4));
    vec2 f = clamp((fract(t) - 0.5) / min(step_, vec2(1)) + 0.5, 0.0, 1.0);
    ivec2 q = ivec2(floor(t));
    vec4 s = mix(mix(texel(p, clamp(q, lo, hi)), texel(p, clamp(q + ivec2(1, 0), lo, hi)), f.x),
                 mix(texel(p, clamp(q + ivec2(0, 1), lo, hi)), texel(p, clamp(q + 1, lo, hi)), f.x), f.y);
    if (s.a <= 0.0) discard;
    c *= vec4(s.rgb / s.a, s.a);
  }
  if (pc.gamma != 1.0) c.rgb = pow(c.rgb, vec3(pc.gamma));
  if (pc.screen != 0u) {
    c.rgb = encode_screen(c.rgb, pc.screen, pc.white);
    // The window mixes in light or in PQ. Choose the opacity that darkens paper white as much as it does on an SDR screen.
    float left = pow(1.0 - c.a, 2.2);
    c.a = 1.0 - (pc.screen == HDR_10 ? pq(vec3(left * pc.white)).x / pq(vec3(pc.white)).x : left);
  }
  color = c;
}
