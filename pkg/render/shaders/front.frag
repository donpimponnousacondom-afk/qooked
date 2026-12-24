#version 460
#extension GL_GOOGLE_include_directive : require
// The nearest see-through surface of each pixel: water, slime, teleporters, glass. compose.comp puts it over the picture.
#include "common.glsl"
PUSH(uint inst;)
#include "surface.glsl"
layout(location = 0) out vec4 out_color;
layout(location = 1) out vec4 out_normal;
layout(location = 2) out vec4 out_surface;
layout(location = 3) out float out_viewz;
void main() {
  Drawn d = drawn_surface();
  if (d.kind == KIND_FENCE && d.s.opacity < 0.5) discard;
  out_color = vec4(to_display(d.s.albedo), d.inst.alpha);
  out_normal = vec4(oct_encode(d.s.n), oct_encode(d.ng));
  out_surface = vec4(d.s.rough, float(d.kind) / 255.0, pack_f0(d.s.f0), float(d.flags) / 255.0);
  out_viewz = dot(in_pos - F.eye, F.fwd);
}
