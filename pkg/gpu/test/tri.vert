#version 460
#extension GL_GOOGLE_include_directive : require
#include "common.glsl"
layout(push_constant, scalar) uniform P { Vec3s pos; vec4 color; } p;
layout(location = 0) out vec4 color;
void main() {
    gl_Position = vec4(p.pos.v[gl_VertexIndex], 1);
    color = p.color * (1 + gl_InstanceIndex);
}
