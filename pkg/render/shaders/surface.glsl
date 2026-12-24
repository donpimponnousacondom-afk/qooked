// What gbuffer.frag and front.frag share: the surface under a pixel, from its material. Include it after PUSH(uint inst;).
#ifndef SURFACE_GLSL
#define SURFACE_GLSL
#include "view.glsl"
#include "noise.glsl"
#include "material.glsl"
#include "lights.glsl"
#include "rays.glsl"
#include "water.glsl"
#include "saw.glsl"

layout(location = 0) in vec3 in_pos;
layout(location = 1) in vec3 in_prev;
layout(location = 2) in vec3 in_normal;
layout(location = 3) in vec2 in_uv;
layout(location = 4) flat in uint in_face;
layout(location = 5) in vec3 in_local;

struct Drawn { Surf s; vec3 ng; vec3 shape; uint kind; uint flags; Inst inst; vec3 light; };

// The colour of things without a material: grey stone with a grid, and every texture its own tint.
Surf no_material(vec2 uv, uint tex, vec3 n) {
  Surf s;
  uint h = pcg(tex);
  vec3 c = 0.35 + 0.3 * vec3(h & 255, (h >> 8) & 255, (h >> 16) & 255) / 255.0;
  s.albedo = to_linear(c * (((int(floor(uv.x * 4.0)) + int(floor(uv.y * 4.0))) & 1) == 0 ? 1.0 : 0.85));
  s.opacity = 1.0; s.n = n; s.rough = 0.8; s.metal = 0.0; s.cavity = 1.0; s.height = 1.0; s.glow = vec3(0); s.f0 = 0.04;
  return s;
}

Drawn drawn_surface() {
  Drawn d;
  Inst i = F.insts.at[pc.inst];
  d.inst = i;
  bool model = (i.flags & INST_MODEL) != 0;
  vec3 dpx = dFdx(in_pos), dpy = dFdy(in_pos);
  vec2 dx = dFdx(in_uv), dy = dFdy(in_uv);
  vec3 T, B;
  mat3 turn = mat3(i.xform);
  if (model) {
    d.kind = KIND_SOLID;
    d.shape = normalize(in_normal);
    // Direction of the triangle itself: safe for rays to start from. The y axis of the picture points down.
    vec3 g = cross(dpy, dpx);
    d.ng = dot(g, g) > 1e-20 ? normalize(g) : d.shape;
    if (dot(d.ng, F.eye - in_pos) < 0.0) d.ng = -d.ng;
    // Directions in which the skin's coordinates grow, from how they change across the screen.
    vec3 a = cross(dpy, d.shape), b = cross(d.shape, dpx);
    T = a * dx.x + b * dy.x;
    B = a * dx.y + b * dy.y;
    float l = max(dot(T, T), dot(B, B));
    float side = dot(cross(dpy, dpx), d.shape) < 0.0 ? -1.0 : 1.0;
    l = l > 0.0 ? -side / sqrt(l) : 0.0;
    T *= l; B *= l;
  } else {
    Face f = F.faces.at[in_face];
    d.kind = f.kind;
    d.ng = d.shape = normalize(turn * f.normal);
    T = turn * f.s.xyz; B = turn * f.t.xyz;
    T = normalize(T - d.ng * dot(d.ng, T));
    B = normalize(B - d.ng * dot(d.ng, B));
  }
  d.flags = ((i.flags & INST_GUN) != 0 ? GB_GUN : 0) | (model ? GB_MODEL : 0) | ((i.flags & INST_JUMPED) != 0 ? GB_NOPAST : 0);
  if (d.kind >= KIND_WATER && d.kind <= KIND_TELEPORT) d.flags |= GB_LIQUID;
  // Sharper than one pixel needs: antialiasing over time gathers the detail.
  float sharp = float(F.size.y) / float(F.out_size.y) * (F.jitter == vec2(0) ? 1.0 : 0.7);
  dx *= sharp; dy *= sharp;
  uint tex = model ? i.material : F.faces.at[in_face].tex;
  if (uint64_t(F.materials) == 0 || (!model && uint64_t(F.tex_now) == 0)) d.s = no_material(in_uv, tex, d.shape);
  else {
    Material m = F.materials.at[hit_material(i, in_face)];
    vec2 uv = in_uv;
    // Liquids swing as they did in 1996.
    if (!model && d.kind >= KIND_WATER && d.kind <= KIND_TELEPORT) uv = quake_warp(uv * m.size, F.time) / m.size;
    bool saw = (i.flags & INST_SAW) != 0;
    if (saw) uv = saw_chain_uv(uv, i);
    float relief_open = 1.0;
    if (!model && m.relief > 0.0 && d.kind == KIND_SOLID && (F.flags & FRAME_RELIEF) != 0) {
      vec3 v = F.eye - in_pos;
      float dist = length(v), self;
      v /= dist;
      uv = material_parallax(m, uv, dx, dy, vec3(dot(v, T), dot(v, B), dot(v, d.ng)), dist, self);
      relief_open = self;
    }
    d.s = material_sample(m, uv, dx, dy, T, B, d.shape);
    if (saw) saw_skin(d.s, i, uv, dx, dy, T, B, d.shape, in_local);
    d.s.cavity *= relief_open;
  }
  // Normals that look away from the eye come from smoothed corners and relief: bend them back.
  vec3 v = normalize(F.eye - in_pos);
  float away = dot(d.s.n, v);
  if (away < 0.02) d.s.n = normalize(d.s.n + v * (0.02 - away));
  // Without rays nobody else lights the picture: the light map does it here.
  d.light = vec3(0);
  if ((F.flags & FRAME_RAYS) == 0) {
    if (model || F.faces.at[in_face].light == NONE) d.light = i.light * (0.75 + 0.25 * d.s.n.z);
    else d.light = lightmap(in_face, in_local);
    // Quake shows liquids as painted, whatever light falls on them. A share of that, or a pool in a map without clear water is a black hole.
    if ((d.flags & GB_LIQUID) != 0 && d.kind != KIND_LAVA) d.light = max(d.light, vec3(0.25));
  }
  if (dot(d.s.glow, vec3(1)) > 0.0) d.flags |= GB_GLOWS;
  return d;
}

// Where this place was in the last frame minus where it is, without jitter. z: old view depth minus new one.
vec3 motion(float viewz) {
  vec3 old = prev_project(in_prev);
  return old.z > 0.01 ? vec3(old.xy - px_uv(ivec2(gl_FragCoord.xy)), old.z - viewz) : vec3(0);
}
#endif
