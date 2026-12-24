// Noise whose error looks smooth to the eye: blue noise from tools/noise/blue_noise.py. Include it after PUSH(...).
#ifndef NOISE_GLSL
#define NOISE_GLSL
// Four numbers 0..1 for a pixel, new in every frame. `slot` tells the uses within one frame apart.
vec4 blue(ivec2 px, uint slot) {
  // Steps of the golden ratio's relatives (Roberts' R4 sequence): each pixel by itself covers 0..1 evenly over time.
  const vec4 step4 = vec4(0.8566748838545029, 0.733891856627126, 0.6287067210378087, 0.5385972572236101);
  if (F.img.noise != 0) {
    ivec2 at = (px + ivec2(slot * 37u, slot * 71u)) & 127;
    return fract(texelFetch(tex2d[F.img.noise], at, 0) + 0.5 / 256.0 + step4 * float(F.frame & 1023u));
  }
  vec2 p = vec2(px) + 5.588238 * float((F.frame + slot * 17u) & 63u);
  float a = fract(52.9829189 * fract(dot(p, vec2(0.06711056, 0.00583715))));
  float b = fract(52.9829189 * fract(dot(p.yx + 47.0, vec2(0.06711056, 0.00583715))));
  return fract(vec4(a, b, a * 7.0 + b, b * 11.0 + a));
}
#endif
