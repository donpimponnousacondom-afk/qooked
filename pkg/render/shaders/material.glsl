// How every shader reads a material. Include common.glsl first.
//   material_sample      a surface seen by the camera: four texture reads
//   material_sample_lod  a surface hit by a ray: three reads, no normal map
//   material_opacity     whether a ray passes through a hole: one read
//   material_parallax    relief: moves uv along the view, up to 11 reads, none beyond MAT_RELIEF_FAR
//   material_shadow      relief: how much of a light reaches this point of the relief, 5 reads
// The images are made by materials_make.blood and mat_*.comp.
#ifndef MATERIAL_GLSL
#define MATERIAL_GLSL

struct Surf { vec3 albedo; float opacity; vec3 n; float rough; float metal; float cavity; float height; vec3 glow; float f0; };

const float MAT_RELIEF_FAR = 320.0;   // map units from the eye where relief has become flat

// Skins and sprites do not repeat: half a texel from the border the picture ends.
vec2 material_uv(Material m, vec2 uv) {
  if ((m.flags & MAT_SKIN) == 0u) return uv;
  vec2 half_texel = 0.5 / max(m.size, vec2(1.0));
  return clamp(uv, half_texel, 1.0 - half_texel);
}

// How much of the usual shine a surface gets. Quake's pictures are painted dark, for lamps twice as bright as white: their stone scatters
// two hundredths of the light, real stone a fifth. Against that the 4 % that every polished thing mirrors would be as strong as the
// wall itself and turn all colours grey. So shine is measured in the units of the picture; what is smooth keeps more of it.
float material_shine(Material m, vec3 albedo, float rough) {
  if ((m.flags & MAT_LIQUID) != 0u) return m.reflectance;
  float k = clamp(luminance(albedo) * 5.0, 0.05, 1.0);
  return m.reflectance * mix(1.0, k, smoothstep(0.1, 0.5, rough) * 0.3 + 0.7);
}

vec2 material_xy(vec2 v) { return (v * 255.0 - 128.0) / 127.0; }

// pad[0]: picture of the fine detail, 0 for none. pad[1]: how often it repeats per texture; negative: its grain runs along s.
Surf material_sample(Material m, vec2 uv, vec2 duvdx, vec2 duvdy, vec3 T, vec3 B, vec3 N) {
  vec2 at = material_uv(m, uv);
  vec4 a = textureGrad(S2D(m.albedo, ANISO_REPEAT), at, duvdx, duvdy);
  vec4 b = textureGrad(S2D(m.normal, ANISO_REPEAT), at, duvdx, duvdy);
  vec4 c = textureGrad(S2D(m.surface, ANISO_REPEAT), at, duvdx, duvdy);
  Surf s;
  s.albedo = to_linear(a.rgb);
  s.opacity = a.a;
  s.rough = b.z;
  s.metal = b.w;
  s.height = c.x;
  s.cavity = c.y;
  s.glow = s.albedo * c.z * m.glow;
  vec2 n = material_xy(b.xy);
  float z = sqrt(max(1.0 - dot(n, n), 0.04));
  if (m.pad[0] != 0u && m.detail > 0.0) {
    // The detail fades out where a pixel covers more than its smallest grains.
    float rate = uintBitsToFloat(m.pad[1]), k = abs(rate);
    vec2 dx = duvdx * m.size * k, dy = duvdy * m.size * k;
    float cover = max(dot(dx, dx), dot(dy, dy)), near = m.detail * clamp(1.4 - sqrt(cover) * 26.0, 0.0, 1.0);
    if (near > 0.0) {
      vec2 q = uv * m.size * k;
      if (rate < 0.0) { q = q.yx; dx = dx.yx; dy = dy.yx; }
      vec4 d = textureGrad(S2D(m.pad[0], ANISO_REPEAT), q, dx, dy);
      vec2 dn = material_xy(d.xy);
      if (rate < 0.0) dn = dn.yx;
      near *= 1.0 - c.z;
      n += dn * near;
      s.rough = clamp(s.rough + (d.z - 0.5) * near * 0.6, 0.05, 1.0);
      s.albedo *= max(1.0 + (d.w - 0.5) * near * 0.9, 0.0);
    }
  }
  // T and B may be stretched or missing (a texture seen from its edge): then the face's normal stays.
  vec3 t = normalize(T), bb = normalize(B);
  bool good = dot(T, T) > 1e-12 && dot(B, B) > 1e-12;
  s.n = good ? normalize(t * n.x + bb * n.y + N * z) : N;
  s.f0 = material_shine(m, s.albedo, s.rough);
  return s;
}

Surf material_sample_lod(Material m, vec2 uv, float lod) {
  uv = material_uv(m, uv);
  vec4 a = textureLod(S2D(m.albedo, LINEAR_REPEAT), uv, lod), b = textureLod(S2D(m.normal, LINEAR_REPEAT), uv, lod);
  Surf s;
  s.albedo = to_linear(a.rgb);
  s.opacity = a.a;
  s.n = vec3(0.0, 0.0, 1.0);   // rays use the normal of the face
  s.rough = b.z;
  s.metal = b.w;
  s.cavity = 1.0;
  s.height = 1.0;
  s.glow = (m.flags & MAT_GLOWS) != 0u ? s.albedo * textureLod(S2D(m.surface, LINEAR_REPEAT), uv, lod).z * m.glow : vec3(0.0);
  s.f0 = material_shine(m, s.albedo, s.rough);
  return s;
}

float material_opacity(Material m, vec2 uv, float lod) { return textureLod(S2D(m.albedo, LINEAR_REPEAT), material_uv(m, uv), lod).a; }

// Moves uv to where the line of sight meets the relief. view_ts: from the surface to the eye, along T, B, N. dist: map units from the
// eye. self_shadow: how open the point found is to light from all around, 1 on the tops.
vec2 material_parallax(Material m, vec2 uv, vec2 duvdx, vec2 duvdy, vec3 view_ts, float dist, out float self_shadow) {
  self_shadow = 1.0;
  float fade = clamp(1.5 - 1.5 * dist / MAT_RELIEF_FAR, 0.0, 1.0);
  if (m.relief <= 0.0 || fade <= 0.0 || (m.flags & (MAT_FENCE | MAT_LIQUID | MAT_SKY | MAT_SKIN)) != 0u) return uv;
  float slant = max(view_ts.z, 0.22);   // seen from the side, relief would slide over the wall
  // Way in uv while sinking through the whole relief.
  vec2 way = -view_ts.xy / slant * (m.relief * fade) / m.size;
  vec2 texels = vec2(textureSize(tex2d[nonuniformEXT(m.surface)], 0));
  float lod = 0.5 * log2(max(max(dot(duvdx * texels, duvdx * texels), dot(duvdy * texels, duvdy * texels)), 1.0));
  // No more steps than the way has pixels.
  float moved = length(way * texels) / exp2(lod);
  if (moved < 0.3) return uv;
  int steps = int(clamp(moved * 1.2, 3.0, 9.0));
  float step_h = 1.0 / float(steps), depth = 0.0, over = 0.0, was = 0.0;
  vec2 at = uv;
  for (int i = 0; i <= steps; i++) {
    over = (1.0 - textureLod(S2D(m.surface, LINEAR_REPEAT), at, lod).x) - depth;   // depth of the relief below the ray
    if (over <= 0.0) break;
    was = over;
    depth += step_h;
    at += way * step_h;
  }
  // Where the two straight pieces cross.
  float back = depth > 0.0 ? clamp(over / min(over - was, -1e-5), 0.0, 1.0) : 0.0;
  at -= way * step_h * back;
  depth -= step_h * back;
  self_shadow = 1.0 - 0.35 * fade * clamp(depth * 1.4 - 0.4, 0.0, 1.0);
  return at;
}

// How much of a light the relief lets through, 0..1. light_ts: to the light, along T, B, N.
float material_shadow(Material m, vec2 uv, float height, vec3 light_ts, float dist) {
  float fade = clamp(1.5 - 1.5 * dist / MAT_RELIEF_FAR, 0.0, 1.0);
  if (m.relief <= 0.0 || fade <= 0.0 || light_ts.z <= 0.02 || (m.flags & (MAT_FENCE | MAT_LIQUID | MAT_SKY | MAT_SKIN)) != 0u) return 1.0;
  vec2 way = light_ts.xy / max(light_ts.z, 0.15) * m.relief / m.size;
  float block = 0.0;
  for (int i = 1; i <= 5; i++) {
    float t = (float(i) - 0.4) / 5.0 * (1.0 - height);
    block = max(block, (textureLod(S2D(m.surface, LINEAR_REPEAT), uv + way * t, 0.0).x - height - t) * (6.0 - float(i)));
  }
  return 1.0 - fade * clamp(block * 1.2, 0.0, 1.0);
}
#endif
