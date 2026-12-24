// Fog that lights shine through: F.img.fog holds what is gathered between the eye and a depth. Owner: the air job.
#ifndef FOG_GLSL
#define FOG_GLSL
#define FOG_FAR 4096.0
// Slices get thicker with distance.
float fog_slice(float viewz) { return sqrt(clamp(viewz / FOG_FAR, 0.0, 1.0)); }
float fog_depth(float w) { return w * w * FOG_FAR; }

layout(buffer_reference, scalar, buffer_reference_align = 4) readonly buffer FogSkyRef { uint skip[3]; uint pano; };   // head of SkyRef
// Through how much of a map's fog the sky still shows: most of it above, for its clouds make the mood (Quakespasm's r_skyfog leaves half),
// nothing at the horizon. A photo that the player chose shows further down: the fog of the map was mixed for the drawn sky.
float fog_sky(vec2 uv) {
  vec3 d = normalize(F.fwd + F.right * (F.tan_x * (2.0 * uv.x - 1.0 - F.shift.x)) - F.up * (F.tan_y * (2.0 * uv.y - 1.0 - F.shift.y)));
  bool photo = F.spare[1] != 0ul && FogSkyRef(F.spare[1]).pano != 0u;
  return 0.85 * smoothstep(0.0, photo ? 0.25 : 0.4, abs(d.z));
}
vec3 fog_apply(vec3 color, vec2 uv, float viewz) {
  if (F.img.fog == 0) return color;
  vec4 f = textureLod(S3D(F.img.fog, LINEAR_CLAMP), vec3(uv, fog_slice(viewz)), 0.0);
  if (viewz >= SKY_Z * 0.5 && F.fog.a > 0.0 && F.contents >= CONTENTS_EMPTY) {
    float a = max(f.a, fog_sky(uv));
    f = vec4(f.rgb * ((1.0 - a) / max(1.0 - f.a, 1e-3)), a);
  }
  return color * f.a + f.rgb;
}
#endif
