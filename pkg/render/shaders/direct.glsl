// What the direct_*.comp shaders share: light of one lamp on a pixel, tests whether two pixels lie on one surface.
#ifndef DIRECT_GLSL
#define DIRECT_GLSL

#ifdef BRDF_GLSL
// Light of one lamp on a surface without shadows. rgb of `diff`: irradiance / pi. `spec`: radiance towards the eye.
void lamp_on(Light l, Pixel p, vec3 f0, out vec3 diff, out vec3 spec, out vec3 L, out float d) {
  diff = spec = vec3(0);
  vec3 e = light_arrives(l, p.pos, L, d);
  float nol = dot(p.n, L);
  if (nol <= 0.0 || max3(e) <= 0.0) return;
  // The face itself decides where light ends: relief and smoothed corners fade out before it turns away.
  float edge = (p.flags & GB_MODEL) != 0 ? smoothstep(-0.05, 0.25, dot(p.ng, L)) : smoothstep(0.0, 0.06, dot(p.ng, L));
  e *= nol * edge;
  if (edge <= 0.0) return;

  // Shine of a ball: the point of it nearest to the mirror direction, and a lobe as much wider as the ball looks large
  // (Karis 2013, "Real Shading in Unreal Engine 4").
  float a = p.rough * p.rough;
  float size = l.kind == LIGHT_SUN ? l.radius : l.radius / max(d, l.radius);
  vec3 r = reflect(-p.v, p.n);
  vec3 off = r - L * dot(r, L);
  vec3 S = normalize(L + off * min(1.0, size / max(length(off), 1e-4)));
  float wide = min(1.0, a + 0.5 * size);
  vec3 h = normalize(S + p.v);
  float nov = max(dot(p.n, p.v), 0.02), noh = clamp(dot(p.n, h), 0.0, 1.0), voh = clamp(dot(p.v, h), 0.0, 1.0);
  vec3 fr = f_schlick(f0, voh);
  spec = e * PI * fr * min(d_ggx(noh, a) * sq(a / wide) * v_smith(nov, max(dot(p.n, S), 0.02), a), 1e3);
  // What is mirrored cannot be scattered as well.
  diff = e * (1.0 - f_schlick(vec3(p.f0), voh).g);
}

#endif

// Distance of a place from the plane of a pixel, in units that grow with distance: small means the same surface.
float off_plane(vec3 q, vec3 pos, vec3 ng, float viewz) { return abs(dot(q - pos, ng)) / (0.4 + 0.004 * viewz); }
#endif
