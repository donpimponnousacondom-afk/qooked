// From pixels to places and back. Include it after PUSH(...): it reads F.
#ifndef VIEW_GLSL
#define VIEW_GLSL
// Where the middle of a pixel lies in the picture, 0..1, without the jitter it was drawn with.
vec2 px_uv(ivec2 px) { return (vec2(px) + 0.5 - F.jitter) / vec2(F.size); }
// Direction through a point of the picture, scaled so that eye + dir * viewz is the surface. Not normalised.
vec3 view_ray(vec2 uv) { return F.fwd + F.right * (F.tan_x * (2.0 * uv.x - 1.0 - F.shift.x)) - F.up * (F.tan_y * (2.0 * uv.y - 1.0 - F.shift.y)); }
vec3 px_pos(ivec2 px, float viewz) { return F.eye + view_ray(px_uv(px)) * viewz; }
vec3 prev_view_ray(vec2 uv) { return F.prev_fwd + F.prev_right * (F.prev_tan_x * (2.0 * uv.x - 1.0 - F.prev_shift.x)) - F.prev_up * (F.prev_tan_y * (2.0 * uv.y - 1.0 - F.prev_shift.y)); }
// World to picture: xy uv, z view depth.
vec3 project(vec3 p) {
  vec3 d = p - F.eye;
  float z = dot(d, F.fwd);
  return vec3(0.5 + 0.5 * F.shift + 0.5 * vec2(dot(d, F.right) / F.tan_x, -dot(d, F.up) / F.tan_y) / z, z);
}
// Where a direction pointed in the last frame, for what is endlessly far away. Going through a place would round it off far from the map's middle.
vec3 prev_project_dir(vec3 d) {
  float z = dot(d, F.prev_fwd);
  return vec3(0.5 + 0.5 * F.prev_shift + 0.5 * vec2(dot(d, F.prev_right) / F.prev_tan_x, -dot(d, F.prev_up) / F.prev_tan_y) / z, z);
}
vec3 prev_project(vec3 p) {
  return prev_project_dir(p - F.prev_eye);
}
// How much the see-through surface at a pixel hides of what lies behind it. fr_color holds only what the entity says.
float front_cover(ivec2 px) {
  float a = FETCH(F.img.fr_color, px).a;
  uint kind = uint(FETCH(F.img.fr_surface, px).g * 255.0 + 0.5);
  vec2 liquids = unpackUnorm2x16(uint(F.spare[0]));
  return kind == KIND_WATER ? a * liquids.x : kind == KIND_SLIME ? a * liquids.y : a;
}

// Clip space from a place in the world.
vec4 to_clip(vec3 p) { return F.view_proj * vec4(p, 1.0); }

// Everything about the nearest solid surface at a pixel.
struct Pixel {
  float viewz; vec3 pos; vec3 v;        // v: towards the eye
  vec3 n; vec3 ng;                      // with relief, of the face
  vec3 albedo; float cavity;            // linear
  float rough; float metal; float f0;
  uint flags; bool sky;
};
Pixel read_pixel(ivec2 px) {
  Pixel p;
  p.viewz = FETCH(F.img.gb_viewz, px).r;
  p.sky = p.viewz >= SKY_Z * 0.5;
  vec3 ray = view_ray(px_uv(px));
  p.pos = F.eye + ray * p.viewz;
  p.v = -normalize(ray);
  vec4 n = FETCH(F.img.gb_normal, px);
  p.n = oct_decode(n.xy);
  p.ng = oct_decode(n.zw);
  vec4 a = FETCH(F.img.gb_albedo, px);
  p.albedo = to_linear(a.rgb);
  p.cavity = a.a;
  vec4 s = FETCH(F.img.gb_surface, px);
  p.rough = max(s.r, 0.03);
  p.metal = s.g;
  p.f0 = unpack_f0(s.b);
  p.flags = uint(s.a * 255.0 + 0.5);
  return p;
}
vec3 diffuse_color(Pixel p) { return p.albedo * (1.0 - p.metal); }
vec3 specular_color(Pixel p) { return mix(vec3(p.f0), p.albedo, p.metal); }
#endif
