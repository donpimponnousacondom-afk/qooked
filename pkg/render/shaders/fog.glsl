// Fog that lights shine through: F.img.fog holds what is gathered between the eye and a depth. Owner: the air job.
#ifndef FOG_GLSL
#define FOG_GLSL
#define FOG_FAR 4096.0
// Slices get thicker with distance.
float fog_slice(float viewz) { return sqrt(clamp(viewz / FOG_FAR, 0.0, 1.0)); }
vec3 fog_apply(vec3 color, vec2 uv, float viewz) {
  if (F.img.fog == 0) return color;
  vec4 f = textureLod(S3D(F.img.fog, LINEAR_CLAMP), vec3(uv, fog_slice(viewz)), 0.0);
  return color * f.a + f.rgb;
}
#endif
