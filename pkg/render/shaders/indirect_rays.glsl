// Rays of bounced light and mirrors: what they see, with what the same place would have sent in the last frame's light styles.
// Include it last (after rays.glsl). The water pass may use mirror_ray().
#ifndef INDIRECT_RAYS_GLSL
#define INDIRECT_RAYS_GLSL

struct Seen {
  vec3 light;      // radiance that comes back
  vec3 before;     // the same with the light styles of the last frame
  vec3 plain;      // the same as a mirror shows it, without bounce_lift and lava_heat
  float t;         // distance, 1e4 for the sky
  bool sky;
};

// Quake's pictures are painted dark: their stone sends back two to five hundredths of the light, real stone a fifth. Bounced light would be
// next to nothing. So for light that bounces (not for what a mirror shows) a texture may count as bright as real stone, in its own hue and with its own
// light and dark places. r_bounce_scale: 0 as painted, 1 a mean of 0.18. Bright textures stay as they are.
float bounce_lift = 0.0;
// The eye sees lava dimmer than it is, or a pool would be a white hole in the picture. What it lights gets the full heat: LAVA_HEAT.
vec3 lava_heat = vec3(1);
#define LAVA_HEAT vec3(1.25, 2.9, 1.25)
vec3 bounce_albedo(vec3 albedo, uint material, vec2 uv) {
  if (bounce_lift <= 0.0) return albedo;
  float mean = luminance(to_linear(textureLod(S2D(F.materials.at[material].albedo, LINEAR_REPEAT), uv, 12.0).rgb));
  return min(albedo * pow(clamp(0.18 / max(mean, 1e-3), 1.0, 12.0), bounce_lift), max(albedo, vec3(0.7)));
}

// lightmap() of rays.glsl for this frame's and the last frame's styles at once.
vec3 lightmap_change(uint face, vec3 local, out vec3 before) {
  Face f = F.faces.at[face];
  before = vec3(0);
  if (f.light == NONE) return vec3(0);
  vec2 st = vec2(dot(local, f.s.xyz) + f.s.w - float(f.light_s), dot(local, f.t.xyz) + f.t.w - float(f.light_t)) / 16.0;
  st = clamp(st, vec2(0), vec2(f.light_w - 1, f.light_h - 1));
  uvec2 a = uvec2(st), b = min(a + 1, uvec2(f.light_w - 1, f.light_h - 1));
  vec2 k = st - vec2(a);
  uint at = f.light;
  vec3 now = vec3(0), old = vec3(0);
  for (int i = 0; i < 4; i++) {
    uint style = (f.styles >> (8 * i)) & 255;
    if (style == 255) break;
    vec3 v = mix(mix(unpackUnorm4x8(F.lightmaps.at[at + a.y * f.light_w + a.x]).rgb, unpackUnorm4x8(F.lightmaps.at[at + a.y * f.light_w + b.x]).rgb, k.x),
                 mix(unpackUnorm4x8(F.lightmaps.at[at + b.y * f.light_w + a.x]).rgb, unpackUnorm4x8(F.lightmaps.at[at + b.y * f.light_w + b.x]).rgb, k.x), k.y);
    now += v * (style < 64 ? F.styles[style] : 1.0);
    old += v * (style < 64 ? F.prev_styles[style] : 1.0);
    at += f.light_w * f.light_h;
  }
  before = to_linear(old * (255.0 / 128.0));
  return to_linear(now * (255.0 / 128.0));
}

// moving_lights() of lights.glsl for this frame and the last one: Light.pad holds the old brightness over the new one.
vec3 moving_change(vec3 p, vec3 n, out vec3 before) {
  vec3 now = vec3(0), L;
  float d;
  before = vec3(0);
  for (uint i = F.map_lights; i < F.num_lights; i++) {
    Light l = F.lights.at[i];
    vec3 e = light_arrives(l, p, L, d);
    e *= lamp_angle(l, dot(n, L));
    now += e;
    before += e * clamp(l.pad, 0.0, 4.0);
  }
  return now;
}

// Blur of a texture that a ray sees which left a surface of roughness `rough` t units ago.
float mirror_lod(float rough, float t) { return clamp(log2(1.0 + rough * rough * t * 0.5), 0.0, 6.0); }

// Follows a ray to the first thing that sends light back; false: it left the map or reached the sky. Clear water and slime have no light map:
// the ray goes on through them and loses some light (`left`). `t`: distance so far. `rough`: of the surface it left, blurs textures.
bool land(vec3 org, vec3 dir, uint mask, float rough, inout vec3 left, inout float t, out HitInfo at, out Inst inst, out Surf m) {
  for (int i = 0; ; i++) {
    Hit h = trace(org, dir, 0.0, 1e4, mask);
    if (!h.hit || h.part == PART_SKY) return false;
    at = hit_info(h, org, dir);
    inst = F.insts.at[h.inst];
    m = material_sample_lod(F.materials.at[at.material], at.uv, mirror_lod(rough, t + h.t));
    t += h.t;
    bool clear = (at.kind == KIND_WATER || at.kind == KIND_SLIME) && at.face != NONE && F.faces.at[at.face].light == NONE;
    if (!clear || i == 2) return true;
    left *= mix(vec3(0.75), m.albedo, 0.3);
    org += dir * (h.t + 0.1);
  }
  return false;
}

// What comes back along a ray, from the light map and the moving lights where it lands. `sky_rough`: which version of the sky it sees.
Seen see(vec3 org, vec3 dir, uint mask, float rough, float sky_rough) {
  Seen s;
  HitInfo at;
  Inst inst;
  Surf m;
  vec3 left = vec3(1), old, e;
  s.t = 0.0;
  s.sky = !land(org, dir, mask, rough, left, s.t, at, inst, m);
  if (s.sky) {
    s.light = s.before = s.plain = left * sky_light(dir, sky_rough);
    s.t = 1e4;
    return s;
  }
  if (at.face == NONE || F.faces.at[at.face].light == NONE) e = old = inst.light;
  else e = lightmap_change(at.face, at.local, old);
  vec3 was, moving = moving_change(at.pos, at.n, was);
  vec3 shown = m.glow;
  if (at.kind == KIND_LAVA) m.glow *= lava_heat;
  vec3 back = bounce_albedo(m.albedo, at.material, at.uv);
  e += moving + inst.glow;
  s.light = left * (m.glow + back * e);
  s.before = left * (m.glow + back * (old + was + inst.glow));
  s.plain = left * (shown + m.albedo * e);
  return s;
}

// Both without the player's own body: add body_mask().
#define MASK_BOUNCE (MASK_WORLD | MASK_MODELS | MASK_LIQUID | MASK_SKY)   // no flames: their light comes from their lamp
// Mirrors show everything but the gun; flames only where one can make out their shape, for direct light brings the shine of their lamp.
uint mirror_mask(float rough) { return MASK_BOUNCE | (rough < 0.25 ? MASK_LAMPS : 0u); }

// One mirror ray from a surface: n with relief, ng of the face, v towards the eye, u random. Returns the direction, `pdf` is that of the
// microfacet normal's direction (for reuse by neighbours).
vec3 mirror_dir(vec3 n, vec3 ng, vec3 v, float rough, vec2 u, out float pdf) {
  float a = rough * rough;
  vec3 t, b;
  basis(n, t, b);
  vec3 vt = vec3(dot(v, t), dot(v, b), max(dot(v, n), 1e-3));
  vec3 h = sample_vndf(normalize(vt), a, u);
  vec3 hw = t * h.x + b * h.y + n * h.z;
  vec3 d = reflect(-v, hw);
  float under = dot(d, ng);
  if (under < 0.01) d = normalize(d + ng * (0.02 - 2.0 * min(under, 0.0)));   // the relief must not send rays into the wall
  float noh = max(h.z, 1e-4), nov = max(vt.z, 1e-3), a2 = max(a * a, 1e-6);
  float g1 = 2.0 * nov / (nov + sqrt(a2 + (1.0 - a2) * nov * nov));
  pdf = d_ggx(noh, max(a, 1e-3)) * g1 / (4.0 * nov);
  return d;
}
// The whole thing in one call, for the water and glass pass: what a surface at p mirrors. a: distance.
vec4 mirror_ray(vec3 p, vec3 n, vec3 ng, vec3 v, float rough, vec2 u) {
  float pdf;
  vec3 d = mirror_dir(n, ng, v, rough, u, pdf);
  Seen s = see(ray_start(p, ng, F.eye), d, mirror_mask(rough) | MASK_BODY, rough, 0.0);
  return vec4(s.light, s.t);
}
#endif
