// Liquids: how their surface moves, what they do to light, lava's crust, the inside of a teleporter. Include it after rays.glsl.
// Only water_wave() needs nothing but common.glsl.
#ifndef WATER_GLSL
#define WATER_GLSL
#define WATER_IOR 1.33

// Quake's warp of liquids, in texels of a 64 texel texture: every point swings by 8 units, one swing is 128 units or 6.4 seconds long.
vec2 quake_warp(vec2 st, float time) { return st + 8.0 * sin((st.yx + time * 20.0) * (2.0 * PI / 128.0)); }

// Two directions in the plane of a liquid that do not depend on its triangles.
void water_axes(vec3 n, out vec3 t, out vec3 b) {
  if (abs(n.z) > 0.7) { t = vec3(1, 0, 0); b = vec3(0, 1, 0); }
  else { t = normalize(vec3(-n.y, n.x, 0.0)); b = vec3(0, 0, 1); }
}

float hash21(vec2 p) { uvec2 u = uvec2(ivec2(floor(p))); return float(pcg(u.x + pcg(u.y)) >> 8) * (1.0 / 16777216.0); }
float value_noise(vec2 p) {
  vec2 f = fract(p), u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  return mix(mix(hash21(p), hash21(p + vec2(1, 0)), u.x), mix(hash21(p + vec2(0, 1)), hash21(p + vec2(1, 1)), u.x), u.y);
}
float fbm(vec2 p, int octaves) {
  float s = 0.0, a = 0.5, all = 0.0;
  for (int i = 0; i < octaves; i++) { s += a * value_noise(p); all += a; p = mat2(1.6, 1.2, -1.2, 1.6) * p + 17.3; a *= 0.5; }
  return s / all;
}

// A sum of moving waves with sharp crests. grad: slope of the surface, bend: its second derivatives (xx, yy, xy),
// lost: variance of the slopes that are finer than a pixel. They make the surface rough instead of making it flicker.
struct Wave { vec2 grad; vec3 bend; float lost; };
Wave water_wave(vec2 p, float time, float pixel, int count) {
  Wave w = Wave(vec2(0), vec3(0), 0.0);
  p = quake_warp(p, time);
  float k = 2.0 * PI / 147.0, slope = 0.020;
  for (int i = 0; i < count; i++) {
    // The golden angle never lines up two waves, so the sum has no period one could see.
    float a = 2.39996323 * float(i) + 0.4;
    vec2 d = vec2(cos(a), sin(a));
    // Long waves as slow as Quake's, short ones a little quicker than their length asks for.
    float x = k * dot(d, p) + time * 0.98 * sqrt(k * 147.0 / (2.0 * PI)) * (1.0 + 0.06 * float(i)) + 1.7 * float(i * i);
    float seen = smoothstep(1.5, 5.0, 2.0 * PI / (k * pixel));
    float s = sin(x), c = cos(x), e = exp(s - 1.0), g = c * e;
    w.lost += slope * slope * (1.0 - seen * seen) * 0.35;
    w.grad += d * (slope * seen * g);
    w.bend += vec3(d.x * d.x, d.y * d.y, d.x * d.y) * (slope * k * seen * (c * c - s) * e);
    // Each wave rides on the ones before it, which breaks up their straight lines.
    p += d * (g * 0.55 / k);
    k *= 1.29;
    slope *= 1.02;
  }
  return w;
}

// Light that the waves gather on the ground: 1 on average, bright lines where neighbouring rays meet. p lies in the plane of the surface.
float caustic(vec2 p, float depth, float time, float pixel) {
  float focus = min(depth, 160.0) * 0.55 + 6.0;
  Wave a = water_wave(p, time, pixel + 1.5, 11);
  Wave w = water_wave(p + a.grad * focus, time, pixel + 1.5, 11);
  float det = (1.0 + focus * w.bend.x) * (1.0 + focus * w.bend.y) - sq(focus * w.bend.z);
  // The clamp and the shortcut (one step back from the ground to the surface) gain light: 1 / 1.39 brings the average back.
  return min(1.0 / max(abs(det), 0.14), 6.0) * 0.72;
}

// --- Matter -----------------------------------------------------------------------------------------------------------------
struct Liquid {
  vec3 absorb;     // share of light that one unit of the way takes away
  vec3 milk;       // light that one unit scatters towards the eye, as a share of the light at the surface
  float calm;      // how high the waves are
  float speed;
  float rough;     // alpha of GGX
  int waves;
  vec3 glow;       // light from its depth
};
// average: colour of the whole texture, linear. alpha: r_wateralpha and its relatives, 1 is opaque.
Liquid liquid_of(uint kind, vec3 average, float alpha) {
  float top = max(max3(average), 1e-3);
  vec3 hue = average / top;
  // 0.6 is what most maps ask for: there a pool of 150 units still shows its ground.
  float thick = clamp(-log(max(1.0 - alpha, 1e-3)) / 0.916, 0.25, 7.5);
  Liquid q;
  q.absorb = (-log(clamp(hue, vec3(0.03), vec3(0.95))) / 170.0 + 1.0 / 900.0) * thick;
  float body = 1.0 / 210.0 * thick;
  vec3 color = hue * clamp(top * 2.2, 0.03, 0.30);
  q.absorb += body;
  q.milk = color * body;
  q.calm = 1.0; q.speed = 1.0; q.rough = 0.02; q.waves = 13;
  // Quake never lit its liquids. A trace of that light stays, or a pool in a dim room is a black hole; blood keeps more of it.
  q.glow = average * mix(0.22, 0.55, smoothstep(2.0, 4.0, average.r / max(average.g, 1e-4)));
  if (kind == KIND_SLIME) {
    q.absorb = q.absorb * 4.0 + 0.020;
    q.milk = hue * clamp(top * 3.0, 0.05, 0.25) * q.absorb;
    q.calm = 0.8; q.speed = 0.35; q.rough = 0.09; q.waves = 7;
    q.glow = hue * 0.035;
  }
  return q;
}

// Fresnel's law for a surface without colour. c: cosine on the side of the ray, ior: index beyond the surface / index before it.
float fresnel(float c, float ior) {
  float g = ior * ior - 1.0 + c * c;
  if (g <= 0.0) return 1.0;
  g = sqrt(g);
  float a = (g - c) / (g + c), b = (c * (g + c) - 1.0) / (c * (g - c) + 1.0);
  return 0.5 * a * a * (1.0 + b * b);
}

// --- Lava --------------------------------------------------------------------------------------------------------------------
// What the crust makes of lava's glow: dark plates that drift and break, with heat between them.
vec3 lava_glow(vec3 glow, vec3 p, vec3 n, float time, float pixel) {
  vec3 t, b;
  water_axes(n, t, b);
  bool falls = abs(n.z) < 0.7;
  vec2 q = quake_warp(vec2(dot(p, t), dot(p, b)), time * 0.6);
  // Lava that falls stretches along its way.
  if (falls) q = vec2(q.x, (q.y + time * 22.0) * 0.4);
  vec2 drift = vec2(time * 1.3, time * -0.9);
  vec2 bent = vec2(fbm(q / 90.0 + drift / 90.0, 3), fbm(q / 90.0 + 31.7 - drift / 70.0, 3)) - 0.5;
  float plates = fbm((q + bent * 95.0) / 46.0 + drift / 46.0, 4);
  float crack = 1.0 - smoothstep(0.0, 0.075, abs(plates - 0.5));
  float crust = smoothstep(0.42, 0.56, plates);
  float pulse = 0.85 + 0.3 * value_noise(q / 120.0 + vec2(time * 0.21, -time * 0.17));
  // Too fine to see from afar: use the average.
  float far = smoothstep(4.0, 16.0, pixel);
  float heat = mix((0.10 + 1.25 * (1.0 - crust)) + 2.8 * crack * crack, 1.1, far) * pulse;
  // The old picture gives grain, the crust gives the shapes: flatten the picture where it is hot, or both fight.
  float l = max3(glow);
  vec3 soft = glow * pow(max(l, 0.05) / 4.0, -0.4 * (1.0 - far));
  // Hotter is yellower: a hot red thing also sends out green and blue.
  vec3 hot = vec3(1.0, 0.36, 0.07) * max3(soft);
  return soft * heat + hot * (max(heat - 1.3, 0.0) * 0.5);
}

// --- Teleporters -------------------------------------------------------------------------------------------------------------
// A window into a deep place: clouds and stars in layers behind the surface. v: towards the eye. rim: distance to the frame.
vec3 portal(vec3 p, vec3 n, vec3 v, vec3 average, float time, float rim, float pixel) {
  vec3 t, b;
  water_axes(n, t, b);
  vec2 q = vec2(dot(p, t), dot(p, b));
  vec2 slant = -vec2(dot(v, t), dot(v, b)) / max(abs(dot(v, n)), 0.25);
  vec3 hue = average / max(max3(average), 1e-3);
  vec3 cold = mix(vec3(0.16, 0.24, 1.0), hue, 0.25), warm = mix(vec3(0.75, 0.16, 0.95), hue, 0.25);
  vec3 sum = vec3(0);
  float depth = 5.0;
  for (int i = 0; i < 5; i++) {
    vec2 s = q + slant * depth;
    vec2 swirl = vec2(sin(s.y / 31.0 + time * 0.7 + float(i)), cos(s.x / 27.0 - time * 0.6 + 2.0 * float(i))) * (7.0 + 3.0 * float(i));
    s += swirl;
    float fade = exp(-0.28 * float(i));
    if (i < 3) {
      float cloud = fbm(s / (34.0 + 9.0 * float(i)) + vec2(time * 0.09, -time * 0.13) * float(i + 1), 3);
      sum += mix(cold, warm, smoothstep(0.35, 0.7, fbm(s / 70.0 - time * 0.05, 2))) * (pow(cloud, 5.0) * 0.32 * fade);
    }
    // One star in every other cell, on a grid of its own for each layer.
    float cell = 7.0 + 2.0 * float(i);
    vec2 g = s / cell + 57.0 * float(i), at = floor(g);
    float r = hash21(at), r2 = hash21(at + 91.0);
    vec2 to = fract(g) - 0.25 - 0.5 * vec2(r, r2);
    // Few large ones, many small ones.
    float own = 0.022 + 0.06 * pow(hash21(at + 47.0), 6.0), size = max(own, 0.55 * pixel / cell);
    float blink = 0.6 + 0.4 * sin(time * (1.5 + 3.0 * r2) + 40.0 * r);
    sum += mix(vec3(1), cold * 1.6, r2) * (step(0.6, r) * exp(-dot(to, to) / (size * size)) * blink * 7.0 * fade * sq(own / size));
    depth *= 1.9;
  }
  float edge = exp(-rim / 7.0) * (0.6 + 0.8 * value_noise(q / 9.0 + time * vec2(0.8, -1.1)));
  return (sum + cold * edge * 0.4) * 0.75;
}
#endif
