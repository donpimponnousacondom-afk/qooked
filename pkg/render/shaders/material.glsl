// How every shader reads a material. Owner: the material job; this is a plain first version so that others can go on.
#ifndef MATERIAL_GLSL
#define MATERIAL_GLSL
struct Surf { vec3 albedo; float opacity; vec3 n; float rough; float metal; float cavity; float height; vec3 glow; float f0; };

// uv: 1.0 is one whole texture. T, B: directions in the world in which s and t grow, N: normal of the face.
Surf material_sample(Material m, vec2 uv, vec2 dx, vec2 dy, vec3 T, vec3 B, vec3 N) {
  vec4 a = textureGrad(S2D(m.albedo, ANISO_REPEAT), uv, dx, dy);
  vec4 b = textureGrad(S2D(m.normal, ANISO_REPEAT), uv, dx, dy);
  vec4 c = textureGrad(S2D(m.surface, ANISO_REPEAT), uv, dx, dy);
  Surf s;
  s.albedo = to_linear(a.rgb);
  s.opacity = a.a;
  vec2 t = b.xy * 2.0 - 1.0;
  s.n = normalize(T * t.x + B * t.y + N * sqrt(max(0.05, 1.0 - dot(t, t))));
  s.rough = b.z;
  s.metal = b.w;
  s.height = c.x;
  s.cavity = c.y;
  s.glow = s.albedo * c.z * m.glow;
  s.f0 = m.reflectance;
  return s;
}

// For places that rays hit: no relief, one chosen mip.
Surf material_sample_lod(Material m, vec2 uv, float lod) {
  vec4 a = textureLod(S2D(m.albedo, LINEAR_REPEAT), uv, lod);
  vec4 b = textureLod(S2D(m.normal, LINEAR_REPEAT), uv, lod);
  vec4 c = textureLod(S2D(m.surface, LINEAR_REPEAT), uv, lod);
  Surf s;
  s.albedo = to_linear(a.rgb);
  s.opacity = a.a;
  s.n = vec3(0, 0, 1);
  s.rough = b.z;
  s.metal = b.w;
  s.height = c.x;
  s.cavity = c.y;
  s.glow = s.albedo * c.z * m.glow;
  s.f0 = m.reflectance;
  return s;
}

vec2 material_parallax(Material m, vec2 uv, vec2 dx, vec2 dy, vec3 view_ts, float dist, out float shadow) { shadow = 1.0; return uv; }
#endif
