// What a single light does to a surface. Formulas after Hexenlicht (GPL-2.0-or-later, RENDERER.md, R74 to R109), which took them
// from Quake II RTX and fitted them to Quake's brightness. Include it after PUSH(...).
#ifndef LIGHTS_GLSL
#define LIGHTS_GLSL
// Fades a light out towards its range, so that lists may end there.
float light_window(float d, float range) { float x = d / range; x *= x; x = clamp(1.0 - x * x, 0.0, 1.0); return x * x; }

// Irradiance / pi that light `l` gives a surface at p that faces it, without shadows. L: direction to it, d: distance.
vec3 light_arrives(Light l, vec3 p, out vec3 L, out float d) {
  if (l.kind == LIGHT_SUN) { L = l.org; d = 1e5; return l.color; }
  vec3 to = l.org - p;
  d = length(to);
  L = to / max(d, 1e-3);
  if (d >= l.range) return vec3(0);
  float s = l.radius / max(d, l.radius);
  float ball = 2.0 * (1.0 - sqrt(max(0.0, 1.0 - s * s)));      // solid angle / pi
  float spot = l.cone > -1.0 ? smoothstep(l.cone, mix(l.cone, 1.0, 0.3), dot(-L, l.dir)) : 1.0;
  return l.color * (1.0 / PI) * ball * light_window(d, l.range) * spot;
}

// All moving lights on a surface, without shadows: for places that rays hit.
vec3 moving_lights(vec3 p, vec3 n) {
  vec3 sum = vec3(0), L;
  float d;
  for (uint i = F.map_lights; i < F.num_lights; i++) {
    vec3 e = light_arrives(F.lights.at[i], p, L, d);
    sum += e * max(0.0, dot(n, L));
  }
  return sum;
}

// The lights of the map that can reach a place: x first item, y number of items in light_items. The normal pulls the place off its wall.
uvec2 light_list(vec3 p, vec3 n) {
  ivec3 c = ivec3(floor((p + n * 4.0 - F.light_min) / F.light_cell));
  if (any(lessThan(c, ivec3(0))) || any(greaterThanEqual(c, ivec3(F.light_dim)))) return uvec2(0);
  return F.light_cells.at[uint(c.x) + F.light_dim.x * (uint(c.y) + F.light_dim.y * uint(c.z))];
}
#endif
