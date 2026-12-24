// Colour spaces and curves of the post passes. Needs common.glsl.
#ifndef POST_CURVE_GLSL
#define POST_CURVE_GLSL
// Brightness and two colour differences: small boxes around a neighbourhood fit colours better in it than in RGB.
vec3 to_ycocg(vec3 c) { return vec3(dot(c, vec3(0.25, 0.5, 0.25)), dot(c, vec3(0.5, 0.0, -0.5)), dot(c, vec3(-0.25, 0.5, -0.25))); }
vec3 from_ycocg(vec3 c) { return vec3(c.x + c.y - c.z, c.x + c.z, c.x - c.y - c.z); }

// Squeezes light into 0..1 so that one hot sample cannot outweigh its neighbours, and back (Karis 2014).
vec3 squeeze(vec3 c) { return c / (1.0 + max3(c)); }
vec3 unsqueeze(vec3 c) { return c / max(1.0 - max3(c), 1e-4); }

// Straight up to `knee`, then a shoulder of the same slope that ends at `peak`.
vec3 shoulder(vec3 x, float knee, float peak) {
  float r = peak - knee;
  vec3 t = max(x - knee, 0.0) / r;
  // Between an exponential, which gets white early, and a hyperbola, which never quite does.
  vec3 y = mix(1.0 - exp(-t), t / (1.0 + t), 0.5);
  return min(x, vec3(knee)) + r * y;
}

// Curve 1, Qooked's own: Quake's tones as they are up to the middle, a soft shoulder above. Mostly per channel, so that hot lava
// goes from red over orange to yellow; a part keeps the hue, so that it does not turn into lemonade.
vec3 curve_qooked(vec3 c, float peak) {
  // The toe of film: what is nearly black gets a little blacker, so that haze and bounced light leave the shadows deep. Not more: a wall at
  // a thousandth of white must still be a wall.
  float l = luminance(c);
  c *= (l + 0.0004) / (l + 0.0012);
  float knee = peak > 1.0 ? 1.0 : 0.45;
  vec3 each = shoulder(c, knee, peak);
  float m = max(max3(c), 1e-6);
  vec3 hue = c * (shoulder(vec3(m), knee, peak).x / m);
  return mix(each, hue, 0.35);
}

// Curve 2: John Hable's from Uncharted 2, scaled so that white at 8 is white.
vec3 hable(vec3 x) { return ((x * (0.15 * x + 0.05) + 0.004) / (x * (0.15 * x + 0.5) + 0.06)) - 0.02 / 0.3; }
vec3 curve_hable(vec3 c) { return hable(c * 2.6) / hable(vec3(8.0)); }

// Curve 3: a small AgX after Benjamin Wrensch (MIT): https://iolite-engine.com/blog_posts/minimal_agx_implementation
vec3 curve_agx(vec3 c) {
  const mat3 into = mat3(0.842479062253094, 0.0423282422610123, 0.0423756549057051, 0.0784335999999992, 0.878468636469772, 0.0784336,
                         0.0792237451477643, 0.0791661274605434, 0.879142973793104);
  const mat3 back = mat3(1.19687900512017, -0.0528968517574562, -0.0529716355144438, -0.0980208811401368, 1.15190312990417, -0.0980434501171241,
                         -0.0990297440797205, -0.0989611768448433, 1.15107367264116);
  vec3 x = clamp((log2(max(into * c, vec3(1e-10))) + 12.47393) / (4.026069 + 12.47393), 0.0, 1.0);
  vec3 x2 = x * x, x4 = x2 * x2;
  x = 15.5 * x4 * x2 - 40.14 * x4 * x + 31.96 * x4 - 6.868 * x2 * x + 0.4298 * x2 + 0.1191 * x - 0.00232;
  return pow(max(back * x, vec3(0)), vec3(2.2));
}

// Curve 4: ACES as fitted by Stephen Hill (MIT), https://github.com/TheRealMJP/BakingLab
vec3 curve_aces(vec3 c) {
  const mat3 into = mat3(0.59719, 0.07600, 0.02840, 0.35458, 0.90834, 0.13383, 0.04823, 0.01566, 0.83777);
  const mat3 back = mat3(1.60475, -0.10208, -0.00327, -0.53108, 1.10813, -0.07276, -0.07367, -0.00605, 1.07602);
  vec3 v = into * (c * 1.4);
  v = (v * (v + 0.0245786) - 0.000090537) / (v * (0.983729 * v + 0.4329510) + 0.238081);
  return clamp(back * v, 0.0, 1.0);
}

vec3 tone_curve(vec3 c, uint kind, float peak) {
  c = max(c, vec3(0));
  if (kind == 0u) return min(c, vec3(peak));
  if (kind == 1u || peak > 1.0) return curve_qooked(c, peak);
  if (kind == 2u) return clamp(curve_hable(c), 0.0, 1.0);
  if (kind == 3u) return clamp(curve_agx(c), 0.0, 1.0);
  return curve_aces(c);
}

// SMPTE ST 2084: light in nits to the numbers of an HDR10 signal.
vec3 pq(vec3 nits) {
  vec3 y = pow(clamp(nits / 10000.0, 0.0, 1.0), vec3(0.1593017578125));
  return pow((0.8359375 + 18.8515625 * y) / (1.0 + 18.6875 * y), vec3(78.84375));
}
vec3 pq_to_nits(vec3 v) {
  vec3 p = pow(clamp(v, 0.0, 1.0), vec3(1.0 / 78.84375));
  return 10000.0 * pow(max(p - 0.8359375, 0.0) / (18.8515625 - 18.6875 * p), vec3(1.0 / 0.1593017578125));
}
// Primaries of sRGB to those of BT.2020 and back.
vec3 to_2020(vec3 c) { return mat3(0.627404, 0.069097, 0.016391, 0.329283, 0.919540, 0.088013, 0.043313, 0.011362, 0.895595) * c; }
vec3 from_2020(vec3 c) { return mat3(1.660491, -0.124550, -0.018151, -0.587641, 1.132900, -0.100579, -0.072850, -0.008349, 1.118730) * c; }

#define HDR_SCRGB 1
#define HDR_10 2
// Display values (2.2 power, 1.0 = paper white) as the window wants them.
vec3 encode_screen(vec3 v, uint hdr, float white) {
  if (hdr == HDR_SCRGB) return to_linear(v) * (white / 80.0);
  if (hdr == HDR_10) return pq(to_2020(to_linear(v)) * white);
  return v;
}
vec3 decode_screen(vec3 v, uint hdr, float white) {
  if (hdr == HDR_SCRGB) return to_display(v * (80.0 / white));
  if (hdr == HDR_10) return to_display(from_2020(pq_to_nits(v) / white));
  return v;
}
#endif
