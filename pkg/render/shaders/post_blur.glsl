// Shared by the passes of motion blur (McGuire et al. 2012, Jimenez 2014). Needs common.glsl.
// Velocities are half of the trail in pixels of the window: a point is smeared from -v to +v.
vec2 velocity(ivec2 q, float gain, vec2 size, float most) {
  vec2 v = FETCH(F.img.gb_motion, q).xy * size * (0.5 * gain);
  float l = length(v);
  return l > most ? v * (most / l) : v;
}
