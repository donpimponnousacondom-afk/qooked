// How surfaces shine: GGX with Smith's shadowing and Schlick's Fresnel, as in most engines.
#ifndef BRDF_GLSL
#define BRDF_GLSL
float d_ggx(float noh, float a) { float a2 = a * a; float d = (noh * a2 - noh) * noh + 1.0; return a2 / (PI * d * d); }
// Smith's height-correlated term, already divided by 4 * nol * nov.
float v_smith(float nov, float nol, float a) {
  float a2 = a * a;
  float gv = nol * sqrt((nov - a2 * nov) * nov + a2);
  float gl = nov * sqrt((nol - a2 * nol) * nol + a2);
  return 0.5 / max(gv + gl, 1e-6);
}
// Seen from the side everything mirrors, except what hardly mirrors at all (Lagarde and de Rousiers 2014).
vec3 f_schlick(vec3 f0, float voh) { return f0 + (max(vec3(min(50.0 * f0.g, 1.0)), f0) - f0) * pow(1.0 - clamp(voh, 0.0, 1.0), 5.0); }
// What a surface makes of evenly spread light from its mirror direction (Karis 2013, fit by Lazarov): f0 * x + y.
vec2 env_brdf(float rough, float nov) {
  const vec4 c0 = vec4(-1.0, -0.0275, -0.572, 0.022);
  const vec4 c1 = vec4(1.0, 0.0425, 1.04, -0.04);
  vec4 r = rough * c0 + c1;
  float a004 = min(r.x * r.x, exp2(-9.28 * nov)) * r.x + r.y;
  return vec2(-1.04, 1.04) * a004 + r.zw;
}
// The same for f_schlick() above, whose edge shine fades with f0, and right for rough surfaces seen at a flat angle too: there env_brdf()
// gives a third of the truth, and for dark stone several times too much. Fitted to sums over sample_vndf(), 9 % off on average.
// Columns: powers of the roughness, rows: powers of sqrt(nov).
vec2 env_parts(float rough, float nov) {   // x: share of f0, y: share of the edge shine
  const mat4 X = mat4(-0.7461, 4.7121, -3.8287, 0.792,
                      6.2944, -30.381, 45.7097, -20.9834,
                      -7.6117, 50.372, -92.2436, 47.8993,
                      3.0661, -25.7425, 50.8221, -27.8477);
  const mat4 Y = mat4(2.0749, -6.1622, 5.9769, -1.8856,
                      -7.2027, 26.8363, -32.6249, 12.9969,
                      8.839, -38.3569, 52.0054, -22.5165,
                      -3.6606, 17.607, -25.3718, 11.4452);
  float s = sqrt(clamp(nov, 0.0, 1.0));
  vec4 t = vec4(1.0, s, s * s, s * s * s), r = vec4(1.0, rough, rough * rough, rough * rough * rough);
  return max(vec2(dot(t, X * r), dot(t, Y * r)), 0.0);
}
vec3 env_share(vec3 f0, float rough, float nov) {
  vec2 e = env_parts(rough, nov);
  return f0 * e.x + max(vec3(min(50.0 * f0.g, 1.0)), f0) * e.y;
}
// A microfacet normal as seen from v (Heitz 2018). v and the result in the space of the surface (z = normal).
vec3 sample_vndf(vec3 v, float a, vec2 u) {
  vec3 vh = normalize(vec3(a * v.xy, v.z));
  float l = dot(vh.xy, vh.xy);
  vec3 t1 = l > 0.0 ? vec3(-vh.y, vh.x, 0.0) / sqrt(l) : vec3(1, 0, 0);
  vec3 t2 = cross(vh, t1);
  float r = sqrt(u.x), phi = 2.0 * PI * u.y;
  float p1 = r * cos(phi), p2 = r * sin(phi), s = 0.5 * (1.0 + vh.z);
  p2 = (1.0 - s) * sqrt(max(0.0, 1.0 - p1 * p1)) + s * p2;
  vec3 nh = p1 * t1 + p2 * t2 + sqrt(max(0.0, 1.0 - p1 * p1 - p2 * p2)) * vh;
  return normalize(vec3(a * nh.xy, max(0.0, nh.z)));
}
vec3 sample_cosine(vec3 n, vec2 u) {
  float z = 1.0 - 2.0 * u.x, r = sqrt(max(0.0, 1.0 - z * z)), phi = 2.0 * PI * u.y;
  vec3 d = n + vec3(r * cos(phi), r * sin(phi), z);
  float l = dot(d, d);
  return l > 1e-6 ? d / sqrt(l) : n;
}
#endif
