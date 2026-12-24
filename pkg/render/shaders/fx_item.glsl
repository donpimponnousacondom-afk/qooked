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

uint fx_hash(uint a, uint b) { return pcg(a ^ pcg(b)); }
float fx_unit(uint a, uint b) { return float(fx_hash(a, b) >> 8) * (1.0 / 16777216.0); }

// Colour of hot soot at 0 (dark red) .. 1 (yellow white), brightness included, 1.0 at the top.
vec3 fx_heat(float t) {
  t = clamp(t, 0.0, 1.0);
  return vec3(1.0, 0.62, 0.30) * vec3(pow(t, 1.6), pow(t, 2.9), pow(t, 5.0));
}

// Light that falls on a small ball or a puff at p from all sides, irradiance / pi. Lamps cast no shadows here.
vec3 fx_light(vec3 p) {
  vec3 sum = F.sky_average * 0.05, L;
  float d;
  if (F.map_lights == 0u) sum += vec3(0.12);
  uvec2 list = F.light_dim.x == 0u ? uvec2(0) : light_list(p, vec3(0));
  for (uint i = 0u; i < min(list.y, 24u); i++) sum += light_arrives(F.lights.at[F.light_items.at[list.x + i]], p, L, d) * 0.4;
  for (uint i = F.map_lights; i < F.num_lights; i++) sum += light_arrives(F.lights.at[i], p, L, d) * 0.5;
  return sum;
}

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
