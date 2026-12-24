#version 460
#extension GL_GOOGLE_include_directive : require
// What a mark does to the surface below it: colour, roughness, heat, dents. fx_mark_apply.comp puts it into the gb_ images.
#include "common.glsl"
#include "fx_struct.glsl"
FX_PUSH
#include "view.glsl"
#include "fx_item.glsl"
layout(location = 0) flat in uint i_i;
layout(location = 1) flat in vec3 i_x;
layout(location = 2) flat in vec3 i_y;
layout(location = 0) out vec4 o_color;     // display colour times cover, cover
layout(location = 1) out vec4 o_surface;   // roughness times cover, metal times cover, heat, cover
layout(location = 2) out vec4 o_tilt;      // added to the normal, in the world

// How deep the wall is at a place of a bullet hole: -1 in the pit, a raised ragged rim, 0 outside.
float pit(vec2 p, uint seed) {
  float a = atan(p.y, p.x), r = length(p);
  float rag = fx_noise(vec3(cos(a), sin(a), float(seed & 255u) * 0.13) * 0.21).r - 0.5;
  r *= 1.0 + 0.9 * rag;
  return -smoothstep(0.36, 0.14, r) + 0.35 * smoothstep(0.80, 0.45, r) * smoothstep(0.30, 0.42, r);
}

void main() {
  FxItem p = pc.items.at[i_i];
  ivec2 px = ivec2(gl_FragCoord.xy);
  float z = FETCH(F.img.gb_viewz, px).r;
  uint fl = uint(FETCH(F.img.gb_surface, px).a * 255.0 + 0.5);
  if (z >= SKY_Z * 0.5 || (fl & (GB_GUN | GB_MODEL | GB_LIQUID)) != 0) discard;
  vec3 at = px_pos(px, z) - p.pos;
  if (abs(dot(at, p.dir)) > max(1.5, 0.12 * p.size)) discard;
  if (dot(oct_decode(FETCH(F.img.gb_normal, px).zw), p.dir) < 0.6) discard;
  vec2 c = vec2(dot(at, i_x), dot(at, i_y)) / p.size;
  float r = length(c);
  if (r >= 1.0) discard;
  vec3 off = vec3(fx_unit(p.seed, 1u), fx_unit(p.seed, 2u), fx_unit(p.seed, 3u));
  float px_size = z * 2.0 * F.tan_y / float(F.size.y) / p.size;      // a pixel in units of the mark
  vec4 n = fx_noise(vec3(c * 0.45, 0) + off), f = fx_noise(vec3(c * 1.3, 0) + off.zxy);
  vec3 color = vec3(0), tilt = vec3(0);
  float cover = 0.0, rough = 0.9, heat = 0.0;
  if (p.kind == 48u) {                             // soot, thrown outward in streaks, with embers in the middle
    float a = atan(c.y, c.x);
    float streak = fx_noise(vec3(cos(a) * 0.55, sin(a) * 0.55, r * 0.16) + off).r;
    float edge = r * (1.35 - 0.75 * streak) + (n.r - 0.5) * 0.35;
    cover = 0.92 * smoothstep(0.86, 0.10, edge) * smoothstep(1.0, 0.8, r);
    color = mix(vec3(0.10, 0.09, 0.085), vec3(0.045, 0.04, 0.04), smoothstep(0.5, 0.0, r));
    vec4 fine = fx_noise(vec3(c * 3.1, 0.4) + off);
    float crack = smoothstep(0.55, 0.85, fine.r) * smoothstep(0.35, 0.65, f.r);
    heat = p.glow * smoothstep(0.52, 0.0, edge) * clamp(crack + (p.glow - 0.6) * 1.2, 0.0, 1.0);
  } else if (p.kind == 49u) {
    const float e = 0.05;
    float h = pit(c, p.seed);
    vec2 g = (vec2(pit(c + vec2(e, 0), p.seed), pit(c + vec2(0, e), p.seed)) - h) / e;
    float seen = clamp(0.5 / max(px_size, 1e-3) - 0.5, 0.0, 1.0);    // no dents that are smaller than a pixel
    tilt = -(i_x * g.x + i_y * g.y) * 0.35 * seen;
    float dust = smoothstep(1.0, 0.35, r + (f.r - 0.5) * 0.5);
    cover = max(smoothstep(-0.05, -0.55, h) * 0.95, 0.40 * dust);
    color = mix(vec3(0.50, 0.47, 0.43), vec3(0.03, 0.028, 0.026), smoothstep(0.05, -0.45, h));
    heat = p.glow * p.glow * p.glow * smoothstep(-0.25, -0.9, h) * 0.8;
  } else if (p.kind == 51u) {                      // a saw: a groove with ragged lips, hot while it is new
    float half_len = length(p.color);
    vec2 u = c * p.size;                           // units: across, along
    float wob = (fx_noise(vec3(0.0, u.y * 0.11, 0.4) + off).r - 0.5) * 0.5;
    float x = u.x + wob, end = max(abs(u.y) - half_len + 1.0, 0.0);
    float wide = 0.72 + 0.35 * (fx_noise(vec3(0.3, u.y * 0.35, 0.1) + off).g - 0.5);
    float d = length(vec2(x, end)) / wide, unit = px_size * p.size;
    float seen = clamp(1.4 / max(unit, 1e-3) - 0.4, 0.0, 1.0);
    float groove = smoothstep(1.0, 0.45, d), lip = smoothstep(1.9, 1.15, d + (f.r - 0.5) * 0.8) * (1.0 - groove);
    // Teeth leave lines along the way; dust or shavings lie around.
    float comb = 0.5 + 0.5 * sin(u.y * 9.0 + 5.0 * f.g);
    float dust = smoothstep(5.0, 0.8, length(vec2(x, end)) + (f.r - 0.5) * 4.0);
    bool steel = p.a == 1u, wood = p.a == 2u;
    vec3 fresh = steel ? vec3(0.72, 0.72, 0.74) : wood ? vec3(0.70, 0.55, 0.36) : vec3(0.60, 0.57, 0.53);
    cover = max(max(groove * 0.97, lip * 0.75), dust * (steel ? 0.10 : 0.34));
    color = mix(fresh * mix(0.8, 1.0, lip), vec3(0.035, 0.03, 0.028) * (1.0 + comb), groove);
    rough = steel ? mix(0.35, 0.8, groove) : 0.92;
    tilt = i_x * sign(x) * (-0.9 * smoothstep(0.1, 0.6, d) * smoothstep(1.15, 0.8, d) + 0.5 * lip) * seen;
    heat = wood ? 0.0 : p.glow * p.glow * (steel ? 1.0 : 0.75) * smoothstep(1.0, 0.2, d) * (0.55 + 0.45 * comb);
  } else {                                         // blood: a splash with fingers, drops around it, streams on walls
    float dry = p.glow;
    float a = atan(c.y, c.x);
    float finger = fx_noise(vec3(cos(a) * 0.62, sin(a) * 0.62, 0.3) + off).r;
    float body = 0.50 * (0.70 + 0.55 * finger) - r + (n.r - 0.5) * 0.55 + (f.r - 0.5) * 0.35;
    float drops = 0.0;
    for (uint k = 0u; k < 7u; k++) {
      float da = 6.2832 * fx_unit(p.seed, 30u + k), dr = 0.45 + 0.45 * fx_unit(p.seed, 40u + k), ds = 0.03 + 0.06 * sq(fx_unit(p.seed, 50u + k));
      drops = max(drops, 1.0 - length((c - vec2(cos(da), sin(da)) * dr) / ds));
    }
    if (abs(p.dir.z) < 0.7) for (uint k = 0u; k < 5u; k++) {
      float x = (fx_unit(p.seed, 60u + k) - 0.5) * 0.7, len = (0.25 + 0.65 * fx_unit(p.seed, 70u + k)) * smoothstep(0.0, 0.35, dry);
      float w = 0.022 + 0.02 * fx_unit(p.seed, 80u + k), wob = (fx_noise(vec3(x, c.y * 0.4, 0.5) + off).r - 0.5) * 0.12;
      float y = clamp(c.y, -len, 0.0);
      drops = max(drops, 1.0 - length(vec2(c.x - x - wob, (c.y - y) * 0.8)) / (w * (c.y < -len + 0.05 ? 1.5 : 1.0)));
    }
    float wet = max(smoothstep(-0.02, 0.05, body), smoothstep(0.0, 0.5, drops));
    float thick = max(clamp(body * 5.0, 0.0, 1.0), clamp(drops, 0.0, 1.0));
    cover = wet * mix(0.80, 0.96, thick);
    color = mix(vec3(0.40, 0.035, 0.025), vec3(0.20, 0.014, 0.012), thick) * mix(1.0, 0.62, dry);
    rough = mix(0.58, 0.75, dry);                  // smoother blood mirrors lamps and looks like milk
    tilt = -(i_x * c.x + i_y * c.y) * 0.25 * wet * (1.0 - thick);
  }
  cover *= p.life;
  if (cover < 0.004 && heat < 0.004) discard;
  o_color = vec4(color * cover, cover);
  o_surface = vec4(rough * cover, 0.0, heat, cover);
  o_tilt = vec4(tilt * p.life, 0.0);
}
