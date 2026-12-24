// Whether the light of a lamp gets to a pixel: a ray to a random point of its ball, and the relief of the wall. Include it last.
#ifndef DIRECT_RAYS_GLSL
#define DIRECT_RAYS_GLSL

// The relief of the wall at this pixel, so that joints lie in the shadow of their bricks when the lamp stands low over the wall. The
// picture of the surfaces keeps no texture coordinates: a ray a few units long finds the face again.
struct Relief { bool on; Material m; vec2 uv; float height; vec3 T, B; float dist; };
Relief find_relief(ivec2 px, Pixel p) {
  Relief relief;
  relief.on = false;
#ifdef RAYS
  float dist = distance(p.pos, F.eye);
  if (F.quality < 2 || dist > MAT_RELIEF_FAR || (p.flags & (GB_MODEL | GB_GUN | GB_LIQUID)) != 0) return relief;
  vec3 dir = (p.pos - F.eye) / dist;
  Hit h = trace(F.eye, dir, max(dist * 0.998 - 0.5, 0.0), dist * 1.002 + 0.5, MASK_WORLD);
  if (!h.hit) return relief;
  HitInfo s = hit_info(h, F.eye, dir);
  if (s.face == NONE || s.kind != KIND_SOLID) return relief;
  relief.m = F.materials.at[s.material];
  if (relief.m.relief <= 0.0) return relief;
  Face f = F.faces.at[s.face];
  mat3 turn = mat3(F.insts.at[h.inst].xform);
  vec3 T = turn * f.s.xyz, B = turn * f.t.xyz;
  relief.T = normalize(T - p.ng * dot(p.ng, T));
  relief.B = normalize(B - p.ng * dot(p.ng, B));
  relief.height = FETCH(F.img.gb_motion, px).a;
  relief.dist = dist;
  // Where material_parallax() put this pixel: along the view, as deep as its height says.
  float fade = clamp(1.5 - 1.5 * dist / MAT_RELIEF_FAR, 0.0, 1.0);
  vec3 v = vec3(dot(p.v, relief.T), dot(p.v, relief.B), dot(p.v, p.ng));
  relief.uv = s.uv - v.xy / max(v.z, 0.22) * (relief.m.relief * fade * (1.0 - relief.height)) / relief.m.size;
  relief.on = true;
#endif
  return relief;
}
float relief_lets(Relief relief, Pixel p, vec3 L) {
  return relief.on ? material_shadow(relief.m, relief.uv, relief.height, vec3(dot(L, relief.T), dot(L, relief.B), dot(L, p.ng)), relief.dist) : 1.0;
}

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
  return light_gets(from, to / len, sun ? 3e4 : max(len - 0.5, 0.01), sun) ? 1.0 : 0.0;
}

uint lamp_count(uvec2 list) { return list.y + (F.num_lights - F.map_lights) + (F.sun != NONE ? 1 : 0); }
// First the lamps of the map that reach this place, then those that move, then the sun.
uint lamp_number(uint i, uvec2 list) {
  return i < list.y ? F.light_items.at[list.x + i] : i - list.y < F.num_lights - F.map_lights ? F.map_lights + i - list.y : F.sun;
}
#endif
