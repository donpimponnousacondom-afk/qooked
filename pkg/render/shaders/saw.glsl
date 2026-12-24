// The chainsaw in the hands (INST_SAW): its chain runs, blood creeps over it, runes and pipes glow with the engine. saw_inst() in
// effects_saw.blood puts the numbers into fields of Inst that the gun does not need. Include it after material.glsl.
#ifndef SAW_GLSL
#define SAW_GLSL
#include "saw_skin.glsl"
#include "saw_flags.glsl"

// Smooth noise 0..1 in the space of the view: the model itself stands still there.
float saw_lump(vec3 p) {
  vec3 i = floor(p), f = p - i;
  f = f * f * (3.0 - 2.0 * f);
  uvec3 u = uvec3(ivec3(i) + 512);
  float s = 0.0;
  for (uint k = 0u; k < 8u; k++) {
    uvec3 c = uvec3(k & 1u, (k >> 1) & 1u, k >> 2);
    vec3 w = mix(1.0 - f, f, vec3(c));
    s += w.x * w.y * w.z * float(pcg(u.x + c.x + pcg(u.y + c.y + pcg(u.z + c.z))) >> 8) / 16777216.0;
  }
  return s;
}

vec2 saw_chain_uv(vec2 uv, Inst i) {
  if (uv.x < SAW_CHAIN.x || uv.y < SAW_CHAIN.y || uv.x > SAW_CHAIN.z || uv.y > SAW_CHAIN.w) return uv;
  uv.x -= fract(uintBitsToFloat(i.part[2]) * SAW_LINKS_PER_TOOTH) * SAW_LINK;
  return uv;
}

void saw_skin(inout Surf s, Inst i, vec2 uv, vec2 dx, vec2 dy, vec3 T, vec3 B, vec3 N, vec3 local) {
  // Along the bar from its root: what HELD_* in pkg/cl/src/saw.blood says.
  float x = dot(local - vec3(23.0, -5.0, -7.4), vec3(0.82595, 0.47686, 0.30071));
  vec2 level = unpackUnorm2x16(i.part[3]) * 4.0;
  float much = uintBitsToFloat(i.part[1]);
  if (much > 0.004 && i.frame != 0u) {
    Surf b = material_sample(F.materials.at[i.frame], uv, dx, dy, T, B, N);
    // It begins at the teeth and creeps back over the engine and the hands.
    float n = 0.62 * saw_lump(local * 0.34) + 0.38 * saw_lump(local * 1.1);
    float k = clamp((much * 1.75 - n * 0.75 - 0.026 * clamp(26.0 - x, 0.0, 34.0)) * 5.0, 0.0, 1.0);
    float red = smoothstep(0.015, 0.09, distance(to_display(b.albedo), to_display(s.albedo))) * k;
    s.albedo = mix(s.albedo, b.albedo, k);
    s.glow = mix(s.glow, b.glow, k);
    s.rough = mix(s.rough, 0.20, red);
    s.metal *= 1.0 - red;
    s.f0 = mix(s.f0, 0.04, red);
    s.n = normalize(mix(s.n, N, 0.5 * red));
  }
  if (x < -9.0) s.glow *= level.y;
  else if (x > 1.0) {                              // a wave of light runs through the runes to the tip
    float hot = clamp(level.x - 0.9, 0.0, 1.2);
    s.glow *= level.x * (0.74 + 0.26 * cos(6.2832 * (F.time * 0.55 - x / 24.0)));
    s.glow = mix(s.glow, vec3(1.0, 0.62, 0.26) * max3(s.glow) * 1.25, 0.6 * hot);
  } else s.glow *= level.x * (0.70 + 0.30 * cos(6.2832 * F.time * 0.55));
}
#endif
