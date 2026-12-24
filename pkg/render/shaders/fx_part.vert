#version 460
#extension GL_GOOGLE_include_directive : require
// Particles: two triangles for each, facing the eye, stretched along the way they fly. Light and fog are worked out here, once for each corner.
#include "common.glsl"
#include "fx_struct.glsl"
PUSH(FxItems items;)
#include "view.glsl"
#include "fx_item.glsl"

layout(location = 0) out vec3 o_uv;                // xy -1..1 over the round part, z how much longer than wide it is
layout(location = 1) flat out vec4 o_color;        // rgb light it sends to the eye, a how much it hides
layout(location = 2) flat out vec4 o_glow;         // rgb light of its own, a share of the core
layout(location = 3) out float o_z;
layout(location = 4) flat out uvec2 o_id;          // kind, seed
layout(location = 5) flat out vec4 o_air;          // fog between the eye and it
layout(location = 6) flat out float o_life;

const vec2 CORNER[6] = vec2[6](vec2(-1, -1), vec2(1, -1), vec2(1, 1), vec2(-1, -1), vec2(1, 1), vec2(-1, 1));

void main() {
  FxItem p = pc.items.at[gl_VertexIndex / 6];
  vec2 c = CORNER[gl_VertexIndex % 6];
  float r1 = fx_unit(p.seed, 1u), r2 = fx_unit(p.seed, 2u), r3 = fx_unit(p.seed, 3u);
  float age = 1.0 - p.life;
  float size = p.size, hide = 1.0, glow = 0.0, streak = 0.0, core = 0.0;
  vec3 tint = p.color;
  switch (p.kind) {
  case FX_FIRE:                                    // embers: a few big and soft, most small and hot
    size *= 0.45 + 0.9 * r1 * r1;
    streak = 0.022; hide = 0.12; glow = 9.0 * p.life * (0.5 + r2); core = 0.7;
    tint = mix(p.color, fx_heat(0.35 + 0.6 * p.life), 0.75);
    break;
  case FX_BLOOD:                                   // drops, and a mist between them
    if (r1 < 0.22) { size *= 2.4 + 2.5 * age + 1.5 * r2; hide = 0.34 * smoothstep(0.0, 0.5, p.life); streak = 0.01; }
    else { size *= 0.35 + 0.75 * r2 * r2; hide = 0.95 * smoothstep(0.0, 0.15, p.life); streak = 0.03; core = 1.0; }
    tint = mix(p.color, vec3(0.30, 0.008, 0.006), 0.7);
    break;
  case FX_SPARK:
    size *= 0.16 + 0.16 * r1;
    streak = 0.035; hide = 0.1; glow = 30.0 * p.life * (0.4 + r2); core = 1.0;
    tint = mix(p.color, fx_heat(0.55 + 0.45 * p.life), 0.8);
    break;
  case FX_SMOKE:
    size *= 2.2 + 5.0 * age * (0.6 + 0.8 * r1); hide = 0.30 * smoothstep(0.0, 0.8, p.life) * smoothstep(0.0, 0.08, age + 0.03);
    tint = mix(p.color, vec3(0.32, 0.30, 0.28), 0.5);
    break;
  case FX_SLIME:
    size *= 0.7 + 0.8 * r1; hide = 0.8 * smoothstep(0.0, 0.3, p.life); glow = 0.7 * p.life; streak = 0.02; core = 1.0;
    break;
  case FX_MAGIC:
    size *= 0.5 + 0.9 * r1 * r1; hide = 0.05; glow = 7.0 * p.life * (0.4 + r2); core = 0.6; streak = 0.012;
    glow *= 0.65 + 0.35 * sin(F.time * (20.0 + 25.0 * r3) + 6.28 * r2);
    break;
  case FX_TRAIL:
    size *= 0.6 + 1.3 * p.life * (0.5 + r1); hide = 0.08; glow = 5.0 * p.life * p.life; core = 0.5; streak = 0.01;
    break;
  case FX_SNOW:
    size *= 0.5; hide = 0.85 * smoothstep(0.0, 0.2, p.life); streak = 0.008;
    break;
  default:                                         // chips and dust that a shot knocks out of a wall
    if (r1 < 0.35) { size *= 1.5 + 5.0 * age; hide = 0.30 * p.life; }
    else { size *= 0.45 + 0.4 * r2; hide = 0.9 * smoothstep(0.0, 0.2, p.life); core = 1.0; streak = 0.015; }
    tint = mix(p.color, vec3(0.30, 0.27, 0.23), 0.6);
  }
  glow += p.glow;

  // Never thinner than a pixel: wider and fainter instead, so that nothing flickers.
  float z = max(dot(p.pos - F.eye, F.fwd), 0.01);
  float px = 2.0 * F.tan_y * z / float(F.size.y);
  float grown = max(size, 0.8 * px);
  float thin = size / grown;
  hide *= thin * thin; glow *= thin * thin;
  size = grown;

  vec3 back = p.dir * streak;
  float len = min(length(back), 40.0 * size) * 0.5;
  vec3 to = normalize(p.pos - F.eye);
  vec3 along = len > 0.01 * size ? normalize(back) : F.up;
  vec3 side = cross(to, along);
  float sl = length(side);
  side = sl > 0.05 ? side / sl : F.right;
  vec3 up = cross(side, to);                       // what one sees of `along`
  float seen = len * sqrt(max(0.0, 1.0 - sq(dot(along, to))));
  glow *= mix(1.0, size / (size + seen), 0.6);     // the same light spread over a longer streak
  float r = size * 1.0;
  vec3 pos = p.pos + side * (c.x * r) + up * (c.y * (r + seen) - seen);

  gl_Position = to_clip(pos);
  o_z = dot(pos - F.eye, F.fwd);
  o_uv = vec3(c.x, c.y * (1.0 + seen / r), seen / r);
  vec3 lit = hide > 0.0 && glow < 4.0 ? fx_light(p.pos) : vec3(0);
  o_air = vec4(0, 0, 0, 1);
  if (F.img.fog != 0) {
    vec3 at = project(p.pos);
    o_air = textureLod(S3D(F.img.fog, LINEAR_CLAMP), vec3(at.xy, fog_slice(at.z)), 0.0);
  }
  o_color = vec4(tint * lit, hide);
  o_glow = vec4(tint * glow, core);
  o_id = uvec2(p.kind, p.seed);
  o_life = p.life;
}
