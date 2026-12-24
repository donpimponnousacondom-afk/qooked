#version 460
#extension GL_GOOGLE_include_directive : require
// Particles: two triangles for each, facing the eye, stretched along the way they fly. Light and fog are worked out here, once for each corner.
#include "common.glsl"
#include "fx_struct.glsl"
FX_PUSH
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
  // The game lets the bits of a hit only fall, all alike. Here they fly apart; what hits a wall also throws up dust.
  uint kind = p.kind;
  if (kind == FX_SPARK && r1 < 0.3 && p.color.b <= p.color.r * 1.2) kind = FX_DOT;
  if ((kind == FX_SPARK || kind == FX_BLOOD || kind == FX_DOT) && dot(p.dir, p.dir) < 3600.0) {
    float cz = 2.0 * r2 - 1.0, ca = 6.2832 * r3, cr = sqrt(max(0.0, 1.0 - cz * cz));
    vec3 fly = vec3(cr * cos(ca), cr * sin(ca), cz) * (kind == FX_SPARK ? 40.0 + 150.0 * r1 * r1 : kind == FX_BLOOD ? 20.0 + 50.0 * r1 : 12.0);
    float run = 0.22 * (age + 0.08);
    p.pos += fly * run - vec3(0, 0, 220.0 * run * run);
    p.dir += fly - vec3(0, 0, 440.0 * run);
  }
  switch (kind) {
  case FX_FIRE: {                                  // fast ones are embers, slow ones the puffs of flame behind a rocket
    float fast = smoothstep(15.0, 60.0, length(p.dir));
    size *= mix(3.6 + 6.0 * age + 2.0 * r1, 0.45 + 0.9 * r1 * r1, fast);
    streak = 0.022 * fast; hide = mix(0.30 * p.life, 0.12, fast); core = 0.7 * fast;
    glow = mix(1.5 * p.life * p.life * p.life, 9.0 * p.life, fast) * (0.5 + r2);
    tint = mix(p.color, fx_heat(0.35 + 0.6 * p.life), 0.75);
    break;
  }
  case FX_BLOOD:                                   // drops, and a mist between them
    if (r1 < 0.22) { size *= 3.4 + 4.0 * age + 2.0 * r2; hide = 0.26 * smoothstep(0.0, 0.5, p.life); streak = 0.02; }
    else { size *= 0.36 + 0.64 * r2 * r2; hide = 0.95 * smoothstep(0.0, 0.3, p.life); streak = 0.045; core = 1.0; }
    tint = mix(p.color, vec3(0.30, 0.010, 0.007), 0.7);
    break;
  case FX_SPARK:
    size *= 0.16 + 0.16 * r1;
    streak = 0.06; hide = 0.1; glow = 30.0 * p.life * (0.4 + r2); core = 1.0;
    if (p.color.b <= p.color.r * 1.2) tint = fx_heat(0.55 + 0.45 * p.life);
    break;
  case FX_SMOKE:
    size *= 3.0 + 6.0 * age * (0.6 + 0.8 * r1); hide = 0.36 * smoothstep(0.0, 0.8, p.life) * smoothstep(0.0, 0.08, age + 0.03);
    tint = mix(p.color, vec3(0.32, 0.30, 0.28), 0.5);
    break;
  case FX_SLIME:
    size *= 0.7 + 0.8 * r1; hide = 0.8 * smoothstep(0.0, 0.3, p.life); glow = 0.7 * p.life; streak = 0.02; core = 1.0;
    break;
  case FX_MAGIC: {                                 // glitter, and soft balls of light between it
    bool ball = r1 < 0.16;
    size *= ball ? 5.0 + 5.0 * r3 : 0.6 + 1.1 * r3 * r3; hide = 0.03; streak = ball ? 0.0 : 0.014; core = ball ? 0.0 : 0.6;
    glow = (ball ? 0.45 : 9.0) * p.life * (0.4 + r2) * (0.65 + 0.35 * sin(F.time * (20.0 + 25.0 * r3) + 6.28 * r2));
    float grey = 1.0 - (max3(p.color) - min3(p.color)) / max(max3(p.color), 1e-3);
    tint = mix(p.color / max(max3(p.color), 0.05), vec3(0.42, 0.55, 1.25) + 0.35 * vec3(r3, 0.0, 0.0), grey);
    break;
  }
  case FX_TRAIL:
    size *= 1.0 + 2.6 * p.life * (0.5 + r1); hide = 0.05; glow = 2.6 * p.life * p.life; core = 0.25; streak = 0.02;
    tint = p.color / max(max3(p.color), 0.05);
    break;
  case FX_SNOW:
    size *= 0.5; hide = 0.85 * smoothstep(0.0, 0.2, p.life); streak = 0.008;
    break;
  default:                                         // chips and dust that a shot knocks out of a wall
    if (r1 < 0.2) { size *= 3.0 + 7.0 * age; hide = 0.42 * p.life; }
    else { size *= 0.45 + 0.5 * r2; hide = 0.9 * smoothstep(0.0, 0.2, p.life); core = 1.0; streak = 0.015; }
    tint = mix(p.color, vec3(0.30, 0.27, 0.23), 0.6);
  }
  glow += p.glow;

  // Never thinner than a pixel: wider and fainter instead, so that nothing flickers.
  float z = max(dot(p.pos - F.eye, F.fwd), 0.01);
  float px = 2.0 * F.tan_y * z / float(F.size.y);
  // Blood on the eye itself would cover half the picture, a point of 1996 did not.
  if (kind == FX_BLOOD || kind == FX_SMOKE) hide *= smoothstep(8.0, 44.0, z);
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
  vec3 lit = hide > 0.0 && glow < 4.0 ? fx_light(p.pos, p.b, 0.0) : vec3(0);
  // The particles of 1996 needed no light. A hit must not vanish in a dark room.
  if (hide > 0.0 && glow < 4.0) lit = max(lit, vec3(kind == FX_BLOOD ? 0.70 : kind == FX_SLIME ? 0.60 : kind == FX_SMOKE ? 0.03 : 0.10));
  // And the flash of the own gun must not turn blood into neon.
  if (kind == FX_BLOOD) lit *= min(1.0, 0.9 / max(max3(lit), 1e-3));
  o_air = fx_fog(p.pos);
  o_color = vec4(tint * lit, hide);
  o_glow = vec4(tint * glow, core);
  o_id = uvec2(kind, p.seed);
  o_life = p.life;
}
