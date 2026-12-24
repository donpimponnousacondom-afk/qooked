// The sky: Quake's two small pictures as two layers of cloud on a curved shell, with stars and the sun behind them, or a panorama.
// sky_color() is for pixels that show the sky, sky_light() in rays.glsl for light. Owner: the air job (sky.blood fills SkyRef).
#ifndef SKY_GLSL
#define SKY_GLSL
layout(buffer_reference, scalar, buffer_reference_align = 4) readonly buffer SkyRef {
  uint back;           // RGBA16F, tiles: rgb light, a brightness of the picture 0..1
  uint front;          // RGBA16F, tiles: rgb light, a cover 0..1
  uint noise;          // RGBA8, tiles: xy bends, z billows, w fine grain
  uint pano;           // equirectangular panorama that replaces all of it, 0 for none
  vec4 back_shift;     // tiles that the layer moved: xy its picture, zw its noise
  vec4 front_shift;
  vec4 fine_shift;     // the fine noise of both
  vec3 sun_dir;        // towards the sun
  float sun_on;
  vec3 sun_color;      // irradiance / pi
  float detail;        // how much the noise may change the picture: follows the picture's own contrast
  vec3 haze;           // colour at the horizon
  float cover;         // 0: there is no front layer
  vec3 ground;         // light from below the horizon, for the cube only
  float gain;          // of the cube: makes the sky as bright as the mapper's sky light
  vec3 average;        // of the cube's upper half before `gain`
  float show;          // brightness of the picture itself
  vec3 star_color;
  float stars;         // share of cells with a star in it
  float boost;         // how far bright parts go beyond the picture
  float bright;        // where those begin
  float flat_light;    // how much of the cube is its average: calms bounces
  uint pano_soft;      // the panorama without its sun, for the cube: that one is a lamp
  float contrast;      // how much stronger light and dark of the clouds get
  vec2 turned_shift;   // SKY_TURN * front_shift.xy: wraps at other times than front_shift itself
};
#ifndef SKY_DATA
#define SKY_DATA SkyRef(F.spare[1])
#define SKY_PIXEL (2.0 * F.tan_x / float(F.size.x))
#define SKY_SHARP 1.0          // draw stars and the sun's disc
#endif

const float SKY_CURVE = 5.0;     // radius of the world in heights of the clouds: flat above, close at the horizon
// Where a direction meets the cloud shell, in heights. Smooth everywhere but at the horizon, which lies in haze. y: blur of the mip.
vec2 sky_plane(vec3 d, float pixel, out float spread) {
  float z = abs(d.z), c = sqrt(SKY_CURVE * SKY_CURVE * z * z + 2.0 * SKY_CURVE + 1.0);
  float t = c - SKY_CURVE * z;
  spread = pixel * t * inversesqrt(c / (SKY_CURVE + 1.0));
  return d.xy * t;
}
vec4 sky_tex(uint img, vec2 p, float spread, float size) {
  return textureLod(S2D(img, LINEAR_REPEAT), p, max(0.0, log2(spread * size)));
}

// Light of the back layer.
vec3 sky_back(SkyRef s, vec2 p, float spread) {
  vec4 n = sky_tex(s.noise, p * 0.37 + s.back_shift.zw, spread * 0.37, 512.0);
  vec4 f = sky_tex(s.noise, p * 1.9 + s.fine_shift.xy, spread * 1.9, 512.0);
  vec4 c = sky_tex(s.back, p + s.back_shift.xy + (n.xy - 0.5) * 0.10 + (f.xy - 0.5) * 0.03, spread, 512.0);
  float k = 1.0 + s.detail * ((f.z - 0.5) * 1.5 + (n.z - 0.5) * 0.9);
  return c.rgb * max(k, 0.1);
}
// Cover of the front layer without its fine grain. The picture is laid over itself once more, turned and larger, so that one does not
// see it repeat.
const mat2 SKY_TURN = mat2(0.36, 0.23, -0.23, 0.36);
float sky_cover(SkyRef s, vec2 p, float spread, vec2 bend, float billow) {
  float a = sky_tex(s.front, p + s.front_shift.xy + bend, spread, 512.0).a;
  float b = sky_tex(s.front, SKY_TURN * p + s.turned_shift + bend * 0.5, spread * 0.43, 512.0).a;
  return a * 0.62 + b * 0.48 + (billow - 0.5) * 0.5;
}
// How much cloud the front layer has at a place: a cover, before soft edges. rgb: its colour in the picture.
vec4 sky_front(SkyRef s, vec2 p, float spread, out vec2 bend) {
  vec4 n = sky_tex(s.noise, p * 0.43 + s.front_shift.zw, spread * 0.43, 512.0);
  vec4 f = sky_tex(s.noise, p * 2.3 + s.fine_shift.zw, spread * 2.3, 512.0);
  vec4 g = sky_tex(s.noise, p * 7.1 + s.fine_shift.zw * 3.0, spread * 7.1, 512.0);
  bend = (n.xy - 0.5) * 0.14 + (f.xy - 0.5) * 0.03;
  float d = sky_cover(s, p, spread, bend, f.z) + (n.z - 0.5) * 0.25 + (g.z - 0.5) * 0.16;
  return vec4(sky_tex(s.front, p + s.front_shift.xy + bend, spread, 512.0).rgb, d);
}

uint sky_hash(uvec3 v) {
  v = v * 1664525u + 1013904223u;
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
  v ^= v >> 16u;
  v.x += v.y * v.z;
  return v.x ^ (v.x >> 15u);
}
// Stars in a grid on the six sides of a cube. Smaller than a pixel they get dimmer, not smaller, so that they do not twinkle.
vec3 sky_stars(SkyRef s, vec3 d, float pixel) {
  vec3 a = abs(d);
  uint side = a.x >= a.y && a.x >= a.z ? (d.x > 0.0 ? 0u : 1u) : a.y >= a.z ? (d.y > 0.0 ? 2u : 3u) : (d.z > 0.0 ? 4u : 5u);
  vec3 q = side < 2u ? vec3(d.yz, a.x) : side < 4u ? vec3(d.xz, a.y) : vec3(d.xy, a.z);
  vec2 g = (atan(q.xy / q.z) * (2.0 / PI) + 0.5) * 72.0;       // cells of nearly the same size everywhere
  vec3 sum = vec3(0);
  for (int i = 0; i < 4; i++) {
    ivec2 cell = ivec2(floor(g - 0.5)) + ivec2(i & 1, i >> 1);
    if (any(lessThan(cell, ivec2(0))) || any(greaterThanEqual(cell, ivec2(72)))) continue;
    uint h = sky_hash(uvec3(cell, side));
    if (float(h & 1023u) / 1023.0 > s.stars) continue;
    vec2 at = vec2(cell) + 0.15 + 0.7 * vec2((h >> 10) & 255u, (h >> 18) & 255u) / 255.0;
    vec2 u = tan((at / 36.0 - 1.0) * (PI / 4.0));
    vec3 v = side < 2u ? vec3(side == 0u ? 1.0 : -1.0, u) : side < 4u ? vec3(u.x, side == 2u ? 1.0 : -1.0, u.y) : vec3(u, side == 4u ? 1.0 : -1.0);
    vec3 off = d - normalize(v);
    float size = 0.00055, w = max(size, pixel * 0.6), mag = float(h >> 26) / 63.0;
    mag *= mag;
    mag = 0.03 + mag * mag * mag * mag * 1.6;
    float warm = float((h >> 5) & 31u) / 31.0;
    sum += mag * (size * size) / (w * w) * exp(-dot(off, off) / (w * w)) * mix(vec3(0.75, 0.85, 1.25), vec3(1.2, 0.95, 0.7), warm);
  }
  return sum * s.star_color * 14.0;
}

vec3 sky_pano(uint img, vec3 d, float pixel) {
  vec2 uv = vec2(0.5 - atan(d.y, d.x) / (2.0 * PI), acos(clamp(d.z, -1.0, 1.0)) / PI);
  vec2 size = vec2(textureSize(tex2d[nonuniformEXT(img)], 0));
  float lod = max(0.0, log2(pixel * size.x / (2.0 * PI)));
  // It repeats around the horizon, but the ground does not go on behind the zenith.
  float edge = min(0.5, 0.5 * exp2(ceil(lod)) / size.y);
  return textureLod(S2D(img, LINEAR_REPEAT), vec2(uv.x, clamp(uv.y, edge, 1.0 - edge)), lod).rgb;
}

// `pixel`: size of a pixel in radians. `sharp` 0 leaves out what is too small or too bright for the cube.
vec3 sky_draw(SkyRef s, vec3 d, float pixel, float sharp) {
  if (s.pano != 0) return sky_pano(sharp > 0.0 ? s.pano : s.pano_soft, d, pixel) * s.show;
  float spread;
  vec2 p = sky_plane(d, pixel, spread);
  float up = abs(d.z), toward = s.sun_on * max(0.0, dot(d, s.sun_dir));
  vec3 c = sky_back(s, p * 0.8, spread * 0.8);
  float thin = 1.0;                                 // how much light comes through all clouds
  if (s.cover > 0.0) {
    vec2 q = p * 0.62 + vec2(0.37, 0.61), bend;      // lower, so its shapes are larger
    vec4 f = sky_front(s, q, spread * 0.62, bend);
    // Towards the light: the sun, or from above and a little aside. What lies on the way shades it.
    vec2 l = s.sun_on > 0.0 ? s.sun_dir.xy * inversesqrt(dot(s.sun_dir.xy, s.sun_dir.xy) + 0.05) : vec2(0.8, 0.45);
    float g = sky_cover(s, q + l * 0.05, spread * 0.62 + 0.012, bend, sky_tex(s.noise, (q + l * 0.05) * 2.3 + s.fine_shift.zw, spread + 0.02, 512.0).z);
    float h = sky_cover(s, q + l * 0.13, spread * 0.62 + 0.03, bend, 0.5);
    float solid = smoothstep(0.26, 0.78, f.a) * s.cover;
    // Bright where the cloud gets thinner towards the light, darker where more of it lies there and in its thick middle.
    float shade = 1.12 + 1.1 * (f.a - g) + 0.7 * (f.a - h) - 0.35 * max(0.0, f.a - 0.55);
    vec3 cloud = f.rgb * mix(1.0, clamp(shade, 0.45, 1.8), min(1.0, s.detail * 1.6));
    float over = smoothstep(0.2, 0.8, h);
    c *= 1.0 - 0.3 * over * s.cover * min(1.0, s.detail * 1.6);   // the layer above lies in its shadow
    c = mix(c, cloud, solid);
    thin = 1.0 - 0.85 * solid;
    // Edges in front of the sun light up.
    c += s.sun_color * (pow(toward, 24.0) * 0.12 * solid * (1.0 - solid) * 4.0);
  }
  // Soft edges, two layers and fine noise eat half of the contrast that the picture has. Give it back around the average.
  c *= clamp(pow(max(luminance(c), 1e-5) / max(luminance(s.haze), 1e-5), s.contrast), 0.15, 2.5);
  c += c * s.boost * smoothstep(s.bright, s.bright * 3.0, luminance(c));
  c += s.sun_color * thin * (0.03 * pow(toward, 12.0) + 0.12 * pow(toward, 180.0));
  c = mix(c, s.haze, exp(-up * 9.0));
  if (sharp > 0.0) {
    if (s.stars > 0.0) c += sky_stars(s, d, pixel) * thin * smoothstep(0.0, 0.25, up);
    // Half a degree wide, soft at its edge.
    if (toward > 0.999) c += s.sun_color * min(40.0, 40.0 * thin * thin) * smoothstep(0.99994, 0.99997, toward);
  }
  return c * s.show;
}

vec3 sky_color(vec3 dir) {
#ifdef RAYS_GLSL
  if (F.spare[1] == 0ul) return sky_light(dir, 0.0);
#endif
  return sky_draw(SKY_DATA, normalize(dir), SKY_PIXEL, SKY_SHARP);
}
#endif
