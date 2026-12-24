// Whether the light of a lamp gets to a pixel: a ray to a random point of its ball. Include it last.
#ifndef DIRECT_RAYS_GLSL
#define DIRECT_RAYS_GLSL

// 1 if a ray to a random point of the ball gets there.
float arrives(Light l, Pixel p, vec3 L, float d, vec2 u) {
  vec3 from;
  if ((p.flags & GB_GUN) != 0) from = mix(p.pos, F.eye, 0.5);
  else {
    from = ray_start(p.pos, p.ng, F.eye);
    // Corners of models are smooth but their triangles are not: start higher where the lamp stands low over the triangle.
    if ((p.flags & GB_MODEL) != 0) from += p.ng * (0.6 * (1.0 - clamp(dot(p.ng, L), 0.0, 1.0))) + p.n * 0.2;
  }
  vec3 t, b;
  basis(L, t, b);
  float r = sqrt(u.x), phi = 2.0 * PI * u.y;
  vec3 disc = (t * cos(phi) + b * sin(phi)) * r;
  bool sun = l.kind == LIGHT_SUN;
  vec3 to = sun ? L + disc * tan(l.radius) : l.org + disc * l.radius - from;
  float len = length(to);
  return light_gets(from, to / len, sun ? 3e4 : max(len - 0.5, 0.01), sun, shadow_mask(l, p.flags)) ? 1.0 : 0.0;
}

uint lamp_count(uvec2 list) { return list.y + (F.num_lights - F.map_lights) + (F.sun != NONE ? 1 : 0); }
// First the lamps of the map that reach this place, then those that move, then the sun.
uint lamp_number(uint i, uvec2 list) {
  return i < list.y ? F.light_items.at[list.x + i] : i - list.y < F.num_lights - F.map_lights ? F.map_lights + i - list.y : F.sun;
}
#endif
