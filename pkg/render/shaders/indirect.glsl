// What the passes of bounced light share: small versions of the surfaces, tests whether two places belong together, the form in which
// bounced light is stored. Include it after PUSH(...) and view.glsl.
//
// Bounced light is gathered around the normal of the face, not of the relief, so that a whole wall may share its rays. Three images hold it:
//   A  rgb mean radiance over the cosine (= irradiance / pi of the bare face), a: openness
//   B  xyz mean of direction * luminance, w: depends on the pass (length of the past, share of sky)
//   C  rgb what a rough surface mirrors to the eye, from the same rays, without its reflectance (env_share)
// `bounce_on()` turns that into the light on a normal with relief, for every pixel of the full picture.
#ifndef INDIRECT_GLSL
#define INDIRECT_GLSL

// A surface at the small size: x view depth, y face normal (2 x 12 bits), flags (5 bits from bit 24), which full pixel it stands for (2 bits from bit 29).
struct Geo { float viewz; vec3 ng; uint flags; ivec2 px; bool sky; };

uvec2 geo_pack(float viewz, vec3 ng, uint flags, uint corner) {
  uvec2 o = uvec2(clamp(oct_encode(ng) * 0.5 + 0.5, 0.0, 1.0) * 4095.0 + 0.5);
  return uvec2(floatBitsToUint(viewz), o.x | (o.y << 12) | ((flags & 31u) << 24) | (corner << 29));
}
Geo geo_unpack(uvec2 g, ivec2 lo, int step_) {
  Geo r;
  r.viewz = uintBitsToFloat(g.x);
  r.ng = oct_decode(vec2(g.y & 4095u, (g.y >> 12) & 4095u) / 4095.0 * 2.0 - 1.0);
  r.flags = (g.y >> 24) & 31u;
  uint c = g.y >> 29;
  r.px = step_ == 1 ? lo : lo * 2 + ivec2(c & 1u, (c >> 1) & 1u);
  r.sky = r.viewz >= SKY_Z * 0.5;
  return r;
}
Geo geo_at(uint img, ivec2 lo, int step_) { return geo_unpack(texelFetch(utex2d[img], lo, 0).xy, lo, step_); }
vec3 geo_pos(Geo g) { return px_pos(g.px, g.viewz); }
// Where the same thing was in the last frame's picture. Its jitter is not this one's.
vec3 geo_prev_pos(Geo g) { return F.prev_eye + prev_view_ray((vec2(g.px) + 0.5 - F.prev_jitter) / vec2(F.size)) * g.viewz; }

// How far off its plane a place may lie and still count as the same surface, in units.
float plane_slack(float viewz) { return 0.4 + 0.004 * viewz; }
float plane_weight(vec3 n, vec3 from_p, float slack) { return max(0.0, 1.0 - abs(dot(n, from_p)) / slack); }
float normal_weight(vec3 a, vec3 b, float from, float to) { return smoothstep(from, to, dot(a, b)); }

// Light on a surface with normal n whose face ng gathered (light, dir). Exact when n = ng. A single direction follows the cosine, light from
// everywhere the share of the half space that n can see.
float bounce_ratio(vec3 light, vec3 dir, vec3 n, vec3 ng) {
  float lum = luminance(light), len = length(dir);
  float even = 0.5 + 0.5 * dot(n, ng);
  if (lum <= 1e-7 || len <= 1e-7) return even;
  vec3 b = dir / len;
  float sharp = clamp((len / lum - 0.6667) * 3.0, 0.0, 1.0);
  float one = max(0.0, dot(b, n)) / max(dot(b, ng), 0.2);
  return clamp(mix(even, one, sharp), 0.0, 2.0);
}
vec3 bounce_on(vec3 light, vec3 dir, vec3 n, vec3 ng) { return light * bounce_ratio(light, dir, n, ng); }

// What a surface of this roughness mirrors in direction r, as far as the bounced light knows it. The part of the light that has a direction is
// taken as a lobe cos^k around it, as wide as the mean direction is short; the surface's own lobe widens it further.
vec3 bounce_shine(vec3 light, vec3 dir, vec3 r, vec3 ng, float rough) {
  float lum = luminance(light), len = length(dir);
  if (lum <= 1e-7 || len <= 1e-7) return light;
  float mean = clamp(len / lum, 0.0, 0.96), sharp = clamp((mean - 0.6667) * 3.0, 0.0, 1.0);
  float k = max((2.0 * mean - 1.0) / (1.0 - mean), 1.0);
  float a2 = max(sq(rough * rough), 1e-3), own = max((2.0 / a2 - 2.0) * 0.25, 0.3);
  k = k * own / (k + own);
  vec3 b = dir / len;
  return light * (1.0 - sharp + sharp * (k + 1.0) * 0.5 / max(dot(b, ng), 0.25) * pow(max(dot(b, r), 0.0), k));
}

// Rounds to what a half float can hold, up or down by chance. Cards may cut the rest off instead, and a mean over time that loses half a step
// in every frame ends up several percent too dark. Seed rnd() before.
vec4 to_half(vec4 v) { return uintBitsToFloat((floatBitsToUint(sane(v)) + (uint(rnd() * 8192.0) & 0x1fffu)) & 0xffffe000u); }

// Eight points in a disc, spread evenly (Vogel), to be turned by a random angle.
vec2 disc8(int i, float turn) {
  float r = sqrt((float(i) + 0.5) / 8.0), a = float(i) * 2.39996323 + turn;
  return r * vec2(cos(a), sin(a));
}
#endif
