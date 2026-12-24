#version 460
#extension GL_GOOGLE_include_directive : require
// An explosion as a small cloud that a ray walks through: a fireball that swells, tears and cools, and the smoke that it leaves.
#include "common.glsl"
#include "fx_struct.glsl"
FX_PUSH
#include "view.glsl"
#include "fx_item.glsl"
#include "noise.glsl"
layout(location = 0) in vec2 i_uv;
layout(location = 1) in float i_z;
layout(location = 2) flat in uint i_i;
layout(location = 3) flat in vec4 i_air;
layout(location = 4) flat in vec3 i_light;
layout(location = 0) out vec4 o;

void main() {
  FxItem p = pc.items.at[i_i];
  ivec2 px = ivec2(gl_FragCoord.xy);
  float age = p.glow;                              // seconds since it went off
  vec3 ray = view_ray(px_uv(px));
  float k = length(ray);
  vec3 dir = ray / k, to = F.eye - p.pos;
  float b = dot(to, dir), det = b * b - dot(to, to) + p.size * p.size;
  if (det <= 0.0) discard;
  float t0 = max(-b - sqrt(det), 2.0), t1 = -b + sqrt(det);
  t1 = min(t1, FETCH(F.img.gb_viewz, px).r * k);
  float front = F.img.fr_viewz != 0 ? FETCH(F.img.fr_viewz, px).r * k : 1e9;
  if (t1 <= t0) discard;

  // The ball's own radius: most of it within a tenth of a second, then slowly on.
  float R = p.size * (0.72 * (1.0 - exp(-age * 17.0)) + 0.24 * (1.0 - exp(-age * 1.8)));
  float cool = smoothstep(0.0, 0.62, age), torn = smoothstep(0.12, 1.45, age);
  vec3 off = vec3(fx_unit(p.seed, 1u), fx_unit(p.seed, 2u), fx_unit(p.seed, 3u));
  vec3 rise = vec3(0, 0, 1) * age * 13.0;          // hot gas goes up
  float turn = (fx_unit(p.seed, 4u) - 0.5) * 1.6 * age, ct = cos(turn), st = sin(turn);

  const int STEPS = F.quality >= 3u ? 28 : F.quality == 0u ? 14 : 20;
  float dt = (t1 - t0) / float(STEPS), t = t0 + dt * blue(px, 5u).x;
  vec3 sum = vec3(0);
  float left = 1.0;
  for (int i = 0; i < STEPS; i++, t += dt) {
    vec3 q = (F.eye + dir * t - p.pos - rise) / R;
    q.xy = mat2(ct, st, -st, ct) * q.xy;
    float r = length(q);
    if (r > 1.45) continue;
    vec4 big = fx_noise(q * 0.17 + off + vec3(0, 0, -age * 0.10));
    vec4 fine = fx_noise(q * 0.42 + off.yzx + (big.rga - 0.5) * 0.20 + vec3(0, 0, -age * 0.22));
    float lumps = big.g * 0.55 + fine.g * 0.55 + (fine.r - 0.5) * 0.7;
    float d = 1.02 - r + (lumps - 0.62) * 1.05 - torn * 0.72;
    if (d <= 0.0) continue;
    float body = smoothstep(0.0, 0.22, d);
    // Heat: the middle keeps it longest, cracks between the lumps show it, the skin goes dark first.
    float skin = smoothstep(0.55, 0.0, d) * smoothstep(0.03, 0.22, age);
    float heat = 1.12 - 1.35 * cool - 0.38 * r * (0.3 + cool) + (fine.r - 0.5) * 1.25 - (big.a - 0.5) * 0.7 - 0.55 * skin;
    heat = clamp(heat, 0.0, 1.0);
    vec3 fire = fx_heat(heat) * (13.0 * exp(-age * 4.0) + 3.2) * smoothstep(0.95, 0.35, age);
    // Smoke shades itself from above and glows from the fire inside.
    float over = fx_noise((q + vec3(0, 0, 0.35)) * 0.17 + off + vec3(0, 0, -age * 0.10)).g;
    float shade = clamp(1.25 - 1.3 * over + 0.45 * q.z, 0.25, 1.2);
    vec3 glowing = vec3(1.0, 0.30, 0.07) * 3.0 * exp(-age * 4.5) * exp(-1.8 * r);
    vec3 smoke = vec3(0.115, 0.105, 0.098) * (i_light * shade + glowing);
    float thick = mix(0.085, 0.030, smoothstep(0.1, 0.7, age)) * (1.0 - smoothstep(0.45, 1.25, age));
    float hot = smoothstep(0.25, 0.7, heat);
    float a = 1.0 - exp(-body * thick * dt * mix(1.0, 1.35, hot));
    vec3 c = smoke + fire;
    if (t > front) a *= 1.0 - FETCH(F.img.fr_color, px).a;
    a *= clamp((t1 - t) / 6.0 + 0.15, 0.0, 1.0) * smoothstep(2.0, 22.0, t);
    sum += left * a * c;
    left *= 1.0 - a;
    if (left < 0.02) break;
  }
  // The sprite of 1996 was gone after 0.6 s. Whoever stands behind the smoke must stay in sight from then on.
  float most = mix(1.0, 0.35, smoothstep(0.45, 0.70, age)) * (1.0 - smoothstep(0.75, 1.2, age));
  sum *= most;
  float hide = (1.0 - left) * most;
  if (hide < 0.002) discard;
  o = vec4(sum * i_air.a + i_air.rgb * hide, hide);
}
