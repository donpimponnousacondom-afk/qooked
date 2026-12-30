#version 460
#extension GL_GOOGLE_include_directive : require
// Sparks, drops, chips, puffs and the running chain of a chainsaw. Colour is premultiplied, as in fx_part.frag.
#include "common.glsl"
#include "fx_struct.glsl"
FX_PUSH
#include "view.glsl"
#include "fx_item.glsl"
#include "fx_saw.glsl"
layout(location = 0) in vec3 i_uv;
layout(location = 1) flat in vec4 i_color;
layout(location = 2) flat in vec4 i_glow;
layout(location = 3) in float i_z;
layout(location = 4) flat in uvec4 i_id;
layout(location = 5) flat in vec4 i_air;
layout(location = 6) flat in float i_life;
layout(location = 0) out vec4 o;

// AMD's cards run pixels in groups of 64. Where some have left early and all others were thrown away with `discard`, its compiler goes on
// with nobody at work, and what then looks up an image reads its address out of old registers: the card is lost (seen on a Radeon 780M, when
// the chain runs beside a puff of smoke). So every image is looked up first, and whoever shows nothing returns instead: adding 0 with a cover
// of 0 leaves the picture as it was.
void main() {
  ivec2 px = ivec2(gl_FragCoord.xy);
  o = vec4(0);
  float see = fx_visible(px, i_z, i_id.x == SAW_CHAIN_RUN ? 0.25 : i_id.x == SAW_PUFF ? 6.0 : 0.8);
  if (i_id.x == SAW_CHAIN_RUN) {
    // Faster than the eye: bands that crawl, bright where teeth pass, thin at the outer edge.
    float y = i_uv.y;
    float teeth = 0.5 + 0.5 * sin((i_uv.x - uintBitsToFloat(i_id.z) * 0.37) * 2.1);
    float edge = smoothstep(0.0, 0.14, y) * (1.0 - smoothstep(0.52 + 0.20 * teeth, 0.98, y));
    float line = exp(-sq((y - 0.30) * 9.0)) + 0.55 * exp(-sq((y - 0.62) * 8.0));
    float a = edge * i_color.a * (0.62 + 0.2 * teeth);
    vec3 lit = i_color.rgb * (0.45 + 1.1 * line * mix(1.0, 0.7, i_glow.y));
    float nose = smoothstep(9.0, 0.0, abs(i_uv.x - (SAW_L + 1.5708 * SAW_H)));
    vec3 hot = fx_heat(0.62 * nose + 0.1) * i_glow.x * nose * 2.2 * (0.4 + line);
    o = vec4((lit + hot) * a * see, a * see);
    return;
  }
  float r = length(vec2(i_uv.x, max(abs(i_uv.y) - i_uv.z, 0.0)));
  float tail = i_uv.z > 0.0 ? clamp(0.5 + 0.5 * i_uv.y / (1.0 + i_uv.z), 0.0, 1.0) : 1.0;
  float a = 0.0;
  vec3 lit = i_color.rgb, add = vec3(0);
  if (i_id.x == SAW_SPARK) {
    if (r >= 1.0) return;
    add = i_glow.rgb * sq(1.0 - r * r) * tail * tail;
  } else if (i_id.x == SAW_DROP) {
    // A round head and a tail that gets thin and tears into beads.
    float slim = mix(0.18, 1.0, tail * tail) * (1.0 - 0.45 * (1.0 - tail) * sq(sin(i_uv.y * 1.9 + float(i_id.y & 63u))));
    r = length(vec2(i_uv.x / slim, i_uv.y - clamp(i_uv.y, -i_uv.z, i_uv.z)));
    if (r >= 1.0) return;
    a = smoothstep(1.0, 0.6, r) * mix(0.5, 1.0, tail);
    lit *= 0.75 + 0.5 * clamp(0.5 - 0.5 * i_uv.x, 0.0, 1.0);
    lit += luminance(i_color.rgb) * vec3(3.0, 2.2, 2.2) * smoothstep(0.35, 0.0, length(i_uv.xy - vec2(-0.3, i_uv.z + 0.25)));
  } else if (i_id.x == SAW_CHIP) {
    // A splinter that turns: thinner and thicker, its sides differently lit. Meat is round and wet.
    float t = i_glow.a, co = cos(t), si = sin(t);
    vec2 q = mat2(co, si, -si, co) * vec2(i_uv.x, i_uv.y - clamp(i_uv.y, -i_uv.z, i_uv.z));
    float flat_ = 0.30 + 0.45 * abs(sin(t * 1.7));
    float d = i_id.z == 2u ? length(q * vec2(1.0, 1.3 + 0.5 * flat_)) + 0.55 * (fx_noise(vec3(q * 0.16, float(i_id.y & 255u) * 0.037)).r - 0.35) : max(abs(q.x) * 1.1, abs(q.y) / flat_ + abs(q.x) * 0.35);
    a = smoothstep(1.0, 0.78, d);
    lit *= 0.65 + 0.7 * abs(cos(t * 1.7));
    if (i_id.z == 2u) lit += luminance(i_color.rgb) * 2.0 * smoothstep(0.4, 0.0, length(q - vec2(-0.25, 0.25)));
  } else {
    if (r >= 1.0) return;
    vec2 q = i_uv.xy * 0.34 + vec2(i_id.y & 255u, (i_id.y >> 8) & 255u) * 0.137;
    float n = fx_noise(vec3(q, float(i_id.y & 1023u) * 0.031 + (1.0 - i_life) * 0.22)).r;
    float body = sq(1.0 - r * r);
    a = body * smoothstep(0.62 - 0.5 * i_life, 1.0, n + body * 0.6);
    lit *= 0.7 + 0.6 * n;
  }
  if (see <= 0.0) return;
  a *= i_color.a * see;
  add *= see;
  o = vec4((lit * a + add) * i_air.a + i_air.rgb * a, clamp(a + 0.15 * min(max3(add), 1.0), 0.0, 1.0));
}
