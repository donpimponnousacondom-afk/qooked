// What a single light does to a surface. The lamps of a map follow id's and ericw's light tools and are fitted to the light maps
// (lights_parse.blood, lights_fit.blood). Moving lights use Hexenlicht's formula (GPL-2.0-or-later, RENDERER.md, R81), which goes
// back to Quake II RTX. Include it after PUSH(...).
#ifndef LIGHTS_GLSL
#define LIGHTS_GLSL
// Fades a light out towards its range, so that lists may end there.
float light_window(float d, float range) { float x = d / range; x *= x; x = clamp(1.0 - x * x, 0.0, 1.0); return x * x; }

// Light.falloff: bits 0..11 the core in units, 12..14 the angle scale in quarters, bit 15 steep, bits 16..31 the cosine where a spot
// is full.
// The core rounds off the peak at the lamp: light is radius^2 / (d^2 + core^2) instead of radius^2 / d^2.
float light_core2(Light l) { return sq(float(l.falloff & 0xfffu)); }

// What a face takes of the light of a lamp that it meets at an angle with this cosine. The tools that made the light maps give walls beside
// a lamp more than the cosine (`_anglescale`, 0.5 as a rule), and so mappers placed their lamps. Moving lights do the same: they are balls of fire.
float lamp_angle(Light l, float cosine) {
  float s = float(l.falloff >> 12 & 7u) * 0.25;
  return cosine <= 0.0 ? 0.0 : 1.0 - s + s * cosine;
}

// Irradiance / pi that light `l` gives a surface at p that faces it, without shadows. L: direction to it, d: distance.
vec3 light_arrives(Light l, vec3 p, out vec3 L, out float d) {
  if (l.kind == LIGHT_SUN) { L = l.org; d = 1e5; return l.color; }
  vec3 to = l.org - p;
  float d2 = dot(to, to);
  d = sqrt(d2);
  L = to / max(d, 1e-3);
  if (d >= l.range) return vec3(0);
  float c2 = light_core2(l);
  float k = l.radius * l.radius / (d2 + c2);
  if ((l.falloff & 0x8000u) != 0) k *= c2 / (d2 + c2);
  if (l.cone > -1.0) k *= smoothstep(l.cone, float(l.falloff >> 16) / 32767.5 - 1.0, dot(-L, l.dir));
  return l.color * ((1.0 / PI) * k * light_window(d, l.range));
}

// All moving lights on a surface, without shadows: for places that rays hit.
vec3 moving_lights(vec3 p, vec3 n) {
  vec3 sum = vec3(0), L;
  float d;
  for (uint i = F.map_lights; i < F.num_lights; i++) {
    Light l = F.lights.at[i];
    vec3 e = light_arrives(l, p, L, d);
    sum += e * lamp_angle(l, dot(n, L));
  }
  return sum;
}

// The lights of the map that can reach a place: x first item, y number of items in light_items. The normal pulls the place off its wall.
uvec2 light_list(vec3 p, vec3 n) {
  ivec3 c = ivec3(floor((p + n * 4.0 - F.light_min) / F.light_cell));
  if (any(lessThan(c, ivec3(0))) || any(greaterThanEqual(c, ivec3(F.light_dim)))) return uvec2(0);
  uvec2 cell = F.light_cells.at[uint(c.x) + F.light_dim.x * (uint(c.y) + F.light_dim.y * uint(c.z))];
  return uvec2(cell.x, cell.y & 255u);
}

// Light of the map that no lamp explains: the mapper's bounces and minimum light, irradiance / pi, smooth over the cells of the grid. It
// makes the picture as bright as the light map. Everything that is there without rays has it in the light map already.
vec3 light_rest(vec3 p, vec3 n) {
  // Half a cell away from the surface: what lies behind a wall or below a walkway does not light it.
  vec3 at = (p + n * 28.0 - F.light_min) / F.light_cell - 0.5;
  ivec3 a = ivec3(floor(at)), top = ivec3(F.light_dim) - 1;
  vec3 k = at - vec3(a), sum = vec3(0);
  if (any(lessThan(top, ivec3(0)))) return sum;
  for (int i = 0; i < 8; i++) {
    ivec3 o = ivec3(i & 1, i >> 1 & 1, i >> 2);
    uvec3 c = uvec3(clamp(a + o, ivec3(0), top));
    vec3 w = mix(1.0 - k, k, vec3(o));
    uint bits = F.light_cells.at[c.x + F.light_dim.x * (c.y + F.light_dim.y * c.z)].y;
    vec3 v = vec3(bits >> 8 & 255u, bits >> 16 & 255u, bits >> 24) / 255.0;
    sum += v * v * (4.0 * w.x * w.y * w.z);
  }
  return sum;
}
#endif
