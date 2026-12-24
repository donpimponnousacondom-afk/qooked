#version 460
#extension GL_GOOGLE_include_directive : require
// A mark on a wall: two triangles that lie on it, a little larger than the mark.
#include "common.glsl"
#include "fx_struct.glsl"
FX_PUSH
layout(location = 0) flat out uint o_i;
layout(location = 1) flat out vec3 o_x;
layout(location = 2) flat out vec3 o_y;
const vec2 CORNER[6] = vec2[6](vec2(-1, -1), vec2(1, -1), vec2(1, 1), vec2(-1, -1), vec2(1, 1), vec2(-1, 1));
void main() {
  uint i = gl_VertexIndex / 6;
  FxItem p = pc.items.at[i];
  vec2 c = CORNER[gl_VertexIndex % 6];
  // On walls y points up, because blood runs down. Elsewhere any turn will do.
  vec3 y;
  if (p.kind != 51u && abs(p.dir.z) < 0.7) y = normalize(vec3(0, 0, 1) - p.dir * p.dir.z);
  else if (p.kind == 51u) y = normalize(p.color);
  else { vec3 b; basis(p.dir, y, b); float a = float(p.seed & 1023u) * 0.00614; y = y * cos(a) + b * sin(a); }
  o_x = cross(y, p.dir);
  o_y = y;
  o_i = i;
  gl_Position = F.view_proj * vec4(p.pos + p.dir * 0.05 + (o_x * c.x + y * c.y) * p.size * 1.05, 1.0);
}
