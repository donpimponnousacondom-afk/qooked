#version 460
#extension GL_GOOGLE_include_directive : require
// What a chainsaw throws around, and its running chain (effects_saw.blood). Two triangles for each thing.
#include "common.glsl"
#include "fx_struct.glsl"
FX_PUSH
#include "view.glsl"
#include "fx_item.glsl"
#include "fx_saw.glsl"
layout(location = 0) out vec3 o_uv;                // xy -1..1 over the round part, z how much longer than wide; chain: along, across
layout(location = 1) flat out vec4 o_color;        // rgb light it sends to the eye, a how much it hides
layout(location = 2) flat out vec4 o_glow;         // rgb light of its own, a cos of its turn (chips)
layout(location = 3) out float o_z;
layout(location = 4) flat out uvec4 o_id;          // kind, seed, a
layout(location = 5) flat out vec4 o_air;
layout(location = 6) flat out float o_life;

const vec2 CORNER[6] = vec2[6](vec2(-1, -1), vec2(1, -1), vec2(1, 1), vec2(-1, -1), vec2(1, 1), vec2(-1, 1));

void chain(FxItem p, vec2 c) {
  // Two long pieces above, eight around the nose, two below.
  uint k = p.seed & 255u;
  float cut[13] = float[13](0.0, 13.0, 26.0, 27.45, 28.91, 30.36, 31.81, 33.27, 34.72, 36.17, 37.62, 50.6, 63.6);
  float s = c.x < 0.0 ? cut[k] : cut[k + 1u];
  vec2 at, n;                                      // in the plane of the bar: ahead, up
  if (s <= SAW_L) { at = vec2(s, SAW_H); n = vec2(0, 1); }
  else if (s >= SAW_L + 3.14159 * SAW_H) { at = vec2(SAW_L - (s - SAW_L - 3.14159 * SAW_H), -SAW_H); n = vec2(0, -1); }
  else { float a = (s - SAW_L) / SAW_H; n = vec2(sin(a), cos(a)); at = vec2(SAW_L, 0) + n * SAW_H; }
  float over = mix(-0.35, 1.75, c.y * 0.5 + 0.5);
  at += n * over;
  vec3 left = normalize(cross(p.color, p.dir)) * p.size;
  // On the side that one sees.
  vec3 pos = p.pos + p.dir * at.x + p.color * at.y;
  pos += left * (dot(left, F.eye - pos) > 0.0 ? 0.8 : -0.8);
  gl_Position = to_clip(pos);
  o_z = dot(pos - F.eye, F.fwd) - 0.12;
  o_uv = vec3(s, c.y * 0.5 + 0.5, 0.0);
  float much = float((p.seed >> 8) & 255u) / 255.0;
  o_color = vec4(mix(vec3(0.26, 0.25, 0.24), vec3(0.17, 0.018, 0.013), much * 0.8) * fx_light(pos, p.b, 0.0), p.life);
  o_glow = vec4(p.glow, much, 0, 0);
  o_air = vec4(0, 0, 0, 1);
}

void main() {
  FxItem p = pc.items.at[gl_VertexIndex / 6];
  vec2 c = CORNER[gl_VertexIndex % 6];
  o_id = uvec4(p.kind, p.seed, p.a, 0);
  o_life = p.life;
  if (p.kind == SAW_CHAIN_RUN) { chain(p, c); return; }
  float r1 = fx_unit(p.seed, 61u), r2 = fx_unit(p.seed, 62u);
  float size = p.size, hide = 1.0, streak = 0.0;
  vec3 tint = p.color, glow = vec3(0);
  if (p.kind == SAW_SPARK) {
    // White-hot at first, then yellow, orange and dark red.
    float hot = p.life * (p.a == 1u ? 1.05 : 0.88) + 0.12 * r1;
    vec3 c0 = fx_heat(hot);
    if (p.a == 1u) c0 = mix(c0, vec3(1.0, 0.93, 0.82) * max3(c0), 0.55 * smoothstep(0.62, 1.05, hot));
    glow = c0 * p.glow;
    streak = p.a == 1u ? 0.020 : 0.015;
    hide = 0.0;
  } else if (p.kind == SAW_DROP) {
    streak = 0.018; hide = 0.96 * smoothstep(0.0, 0.12, p.life);
  } else if (p.kind == SAW_CHIP) {
    hide = smoothstep(0.0, 0.15, p.life); streak = 0.003;
  } else {
    hide = uintBitsToFloat(p.a) * smoothstep(0.0, 0.6, p.life) * smoothstep(1.0, 0.90, p.life);
  }
  float z = max(dot(p.pos - F.eye, F.fwd), 0.01);
  // What flies right past the eye would cover half of the picture: smaller and fainter there.
  if (p.kind == SAW_DROP || p.kind == SAW_CHIP) {
    size = min(size, (p.kind == SAW_DROP ? 0.013 : 0.024) * z);
    hide *= smoothstep(4.0, 14.0, z);
    streak *= smoothstep(4.0, 26.0, z);
  } else if (p.kind == SAW_SPARK) {
    size = min(size, 0.0045 * z);
    streak *= smoothstep(2.0, 40.0, z);
    glow *= smoothstep(3.0, 14.0, z);
  }
  float px = 2.0 * F.tan_y * z / float(F.size.y);
  float grown = max(size, (p.kind == SAW_SPARK ? 1.05 : 0.8) * px);
  float thin = size / grown;
  // A spark keeps more of its light than its size says: that is what makes it sparkle.
  hide *= thin * thin; glow *= p.kind == SAW_SPARK ? mix(thin, 1.0, 0.12) : thin * thin;
  size = grown;

  vec3 back = p.dir * streak;
  float len = min(length(back), 60.0 * size) * 0.5;
  vec3 to = normalize(p.pos - F.eye);
  vec3 along = len > 0.01 * size ? normalize(back) : F.up;
  vec3 side = cross(to, along);
  float sl = length(side);
  side = sl > 0.05 ? side / sl : F.right;
  vec3 up = cross(side, to);
  float seen = len * sqrt(max(0.0, 1.0 - sq(dot(along, to))));
  if (p.kind == SAW_SPARK) glow *= mix(1.0, size / (size + seen), 0.35);
  vec3 pos = p.pos + side * (c.x * size) + up * (c.y * (size + seen) - seen);
  gl_Position = to_clip(pos);
  o_z = dot(pos - F.eye, F.fwd);
  o_uv = vec3(c.x, c.y * (1.0 + seen / size), seen / size);
  vec3 lit = p.kind == SAW_SPARK ? vec3(0) : fx_light(p.pos, p.b, 0.0);
  o_air = fx_fog(p.pos);
  o_color = vec4(tint * lit, hide);
  float turn = 6.2832 * (r1 + F.time * (1.0 + 5.0 * r2) * (p.a == 1u ? 1.6 : 1.0));
  o_glow = vec4(glow, turn);
}
