#version 460
#extension GL_GOOGLE_include_directive : require
// The 2D layer: two triangles for each piece, all in one call.
#include "common.glsl"
#include "overlay.glsl"
layout(location = 0) out vec2 at;             // place in the picture, 0..1
layout(location = 1) flat out uint number;
void main() {
  Quad k = pc.quads.at[gl_VertexIndex / 6];
  uint i = gl_VertexIndex % 6;
  vec2 c = vec2(i == 1 || i == 2 || i == 4 ? 1.0 : 0.0, i == 2 || i == 4 || i == 5 ? 1.0 : 0.0);
  at = mix(k.uv.xy, k.uv.zw, c);
  number = gl_VertexIndex / 6;
  gl_Position = vec4((k.box.xy + k.box.zw * c) / pc.size * 2.0 - 1.0, 0.0, 1.0);
}
