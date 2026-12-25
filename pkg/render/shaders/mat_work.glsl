// What the shaders that make materials (mat_*.comp) share: the job of one texture and its working images.
// The chain: mat_up (palette pixels to a larger picture) - mat_height - mat_make (the three images) - mat_mips.
#extension GL_EXT_buffer_reference : require
#extension GL_EXT_buffer_reference2 : require
#extension GL_EXT_scalar_block_layout : require
#extension GL_EXT_nonuniform_qualifier : require
#extension GL_EXT_shader_explicit_arithmetic_types_int64 : require
#extension GL_EXT_samplerless_texture_functions : require

layout(set = 0, binding = 0) uniform texture2D w_tex[];
layout(set = 0, binding = 1) writeonly uniform image2D w_img[];
layout(set = 0, binding = 2) uniform sampler w_smp[7];

const uint JOB_HOLES = 1u;   // palette index 255 is a hole
const uint JOB_CLAMP = 2u;   // does not repeat: skins and sprites
const uint JOB_RAW = 4u;     // keep the pixels as they are: sky, signs of the editor
const uint JOB_SHINE = 8u;   // everything glows: teleporters
const uint JOB_SKYFRONT = 16u; // the left half of a sky: index 0 is transparent
const uint JOB_LAVA = 32u;   // bright is low: glowing cracks between dark crust
const uint JOB_TRUE = 64u;   // a true-colour picture at the full size: RGBA after the palette pixels, alpha is glow
const uint JOB_HEIGHT = 128u; // after the RGBA pixels, a height map of the same size, one byte a pixel

// One texture. Written by Blood as 44 words, see Job.put in materials_make.blood.
struct Job {
  uint src;                  // first byte of its palette pixels, on a word for JOB_TRUE
  uint w, h, scale;          // size of the original, 1, 2 or 4
  uint flags;
  uint albedo, normal, surface;
  uint work;                 // rgba16f: brightness, colourfulness, glow, opacity
  uint height;               // r16f
  float mean, contrast;      // brightness of the whole texture, 0..1, and its standard deviation
  float colour;              // mean colourfulness
  // The recipe of its class. Strengths of the bands of detail, from one texel to eight:
  float fine, mid, coarse;
  float seam, seam_at;       // how deep dark lines are, and how much darker than their surroundings (in deviations)
  float deep, deep_at;       // the same for areas darker than the whole texture
  float bump;                // depth of the relief in texels
  float rough, rough_dark, rough_light, grain;
  float metal, metal_colour, metal_light, metal_gain;
  float delight, delight_wide;
  float cavity;
  float rough_min;
  float shine;               // glow of a texel that shines, 0..1
  uint pad[10];
};
layout(buffer_reference, scalar) readonly buffer Jobs { Job j[]; };
layout(buffer_reference, scalar) readonly buffer Words { uint w[]; };

layout(push_constant, scalar) uniform Push {
  Jobs jobs;
  Words pixels;
  Words palette;
  uint job;
  uint level;                // mat_mips: the mip to write, and the images that see only the mip above and this one
  uint from[3];
  uint to[3];
} push;

vec4 soft_fetch(uint image, vec2 uv, float lod, bool clamped) {
  // A cubic B-spline out of four linear reads: no boxes from the mips shine through.
  lod = clamp(lod, 0.0, float(textureQueryLevels(w_tex[image]) - 1));
  ivec2 whole = textureSize(w_tex[image], int(lod + 0.5));
  vec2 size = vec2(whole), p = uv * size - 0.5, f = fract(p), i = p - f;
  vec2 g0 = (1.0 - f) * (1.0 - f) * (1.0 - f) / 6.0 + (4.0 - 6.0 * f * f + 3.0 * f * f * f) / 6.0;
  vec2 g1 = 1.0 - g0;
  vec2 w1 = (4.0 - 6.0 * f * f + 3.0 * f * f * f) / 6.0, w3 = f * f * f / 6.0;
  vec2 a = (i - 0.5 + w1 / g0) / size, b = (i + 1.5 + w3 / g1) / size;
  uint s = clamped ? 1u : 0u;
  vec4 lo = mix(textureLod(sampler2D(w_tex[image], w_smp[s]), vec2(b.x, a.y), lod), textureLod(sampler2D(w_tex[image], w_smp[s]), a, lod), g0.x);
  vec4 hi = mix(textureLod(sampler2D(w_tex[image], w_smp[s]), b, lod), textureLod(sampler2D(w_tex[image], w_smp[s]), vec2(a.x, b.y), lod), g0.x);
  return mix(hi, lo, g0.y);
}

// Normals in 8 bits: 128 is exactly 0.
vec2 pack_xy(vec2 n) { return (n * 127.0 + 128.0) / 255.0; }
vec2 unpack_xy(vec2 v) { return clamp((v * 255.0 - 128.0) / 127.0, -1.0, 1.0); }
float bright(vec3 c) { return dot(c, vec3(0.30, 0.59, 0.11)); }
float hash12(uvec2 p) {
  p = p * uvec2(1597334673u, 3812015801u);
  uint h = (p.x ^ p.y) * 1597334673u;
  h ^= h >> 15; h *= 2246822519u; h ^= h >> 13;
  return float(h >> 8) / 16777216.0;
}
