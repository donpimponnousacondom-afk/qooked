// One thing that flies, burns or sparks, as effects.blood writes it (FxItem), and what all fx_ shaders share.
// Include it after PUSH(FxItems items; ...) with view.glsl before it.
#ifndef FX_ITEM_GLSL
#define FX_ITEM_GLSL
#include "lights.glsl"
#include "fog.glsl"

// 0..8 are the tags of q.PartKind.
#define FX_DOT 0
#define FX_FIRE 1
#define FX_BLOOD 2
#define FX_SPARK 3
#define FX_SMOKE 4
#define FX_SLIME 5
#define FX_MAGIC 6
#define FX_TRAIL 7
#define FX_SNOW 8
// Shapes: effects_things.blood says what their fields mean.
#define FX_CORE 16
#define FX_HALO 17
#define FX_GLOW 20
#define FX_STAR 21
#define FX_JET 22
#define FX_PICTURE 23
#define FX_BUBBLE 24
#define FX_AURA 25
#define FX_BOOM 32
#define FX_HEAT 40

uint fx_hash(uint a, uint b) { return pcg(a ^ pcg(b)); }
float fx_unit(uint a, uint b) { return float(fx_hash(a, b) >> 8) * (1.0 / 16777216.0); }

// Colour of hot soot at 0 (dark red) .. 1 (yellow white), brightness included, 1.0 at the top.
vec3 fx_heat(float t) {
  t = clamp(t, 0.0, 1.0);
  return vec3(1.0, 0.62, 0.30) * vec3(pow(t, 1.6), pow(t, 2.9), pow(t, 5.0));
}

// What effects.blood packed: light of the map at the place, irradiance / pi.
vec3 fx_unpack(uint p) { vec3 c = vec3(p & 1023u, (p >> 10) & 1023u, (p >> 20) & 1023u) / 1023.0; return c * c * 8.0; }
// Light that falls on a small ball or a puff at p from all sides, irradiance / pi. `still` is the packed light of the map there.
// Lights closer than `apart` belong to the thing itself and do not count.
vec3 fx_light(vec3 p, uint still, float apart) {
  vec3 sum = fx_unpack(still), L;
  float d;
  for (uint i = F.map_lights; i < F.num_lights; i++) {
    vec3 e = light_arrives(F.lights.at[i], p, L, d);
    if (d > apart) sum += min(e * 0.5, vec3(6.0));
  }
  return sum;
}

vec4 fx_fog(vec3 p) {
  if (F.img.fog == 0) return vec4(0, 0, 0, 1);
  vec3 at = project(p);
  return textureLod(S3D(F.img.fog, LINEAR_CLAMP), vec3(at.xy, fog_slice(at.z)), 0.0);
}
vec4 fx_noise(vec3 p) { return textureLod(S3D(pc.noise, LINEAR_REPEAT), p, 0.0); }

// Light around a small bright thing: strong in the middle, long and faint outside, 0 at r 1.
float fx_bloom(float r) { float w = max(0.0, 1.0 - r * r); return w * w * (1.0 / (1.0 + 30.0 * r * r)); }

// How much of something at view depth z one sees at a pixel: hidden by surfaces, faded over `soft` units where it touches
// them, dimmed by water and glass in front of it, gone right before the eye.
float fx_visible(ivec2 px, float z, float soft) {
  float solid = FETCH(F.img.gb_viewz, px).r;
  float v = clamp((solid - z) / soft, 0.0, 1.0) * smoothstep(1.5, 1.5 + min(soft, 12.0), z);
  if (v > 0.0 && F.img.fr_viewz != 0) {
    float front = FETCH(F.img.fr_viewz, px).r;
    if (z > front) v *= mix(1.0, 1.0 - FETCH(F.img.fr_color, px).a, clamp((z - front) / soft, 0.0, 1.0));
  }
  return v;
}
#endif
