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

// Colour times opacity, and opacity. In a palette picture 255 is see-through; a mask is white, and its texels are the opacity.
vec4 texel(Pic p, ivec2 t) {
  uint i = p.first + uint(t.y) * p.w + uint(t.x);
  uint n = (pc.texels.at[i >> 2] >> ((i & 3u) * 8u)) & 255u;
  if (p.mask != 0u) return vec4(float(n) / 255.0);
  return n == 255u ? vec4(0) : vec4(unpackUnorm4x8(pc.palette.at[n]).rgb, 1.0);
}

// How much of the window's number for paper white looks like `x` of it on an SDR screen.
float share(float x) {
  x = pow(x, 2.2);
  return pc.screen == HDR_10 ? pq(vec3(x * pc.white)).x / pq(vec3(pc.white)).x : x;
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
    // Without cover the picture stays as it is. No `discard` inside of a branch: tools/shaders.sh says why.
    if (s.a <= 0.0) { color = vec4(0); return; }
    c *= vec4(s.rgb / s.a, s.a);
  }
  if (pc.gamma != 1.0) c.rgb = pow(c.rgb, vec3(pc.gamma));
  if (pc.screen != 0u) {
    // The window mixes in light or in PQ. Choose the opacity with which dark on paper white, and bright on black, look as they do on an SDR
    // screen: otherwise the edges of white letters get fat, and a faint white glares. In light, what is in between counts more as dark, or
    // the see-through status bar is pale on a bright wall.
    float bright = pow(max3(c.rgb), pc.screen == HDR_10 ? 1.0 : 1.25);
    c.a = mix(1.0 - share(1.0 - c.a), share(c.a), bright);
    c.rgb = encode_screen(c.rgb, pc.screen, pc.white);
  }
  color = c;
}
