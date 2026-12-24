// Rays through the scene, the same for shadows, bounces, mirrors and fog. Include it after PUSH(...).
// A shader that includes this file is compiled twice (tools/shaders.sh): with RAYS for cards that trace rays, and without,
// where every ray hits nothing and the pass has to do something else (F.flags & FRAME_RAYS tells at run time as well).
#ifndef RAYS_GLSL
#define RAYS_GLSL

#define MASK_WORLD 1       // map, doors, boxes
#define MASK_MODELS 2      // monsters, weapons, items
#define MASK_LIQUID 4
#define MASK_SKY 8         // the faces of the map that show the sky
#define MASK_LAMPS 16      // flames and other things around a light (INST_NOSHADOW)
#define MASK_GUN 32        // the weapon in the hands
#define MASK_BODY 64       // the player's own body while the eye looks out of its head. Who sees it: body_mask()
#define MASK_SHADOW (MASK_WORLD | MASK_MODELS)                    // what throws shadows
#define MASK_SEEN (MASK_WORLD | MASK_MODELS | MASK_LAMPS | MASK_LIQUID)  // what mirrors and bounces show

// The player's own body throws shadows and shows in mirrors like any other. But the eye is in its head, the gun in its hands, and his own
// lights start in its chest. These rays leave it out: from the eye, from the gun, to his own lights, and those of the fog around the eye.
uint body_mask(uint gb_flags) { return (gb_flags & GB_GUN) != 0 ? 0u : MASK_BODY; }
// What throws a shadow in the light of `l` on a surface with these GB_* flags.
uint shadow_mask(Light l, uint gb_flags) { return MASK_SHADOW | (l.kind == LIGHT_OWN ? 0u : body_mask(gb_flags)); }

struct Hit { bool hit; float t; uint inst; uint part; uint prim; vec2 bary; };

struct HitInfo {
  vec3 pos; vec3 n;        // normal of the triangle in the world, towards the ray's origin
  bool back;               // hit from behind
  vec2 uv; uint material; uint kind;   // KIND_*
  uint face;               // NONE for models
  vec3 local;              // pos in the space of the object
};

uint hit_material(Inst i, uint face) {
  if ((i.flags & INST_MODEL) == 0 && uint64_t(F.tex_now) == 0) return 0;
  return (i.flags & INST_MODEL) != 0 ? i.material : F.tex_now.at[2 * F.faces.at[face].tex + i.frame];
}

uvec3 hit_corners(Inst i, uint part, uint prim) {
  uint k = i.part[part] + 3 * prim;
  return uvec3(F.indices.at[k], F.indices.at[k + 1], F.indices.at[k + 2]) + i.first_vert;
}

HitInfo hit_info(Hit h, vec3 org, vec3 dir) {
  Inst i = F.insts.at[h.inst];
  uvec3 c = hit_corners(i, h.part, h.prim);
  Verts vs = (i.flags & INST_MODEL) != 0 ? F.dyn_verts : F.verts;
  Vert a = vs.at[c.x], b = vs.at[c.y], d = vs.at[c.z];
  vec3 w = vec3(1.0 - h.bary.x - h.bary.y, h.bary);
  HitInfo r;
  r.local = a.pos * w.x + b.pos * w.y + d.pos * w.z;
  r.uv = a.uv * w.x + b.uv * w.y + d.uv * w.z;
  r.pos = i.xform * vec4(r.local, 1.0);
  vec3 n;
  if ((i.flags & INST_MODEL) != 0) {
    r.face = NONE;
    r.kind = KIND_SOLID;
    n = oct_unpack(a.normal) * w.x + oct_unpack(b.normal) * w.y + oct_unpack(d.normal) * w.z;
  } else {
    r.face = a.face;
    r.kind = F.faces.at[a.face].kind;
    n = F.faces.at[a.face].normal;
  }
  r.material = hit_material(i, a.face);
  n = normalize(mat3(i.xform) * n);
  r.back = dot(n, dir) > 0.0;
  r.n = r.back ? -n : n;
  return r;
}

#ifdef RAYS
bool hit_is_solid(uint inst, uint part, uint prim, vec2 bary) {
  Inst i = F.insts.at[inst];
  uvec3 c = hit_corners(i, part, prim);
  Verts vs = (i.flags & INST_MODEL) != 0 ? F.dyn_verts : F.verts;
  vec2 uv = vs.at[c.x].uv * (1.0 - bary.x - bary.y) + vs.at[c.y].uv * bary.x + vs.at[c.z].uv * bary.y;
  if (uint64_t(F.materials) == 0) return true;
  Material m = F.materials.at[hit_material(i, vs.at[c.x].face)];
  return textureLod(S2D(m.albedo, NEAREST_REPEAT), uv, 0.0).a > 0.5;
}
#define PART_OF(q, committed) (rayQueryGetIntersectionInstanceShaderBindingTableRecordOffsetEXT(q, committed) + rayQueryGetIntersectionGeometryIndexEXT(q, committed))
#endif

// The nearest thing along a ray. `dir` has length 1.
Hit trace(vec3 org, vec3 dir, float tmin, float tmax, uint mask) {
  Hit h;
  h.hit = false;
  h.t = tmax;
#ifdef RAYS
  if (F.tlas == 0) return h;   // rays are switched off: a query without a structure would hang a real card
  rayQueryEXT q;
  rayQueryInitializeEXT(q, accel[F.tlas], gl_RayFlagsNoneEXT, mask, org, tmin, dir, tmax);
  while (rayQueryProceedEXT(q)) {
    if (rayQueryGetIntersectionTypeEXT(q, false) == gl_RayQueryCandidateIntersectionTriangleEXT &&
        hit_is_solid(rayQueryGetIntersectionInstanceCustomIndexEXT(q, false), PART_OF(q, false),
                     rayQueryGetIntersectionPrimitiveIndexEXT(q, false), rayQueryGetIntersectionBarycentricsEXT(q, false)))
      rayQueryConfirmIntersectionEXT(q);
  }
  if (rayQueryGetIntersectionTypeEXT(q, true) == gl_RayQueryCommittedIntersectionTriangleEXT) {
    h.hit = true;
    h.t = rayQueryGetIntersectionTEXT(q, true);
    h.inst = rayQueryGetIntersectionInstanceCustomIndexEXT(q, true);
    h.part = PART_OF(q, true);
    h.prim = rayQueryGetIntersectionPrimitiveIndexEXT(q, true);
    h.bary = rayQueryGetIntersectionBarycentricsEXT(q, true);
  }
#endif
  return h;
}

// Is anything in the way? Faster than trace().
bool occluded(vec3 org, vec3 dir, float tmin, float tmax, uint mask) {
#ifdef RAYS
  if (F.tlas == 0) return false;
  rayQueryEXT q;
  rayQueryInitializeEXT(q, accel[F.tlas], gl_RayFlagsTerminateOnFirstHitEXT, mask, org, tmin, dir, tmax);
  while (rayQueryProceedEXT(q)) {
    if (rayQueryGetIntersectionTypeEXT(q, false) == gl_RayQueryCandidateIntersectionTriangleEXT &&
        hit_is_solid(rayQueryGetIntersectionInstanceCustomIndexEXT(q, false), PART_OF(q, false),
                     rayQueryGetIntersectionPrimitiveIndexEXT(q, false), rayQueryGetIntersectionBarycentricsEXT(q, false)))
      rayQueryConfirmIntersectionEXT(q);
  }
  return rayQueryGetIntersectionTypeEXT(q, true) != gl_RayQueryCommittedIntersectionNoneEXT;
#else
  return false;
#endif
}

// Does the light of a lamp (up to tmax), or of the sun, get here? The sun's rays end at the first face of the sky, whatever the map has
// behind it. One loop for both: every copy of it is some 8 KB of code and takes registers. `mask`: shadow_mask().
bool light_gets(vec3 org, vec3 dir, float tmax, bool sun, uint mask) {
#ifdef RAYS
  if (F.tlas == 0) return true;
  rayQueryEXT q;
  rayQueryInitializeEXT(q, accel[F.tlas], sun ? gl_RayFlagsNoneEXT : gl_RayFlagsTerminateOnFirstHitEXT,
                        sun ? mask | MASK_SKY : mask, org, 0.0, dir, tmax);
  while (rayQueryProceedEXT(q)) {
    if (rayQueryGetIntersectionTypeEXT(q, false) == gl_RayQueryCandidateIntersectionTriangleEXT &&
        hit_is_solid(rayQueryGetIntersectionInstanceCustomIndexEXT(q, false), PART_OF(q, false),
                     rayQueryGetIntersectionPrimitiveIndexEXT(q, false), rayQueryGetIntersectionBarycentricsEXT(q, false)))
      rayQueryConfirmIntersectionEXT(q);
  }
  return rayQueryGetIntersectionTypeEXT(q, true) == gl_RayQueryCommittedIntersectionNoneEXT || (sun && PART_OF(q, true) == PART_SKY);
#else
  return true;
#endif
}

// Start of a ray that leaves a surface: far enough off it that the surface does not hit itself.
vec3 ray_start(vec3 p, vec3 ng, vec3 eye) { return p + ng * (0.03 + 2e-5 * distance(p, eye)); }

// --- What a ray sees --------------------------------------------------------------------------------------------------------
// The light map at a place of a face, irradiance / pi: all lights of the map, bounces included, as the mapper saw them.
vec3 lightmap(uint face, vec3 local) {
  Face f = F.faces.at[face];
  if (f.light == NONE) return vec3(0);
  vec2 st = vec2(dot(local, f.s.xyz) + f.s.w - float(f.light_s), dot(local, f.t.xyz) + f.t.w - float(f.light_t)) / 16.0;
  st = clamp(st, vec2(0), vec2(f.light_w - 1, f.light_h - 1));
  uvec2 a = uvec2(st), b = min(a + 1, uvec2(f.light_w - 1, f.light_h - 1));
  vec2 k = st - vec2(a);
  uint at = f.light;
  vec3 sum = vec3(0);
  for (int i = 0; i < 4; i++) {
    uint style = (f.styles >> (8 * i)) & 255;
    if (style == 255) break;
    vec3 v = mix(mix(unpackUnorm4x8(F.lightmaps.at[at + a.y * f.light_w + a.x]).rgb, unpackUnorm4x8(F.lightmaps.at[at + a.y * f.light_w + b.x]).rgb, k.x),
                 mix(unpackUnorm4x8(F.lightmaps.at[at + b.y * f.light_w + a.x]).rgb, unpackUnorm4x8(F.lightmaps.at[at + b.y * f.light_w + b.x]).rgb, k.x), k.y);
    sum += v * (style < 64 ? F.styles[style] : 1.0);   // the game sets 64 styles, the others stay at the normal brightness
    at += f.light_w * f.light_h;
  }
  return to_linear(sum * (255.0 / 128.0));
}

// Light of the map on what a ray hit. Faces without a light map of their own (ammo boxes) and models take what lies below them.
vec3 surface_light(Inst i, HitInfo s) {
  return s.face == NONE || F.faces.at[s.face].light == NONE ? i.light : lightmap(s.face, s.local);
}

// The sky as light. `rough` 0 is sharp.
vec3 sky_light(vec3 dir, float rough) {
  if (F.img.env == 0) return F.sky_average;
  return textureLod(SCUBE(F.img.env, LINEAR_CLAMP), dir, rough * float(max(F.img.env_mips, 1) - 1)).rgb;
}

// Light that comes back along a ray: glow plus what the light map and the moving lights leave on the surface. No further rays, so it
// is cheap; bounces are in the light map already. `lod`: how blurred the texture may be.
vec3 hit_light(Hit h, vec3 org, vec3 dir, float lod) {
  if (!h.hit || h.part == PART_SKY) return sky_light(dir, 0.0);
  HitInfo s = hit_info(h, org, dir);
  Inst i = F.insts.at[h.inst];
  Surf m;
  if (uint64_t(F.materials) != 0) m = material_sample_lod(F.materials.at[s.material], s.uv, lod);
  else { m.albedo = vec3(0.2); m.glow = vec3(0); }
  vec3 e = surface_light(i, s);
  e += moving_lights(s.pos, s.n);
  return m.glow + m.albedo * (e + i.glow);
}
#endif
