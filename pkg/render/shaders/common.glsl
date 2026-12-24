// Everything shaders share: tables, images, samplers, the data of the frame, small helpers.
// The structs are the same as in pkg/render/src/types.blood, field by field. Change both or none.
#ifndef COMMON_GLSL
#define COMMON_GLSL
#extension GL_EXT_buffer_reference : require
#extension GL_EXT_buffer_reference2 : require
#extension GL_EXT_scalar_block_layout : require
#extension GL_EXT_nonuniform_qualifier : require
#extension GL_EXT_samplerless_texture_functions : require
#extension GL_EXT_shader_explicit_arithmetic_types_int64 : require
#ifdef RAYS
#extension GL_EXT_ray_query : require
#endif

#define PI 3.14159265358979
#define SKY_Z 1e6              // view depth of a pixel that shows the sky
#define NONE 0xffffffffu

// --- Set 0: images by handle ---------------------------------------------------------------------------------------------
layout(set = 0, binding = 0) uniform texture2D tex2d[];
layout(set = 0, binding = 0) uniform utexture2D utex2d[];
layout(set = 0, binding = 0) uniform texture2DArray tex2da[];
layout(set = 0, binding = 0) uniform texture3D tex3d[];
layout(set = 0, binding = 0) uniform textureCube texcube[];
// Only for writing: some cards cannot load from an image whose format the shader does not name. Read it as a texture with FETCH.
layout(set = 0, binding = 1) writeonly uniform image2D img2d[];
layout(set = 0, binding = 1) writeonly uniform uimage2D uimg2d[];
layout(set = 0, binding = 1) writeonly uniform image2DArray img2da[];
layout(set = 0, binding = 1) writeonly uniform image3D img3d[];
layout(set = 0, binding = 2) uniform sampler samplers[];
#ifdef RAYS
layout(set = 0, binding = 3) uniform accelerationStructureEXT accel[];
#endif
#define LINEAR_REPEAT 0
#define LINEAR_CLAMP 1
#define NEAREST_REPEAT 2
#define NEAREST_CLAMP 3
#define ANISO_REPEAT 4
#define LINEAR_MIRROR 5
#define S2D(img, smp) nonuniformEXT(sampler2D(tex2d[nonuniformEXT(img)], samplers[smp]))
#define SCUBE(img, smp) nonuniformEXT(samplerCube(texcube[nonuniformEXT(img)], samplers[smp]))
#define S3D(img, smp) nonuniformEXT(sampler3D(tex3d[nonuniformEXT(img)], samplers[smp]))
#define FETCH(img, px) texelFetch(tex2d[nonuniformEXT(img)], ivec2(px), 0)

// --- Tables --------------------------------------------------------------------------------------------------------------
// A corner of a triangle, in the space of its object.
struct Vert {
  vec3 pos;
  uint normal;   // oct_pack
  vec2 uv;       // 1.0 is one whole texture
  uint face;     // maps: number in `faces`. Models: 0
  uint pad;
};

// A face of a map (msurface_t with its texinfo_t).
struct Face {
  vec4 s;            // texture coordinate in texels: dot(p, s.xyz) + s.w, in the space of the object
  vec4 t;
  vec3 normal;       // towards the side one sees it from
  uint tex;          // material now: tex_now[2 * tex + frame of the entity]
  uint kind;         // KIND_*
  uint styles;       // four light styles, a byte each, 255: none
  uint light;        // first sample in `lightmaps`, one block of light_w * light_h after the other for each style. NONE: no light
  uint light_w;
  uint light_h;
  int light_s;       // texture coordinate of the first sample; samples are 16 texels apart
  int light_t;
  uint pad;
};
#define KIND_SOLID 0
#define KIND_FENCE 1
#define KIND_SKY 2
#define KIND_WATER 3
#define KIND_SLIME 4
#define KIND_LAVA 5
#define KIND_TELEPORT 6
#define KIND_NOTEXTURE 7

// Something that is drawn: the map, a door, a monster, the gun.
struct Inst {
  mat4x3 xform;        // object to world
  mat4x3 prev_xform;   // the same in the last frame
  uint flags;          // INST_*
  uint first_vert;     // in `verts`, or in `dyn_verts` with INST_MODEL
  uint prev_vert;      // in `prev_dyn_verts` (INST_MODEL); the same as first_vert for others
  uint material;       // INST_MODEL: number in `materials`
  uint frame;          // brush models: 0 or 1, which of two texture sequences
  uint part[4];        // first index in `indices` of its parts: PART_*
  float alpha;
  float glow;          // it shines by itself: added to the light it gets, times its colour
  uint id;             // DrawEnt.id
  vec3 light;          // light at its place as the light map knows it (R_LightPoint), irradiance / pi. For models that rays hit
};
#define INST_MODEL 1      // corners in dyn_verts
#define INST_GUN 2        // the weapon in the hands: drawn in front of everything, seen by no ray
#define INST_JUMPED 4     // no past
#define INST_NOSHADOW 8   // flames and other things that hold a light: shadow rays pass
#define INST_FENCE 16     // INST_MODEL with holes in its skin
#define PART_SOLID 0
#define PART_FENCE 1
#define PART_LIQUID 2
#define PART_SKY 3

struct Material {
  uint albedo;         // image: rgb base colour (display values), a opacity
  uint normal;         // image: xy normal in the face's s and t directions (0.5 = flat), z roughness, w metalness
  uint surface;        // image: x height, y cavity, z glow, w spare
  uint flags;          // MAT_*
  vec3 glow;           // light of a glowing texel = to_linear(albedo) * surface.z * glow
  float relief;        // depth of the relief in map units
  vec2 size;           // of the original texture in texels
  float reflectance;   // F0 where it is no metal
  float detail;
  vec3 average;        // average base colour, linear
  float average_glow;  // share of glowing texels
  uint kind;
  uint pad[3];
};
#define MAT_FENCE 1
#define MAT_LIQUID 2
#define MAT_SKY 4
#define MAT_GLOWS 8
#define MAT_SKIN 16
#define MAT_METAL 32

// A light of the map or a moving one. `color` holds the brightness of this very frame, light style included.
struct Light {
  vec3 org;            // LIGHT_SUN: direction towards the sun
  float radius;        // of the glowing ball in units. LIGHT_SUN: half its angle in radians
  vec3 color;          // pi * radiance of the ball. LIGHT_SUN: irradiance / pi of a surface that faces it
  float range;         // it ends here
  vec3 dir;            // spot lights: where they point
  float cone;          // cosine of half the cone, -1 without one
  uint kind;           // LIGHT_*
  uint style;
  uint falloff;        // how the map's light tool weakens it: 0 as this renderer does, see lights.glsl
  float pad;
};
#define LIGHT_POINT 0
#define LIGHT_SUN 1
#define LIGHT_MOVING 2     // muzzle flash, rocket, explosion
#define LIGHT_OWN 3        // a moving one that starts in the player's own body: rays to it pass through that

// `readonly` lets drivers read a value once instead of again and again: a fifth less time in the passes with rays.
#define REF(T, name) layout(buffer_reference, scalar, buffer_reference_align = 4) readonly buffer name { T at[]; }
REF(Vert, Verts);
REF(Face, Faces);
REF(Inst, Insts);
REF(Material, Materials);
REF(Light, Lights);
REF(uint, Uints);
REF(uvec2, Uvec2s);
REF(float, Floats);
REF(vec4, Vec4s);

// --- Images of the frame: handles, 0 when there is none ---------------------------------------------------------------------
struct Images {
  // The nearest solid surface, size of the rendered picture. Written by gbuffer.frag.
  uint gb_albedo;      // RGBA8    rgb base colour (display values), a cavity
  uint gb_normal;      // RGBA16F  xy normal with relief, zw normal of the face, both oct (-1..1), in the world
  uint gb_surface;     // RGBA8    r roughness, g metalness, b pack_f0(), a GB_* flags / 255
  uint gb_motion;      // RGBA16F  xy where it was in the last frame minus where it is (uv, without jitter), z its old view depth minus the new one
  uint gb_viewz;       // R32F     distance along the view direction, SKY_Z for the sky
  uint gb_glow;        // RG11B10F light that it sends out by itself
  uint gb_depth;       // D32F     near / viewz; the gun is squeezed in front
  uint prev_normal;    // the last frame's gb_normal, gb_surface, gb_viewz
  uint prev_surface;
  uint prev_viewz;
  // The nearest see-through surface: water, slime, teleporters, glass. Written by front.frag.
  uint fr_color;       // RGBA8    rgb base colour, a opacity
  uint fr_normal;      // RGBA16F  as gb_normal
  uint fr_surface;     // RGBA8    r roughness, g KIND_* / 255, b pack_f0(), a GB_* flags / 255
  uint fr_viewz;       // R32F     SKY_Z where there is none
  // Light on the nearest solid surface, clean enough to be used as it is
  uint direct_diff;    // RGBA16F  irradiance / pi from lights and sun, after shadows. a: the part of it that comes
                       //          from all sides (light_rest() in lights.glsl): occlusion darkens it
  uint direct_spec;    // RGBA16F  their shine, radiance
  uint indirect_diff;  // RGBA16F  irradiance / pi of everything else: bounces, sky, lava; occlusion included. a: openness 0..1
  uint indirect_spec;  // RGBA16F  what it mirrors: radiance before the surface's own reflectance. a: distance of the hit
  // Air
  uint env;            // RGBA16F  cube, the sky as light: mip 0 sharp, last mip rough (roughness = mip / last)
  uint env_mips;       //          how many (a number, no image)
  uint fog;            // RGBA16F  3D: light gathered up to a depth, a: what is left of the light behind. See fog.glsl
  uint noise;          // RGBA8    128x128 blue noise
  // Pictures
  uint hdr;            // RGBA16F  the lit scene, linear, 1.0 = paper white before exposure. a: how much TAA should trust the new frame
  uint history;        // RGBA16F  the finished frame before (output size), linear
  uint result;         // what goes to the screen, output size
};

#define GB_GUN 1
#define GB_MODEL 2
#define GB_NOPAST 4
#define GB_LIQUID 8       // lava and other opaque liquids
#define GB_GLOWS 16

layout(buffer_reference, scalar, buffer_reference_align = 8) readonly buffer FrameRef {
  Verts verts;             // corners of maps and small brush models
  Verts dyn_verts;         // corners of models in the pose of this frame
  Verts prev_dyn_verts;    // and of the last
  Uints indices;
  Faces faces;
  Uints lightmaps;         // light samples 0x00BBGGRR
  Insts insts;
  Materials materials;
  Uints tex_now;           // tex_now[2 * tex + frame]: material of a map texture at this time
  Lights lights;           // map lights first, then moving ones
  Uvec2s light_cells;      // light grid: first item and number of items per cell
  Uints light_items;       // numbers of lights
  vec2 shift;              // where the middle of the view lies, -1..1: not 0 when a status bar takes a part of the window
  vec2 prev_shift;
  uint64_t spare[2];       // [0] how opaque water and slime are, two times 16 bits; [1] the sky

  mat4 view_proj;          // world to clip space, with this frame's jitter. Reversed depth: 1 near, 0 far away
  mat4 prev_view_proj;     // the last frame's, without jitter
  mat4 still_view_proj;    // this frame's, without jitter
  vec3 eye;       float time;       // seconds, starts again at 0 every hour
  vec3 fwd;       float dt;
  vec3 right;     float tan_x;      // tangent of half the field of view
  vec3 up;        float tan_y;
  vec3 prev_eye;  float near;
  vec3 prev_fwd;  float prev_tan_x;
  vec3 prev_right; float prev_tan_y;
  vec3 prev_up;   float exposure;   // of the last frame
  vec2 jitter;             // of this frame in pixels, -0.5..0.5
  vec2 prev_jitter;
  uvec2 size;              // of the rendered picture
  uvec2 out_size;          // of the finished picture
  uint frame;              // counts frames, for noise
  uint flags;              // FRAME_*
  int contents;            // what the eye is in: CONTENTS_*
  uint tlas;               // for accel[], 0 without rays
  uint map_lights;         // lights[0 .. map_lights) belong to the map
  uint num_lights;         // the moving ones come after them
  float light_cell;        // edge of a cell of the light grid
  uint num_insts;
  vec3 light_min;          // corner of the light grid
  uint sun;                // number of the sun in `lights`, NONE without one
  uvec3 light_dim;         // cells of the light grid
  float hurt;
  vec4 fog;                // rgb colour (linear), a density per unit
  vec4 blend;              // v_blend: rgb, amount
  vec3 sky_average;        // average radiance of the sky, for quick guesses
  uint quality;            // r_quality
  float styles[64];        // brightness of the light styles, 1.0 = normal
  float prev_styles[64];
  Images img;
};
#define FRAME_CUT 1           // the past is worthless: new map, teleport
#define FRAME_UNDERWATER 2    // the eye is in water, slime or lava
#define FRAME_RAYS 4          // hardware rays are there
#define FRAME_RELIEF 8        // r_pom: the relief of textures moves with the eye
#define CONTENTS_EMPTY -1
#define CONTENTS_SOLID -2
#define CONTENTS_WATER -3
#define CONTENTS_SLIME -4
#define CONTENTS_LAVA -5
#define CONTENTS_SKY -6

// Push constants: the address of the frame first, then up to 30 numbers of the pass.
//   PUSH(uint src; uint dst; float strength;)      and then   F.eye, pc.src
#define PUSH(fields) layout(push_constant, scalar) uniform PushBlock { FrameRef frame; fields } pc;
#define F pc.frame

// --- Helpers -------------------------------------------------------------------------------------------------------------
float sq(float x) { return x * x; }
float max3(vec3 v) { return max(v.x, max(v.y, v.z)); }
float min3(vec3 v) { return min(v.x, min(v.y, v.z)); }
// For everything that the next frame reads again: NaN and infinity become 0, and nothing is larger than a half float holds. One bad pixel
// would otherwise stay for ever and grow with every blur. Looks at the bits, since compilers may take isnan() for false.
vec4 sane(vec4 v) {
  uvec4 e = floatBitsToUint(v) & 0x7f800000u;
  return any(equal(e, uvec4(0x7f800000u))) ? vec4(0) : clamp(v, vec4(-65000.0), vec4(65000.0));
}
float luminance(vec3 c) { return dot(c, vec3(0.2126, 0.7152, 0.0722)); }
// The direction in the middle of two. Opposite ones have none, and normalize() of nothing is no number.
vec3 half_way(vec3 a, vec3 b) {
  vec3 h = a + b;
  float l = dot(h, h);
  return l > 1e-8 ? h / sqrt(l) : a;
}
// Quake's colours are the 2.2 power of light, not sRGB.
// How strongly a surface mirrors when seen from the front, 0 to 0.25, in 8 bits that are finest where it hardly does.
float pack_f0(float f) { return sqrt(clamp(f * 4.0, 0.0, 1.0)); }
float unpack_f0(float v) { return v * v * 0.25; }
vec3 to_linear(vec3 c) { return pow(max(c, vec3(0)), vec3(2.2)); }
vec3 to_display(vec3 l) { return pow(max(l, vec3(0)), vec3(1.0 / 2.2)); }

vec2 oct_wrap(vec2 v) { return (1.0 - abs(v.yx)) * vec2(v.x >= 0.0 ? 1.0 : -1.0, v.y >= 0.0 ? 1.0 : -1.0); }
vec2 oct_encode(vec3 n) {
  n /= abs(n.x) + abs(n.y) + abs(n.z);
  return n.z >= 0.0 ? n.xy : oct_wrap(n.xy);
}
vec3 oct_decode(vec2 e) {
  vec3 n = vec3(e, 1.0 - abs(e.x) - abs(e.y));
  if (n.z < 0.0) n.xy = oct_wrap(n.xy);
  return normalize(n);
}
uint oct_pack(vec3 n) { return packSnorm2x16(oct_encode(n)); }
vec3 oct_unpack(uint p) { return oct_decode(unpackSnorm2x16(p)); }

// Two directions at right angles to n (Duff et al. 2017).
void basis(vec3 n, out vec3 t, out vec3 b) {
  float s = n.z >= 0.0 ? 1.0 : -1.0;
  float a = -1.0 / (s + n.z);
  float c = n.x * n.y * a;
  t = vec3(1.0 + s * n.x * n.x * a, s * c, -s * n.x);
  b = vec3(c, s + n.y * n.y * a, -n.y);
}

// Pseudo random numbers: seed once per pixel and frame, then call rnd() as often as you like.
uint rnd_state;
uint pcg(uint v) {
  uint s = v * 747796405u + 2891336453u;
  uint w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
  return (w >> 22u) ^ w;
}
void rnd_seed(uvec2 px, uint frame, uint salt) { rnd_state = pcg(px.x + pcg(px.y + pcg(frame + pcg(salt)))); }
float rnd() { rnd_state = rnd_state * 747796405u + 2891336453u; uint w = ((rnd_state >> ((rnd_state >> 28u) + 4u)) ^ rnd_state) * 277803737u; return float(((w >> 22u) ^ w) >> 8) * (1.0 / 16777216.0); }
vec2 rnd2() { float a = rnd(); return vec2(a, rnd()); }
#endif
