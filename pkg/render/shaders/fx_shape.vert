#version 460
#extension GL_GOOGLE_include_directive : require
// Ribbons, glows, pictures and clouds: two triangles each. Which way they face depends on their kind.
#include "common.glsl"
#include "fx_struct.glsl"
FX_PUSH
#include "view.glsl"
#include "fx_item.glsl"
layout(location = 0) out vec2 o_uv;          // -1..1 across and along (or 0..1 along ribbons)
layout(location = 1) out float o_z;
layout(location = 2) flat out uint o_i;
layout(location = 3) flat out vec4 o_air;
layout(location = 4) flat out vec3 o_light;  // light that falls on it

const vec2 CORNER[6] = vec2[6](vec2(-1, -1), vec2(1, -1), vec2(1, 1), vec2(-1, -1), vec2(1, 1), vec2(-1, 1));

void main() {
  uint i = gl_VertexIndex / 6;
  FxItem p = pc.items.at[i];
  vec2 c = CORNER[gl_VertexIndex % 6];
  vec3 pos = p.pos, mid = p.pos;
  o_uv = c;
  o_i = i;
  if (p.kind == FX_CORE || p.kind == FX_HALO || p.kind == FX_JET) {
    float e = c.y * 0.5 + 0.5;
    vec3 t = p.kind == FX_JET ? normalize(p.dir) : oct_unpack(e < 0.5 ? p.a : p.b);
    pos = p.pos + p.dir * e;
    vec3 to = pos - F.eye, side = cross(to, t);
    float l = length(side);
    side = l > 1e-3 * length(to) ? side / l : F.right;
    float px = 2.0 * F.tan_y * max(dot(to, F.fwd), 1.0) / float(F.size.y);
    pos += side * c.x * max(p.size, 1.2 * px);
    if (p.kind == FX_JET) pos += p.dir * 0.12 * c.y;
    mid = p.pos + p.dir * 0.5;
  } else if (p.kind == FX_PICTURE) {
    pos = p.pos + p.dir * c.x + p.color * c.y;
  } else {
    // A ball seen from nearby covers more than its middle's plane: move the quad towards the eye.
    vec3 to = p.pos - F.eye;
    float d = length(to);
    if (p.kind == FX_BOOM || p.kind == FX_AURA) {
      if (d < p.size * 1.5) {
        pos = F.eye + (F.fwd + F.right * F.tan_x * (c.x * 1.05 - F.shift.x) - F.up * F.tan_y * (c.y * 1.05 - F.shift.y)) * 2.0;
      } else {
        float r = p.size * d / sqrt(d * d - p.size * p.size);
        vec3 w = to / d, x = normalize(cross(w, F.up)), y = cross(x, w);
        pos = p.pos + (x * c.x + y * c.y) * r;
      }
    } else {
      float s = fx_unit(p.seed, 5u) * 6.2832;
      vec2 k = p.kind == FX_STAR ? vec2(cos(s) * c.x - sin(s) * c.y, sin(s) * c.x + cos(s) * c.y) : c;
      pos = p.pos + (F.right * k.x + F.up * k.y) * p.size;
    }
  }
  gl_Position = to_clip(pos);
  o_z = dot(pos - F.eye, F.fwd);
  o_air = fx_fog(mid);
  o_light = p.kind == FX_PICTURE || p.kind == FX_BUBBLE || p.kind == FX_BOOM ? fx_light(mid, p.b, p.kind == FX_BOOM ? p.size * 0.8 : 0.0) : vec3(0);
  // Along a beam all its halos lie over each other: weaker there, so that they do not add up to a white ball before the gun.
  if (p.kind == FX_HALO) o_light = vec3(mix(0.10, 1.0, length(cross(normalize(mid - F.eye), normalize(p.dir)))));
}
