#version 460
#extension GL_GOOGLE_include_directive : require
// Lightning, glows, muzzle flashes, flames behind rockets, sprites, bubbles, and the shimmer of powerups.
#include "common.glsl"
#include "fx_struct.glsl"
FX_PUSH
#include "view.glsl"
#include "fx_item.glsl"
layout(location = 0) in vec2 i_uv;
layout(location = 1) in float i_z;
layout(location = 2) flat in uint i_i;
layout(location = 3) flat in vec4 i_air;
layout(location = 4) flat in vec3 i_light;
layout(location = 0) out vec4 o;

// The gun in the hands, or a player, wrapped in light: strong at the rims, with veins that run over it.
vec4 aura(FxItem p, ivec2 px) {
  bool gun = p.a == 1u;
  uint flag = gun ? GB_GUN : GB_MODEL;
  float z = FETCH(F.img.gb_viewz, px).r;
  uint fl = uint(FETCH(F.img.gb_surface, px).a * 255.0 + 0.5);
  bool on = (fl & flag) != 0 && (gun || ((fl & GB_GUN) == 0 && distance(px_pos(px, z), p.pos) < p.size));
  float beat = 0.8 + 0.2 * sin(F.time * 5.0);
  if (on) {
    vec3 n = oct_decode(FETCH(F.img.gb_normal, px).xy), at = px_pos(px, z);
    vec3 v = normalize(F.eye - at);
    float rim = pow(1.0 - clamp(dot(n, v), 0.0, 1.0), 2.5);
    vec3 q = gun ? vec3(dot(at - F.eye, F.right), dot(at - F.eye, F.up), dot(at - F.eye, F.fwd)) : at - p.pos;
    float vein = smoothstep(0.70, 0.98, fx_noise(q * 0.035 + vec3(0, F.time * 0.05, -F.time * 0.22)).b);
    return vec4(p.color * p.glow * beat * (gun ? 0.015 + 0.55 * rim + 0.8 * vein * (0.08 + rim) : 0.06 + 1.0 * rim + 1.4 * vein * (0.2 + rim)), 0.0);
  }
  float near = 0.0;
  float reach = float(F.size.y) * (gun ? 0.014 : clamp(3.0 / (F.tan_y * p.size + distance(p.pos, F.eye)), 0.003, 0.02));
  for (int k = 0; k < 12; k++) {
    float a = 2.399963 * float(k), r = sqrt((float(k) + 0.5) / 12.0);
    ivec2 s = clamp(px + ivec2(vec2(cos(a), sin(a)) * r * reach), ivec2(0), ivec2(F.size) - 1);
    uint f2 = uint(FETCH(F.img.gb_surface, s).a * 255.0 + 0.5);
    if ((f2 & flag) != 0 && (gun || distance(px_pos(s, FETCH(F.img.gb_viewz, s).r), p.pos) < p.size)) near += 1.0 / 12.0;
  }
  if (near == 0.0 || (!gun && z < dot(p.pos - F.eye, F.fwd) - p.size)) return vec4(0);
  float n = fx_noise(vec3(vec2(px) / float(F.size.y) * 2.0, F.time * 0.3)).r;
  return vec4(p.color * p.glow * beat * near * near * (0.5 + n), 0.0);
}

// Over how many units it fades where it touches a surface.
float softness(FxItem p) {
  return p.kind == FX_HALO ? p.size : p.kind == FX_GLOW ? p.size * 0.5 : p.kind == FX_STAR ? 8.0 : p.kind == FX_JET ? 3.0
       : p.kind == FX_PICTURE ? max(2.0, 0.25 * length(p.dir)) : p.kind == FX_CORE || p.kind == FX_BUBBLE ? 2.0 : 6.0;
}

// No `discard`, and the images that everybody needs come first: see fx_saw.frag.
void main() {
  FxItem p = pc.items.at[i_i];
  ivec2 px = ivec2(gl_FragCoord.xy);
  o = vec4(0);
  float shown = fx_visible(px, i_z, softness(p));
  float r = length(i_uv);
  vec3 add = vec3(0), lit = vec3(0);
  float a = 0.0;
  switch (p.kind) {
  case FX_CORE: {                                  // white heart, coloured skin
    float x = abs(i_uv.x);
    add = p.glow * (vec3(exp(-10.0 * x * x)) * mix(p.color, vec3(1), 0.75) + p.color * 0.35 * sq(max(0.0, 1.0 - x)));
    break;
  }
  case FX_HALO: {
    float x = fx_bloom(min(abs(i_uv.x), 1.0));
    float n = fx_noise(vec3(p.pos * 0.01 + i_uv.y * 0.05) + F.time * 0.9).r;
    add = p.color * p.glow * x * (0.4 + 1.2 * n) * smoothstep(0.0, 1.0, p.life) * i_light.x;
    break;
  }
  case FX_GLOW:
    if (r >= 1.0) return;
    add = p.color * p.glow * fx_bloom(r);
    break;
  case FX_STAR: {                                  // hot gas that shoots out in a few tongues
    if (r >= 1.0) return;
    float an = atan(i_uv.y, i_uv.x), k = 0.0;
    vec4 puff = fx_noise(vec3(i_uv * 0.55, float(p.seed & 255u) * 0.071));
    uint n = 5u + p.seed % 4u;
    for (uint t = 0u; t < n; t++) {
      float at = (float(t) + 0.8 * fx_unit(p.seed, 10u + t)) * 2.0 * PI / float(n) + (puff.a - 0.5) * 1.1 * r;
      float d = abs(mod(an - at + PI, 2.0 * PI) - PI);
      float len = 0.30 + 0.70 * sq(fx_unit(p.seed, 20u + t)), rest = max(0.0, 1.0 - r / len);
      float off = r * sin(min(d, 1.57)) / (0.05 + 0.13 * rest);          // from the middle line of the tongue
      k += exp(-off * off) * rest * sqrt(rest) * step(d, 1.57);
    }
    k = k * (0.25 + 1.5 * puff.r * puff.g * 1.6) + 1.3 * exp(-38.0 * r * r);
    k *= p.life;
    add = p.color * mix(fx_heat(k), vec3(k), 0.25) * p.glow;
    break;
  }
  case FX_JET: {                                   // y -1 at the nozzle, 1 at the tip of the flame
    float y = i_uv.y * 0.5 + 0.5, x = i_uv.x;
    vec4 n = fx_noise(vec3(x * 0.10 + float(p.seed & 63u) * 0.17, y * 0.45 - F.time * 4.5, F.time * 0.9));
    float w = mix(0.30, 0.95, sqrt(y)) * (1.0 - y * y * 0.65);
    float body = 1.0 - abs(x + (n.a - 0.5) * 0.9 * y) / w;
    float k = clamp(body * 1.5 + (n.r - 0.62) * 2.2 * y, 0.0, 1.0) * (1.0 - smoothstep(0.35, 1.0, y + (n.g - 0.5) * 0.4));
    float t = clamp(k * (1.25 - 0.9 * y), 0.0, 1.0);
    add = p.color * fx_heat(t) * p.glow + vec3(0.25, 0.45, 1.0) * p.glow * 0.25 * exp(-60.0 * (y * y + 0.15 * x * x));
    a = 0.4 * k * k;
    break;
  }
  case FX_PICTURE: {
    vec2 uv = vec2(0.5 + 0.5 * i_uv.x, 0.5 - 0.5 * i_uv.y);
    vec2 dx = dFdx(uv), dy = dFdy(uv);
    if (p.a == 0u) return;
    Material m = F.materials.at[p.a];
    vec4 c = textureGrad(S2D(m.albedo, ANISO_REPEAT), uv, dx, dy);
    float edge = smoothstep(0.15, 0.85, c.a) * min(1.0, 8.0 * min(min(uv.x, uv.y), min(1.0 - uv.x, 1.0 - uv.y)) / max(1e-3, 1.0));
    float g = textureGrad(S2D(m.surface, LINEAR_CLAMP), uv, dx, dy).z;
    a = edge * p.life;
    lit = to_linear(c.rgb) * i_light;
    add = to_linear(c.rgb) * (m.glow * g + p.glow) * a;
    break;
  }
  case FX_BUBBLE: {                                // a thin film: rim, sky in it, a glint
    if (r >= 1.0) return;
    float w = 0.04 * sin(F.time * 7.0 + float(p.seed & 63u));
    vec2 b = i_uv * vec2(1.0 + w, 1.0 - w);
    float rr = dot(b, b);
    if (rr >= 1.0) return;
    vec3 n = F.right * b.x + F.up * b.y - F.fwd * sqrt(1.0 - rr);
    vec3 see = reflect(normalize(p.pos - F.eye), n);
    float f = 0.03 + 0.97 * pow(1.0 - sqrt(1.0 - rr), 3.0);
    f *= smoothstep(1.0, 0.94, rr);
    vec3 film = 0.75 + 0.25 * cos(6.28 * (vec3(0.0, 0.33, 0.67) + 1.5 * rr + 0.2 * b.y));
    vec3 sky = F.img.env != 0 ? textureLod(SCUBE(F.img.env, LINEAR_CLAMP), see, 0.3 * float(max(F.img.env_mips, 1u) - 1u)).rgb : F.sky_average;
    add = f * film * (i_light * 1.3 + 0.25 * sky) + 6.0 * i_light * smoothstep(0.12, 0.0, length(b - vec2(-0.38, 0.42)));
    a = 0.35 * f;
    break;
  }
  case FX_AURA: {
    vec4 c = aura(p, px);
    if (max3(c.rgb) <= 0.0) return;
    o = vec4(c.rgb, 0.12 * min(max3(c.rgb), 1.0));
    return;
  }
  }
  if (shown <= 0.0) return;
  a *= shown;
  add *= shown;
  o = vec4((lit * a + add) * i_air.a + i_air.rgb * a, clamp(a + 0.2 * min(max3(add), 1.0), 0.0, 1.0));
}
