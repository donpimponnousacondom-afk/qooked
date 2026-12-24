#version 460
#extension GL_GOOGLE_include_directive : require
// The nearest solid surface of each pixel, for all passes that light it. The images are described in common.glsl.
#include "common.glsl"
PUSH(uint inst;)
#include "surface.glsl"
layout(location = 0) out vec4 out_albedo;
layout(location = 1) out vec4 out_normal;
layout(location = 2) out vec4 out_surface;
layout(location = 3) out vec4 out_motion;
layout(location = 4) out float out_viewz;
layout(location = 5) out vec3 out_glow;
void main() {
  uint flags = F.insts.at[pc.inst].flags;
  if ((flags & INST_MODEL) == 0 && F.faces.at[in_face].kind == KIND_SKY) {
    // The sky is endlessly far away, whatever its faces are.
    vec3 dir = view_ray(px_uv(ivec2(gl_FragCoord.xy)));
    out_albedo = vec4(0);
    out_normal = vec4(oct_encode(normalize(-dir)).xyxy);
    out_surface = vec4(1, 0, 0, 0);
    out_motion = vec4(prev_project(F.prev_eye + dir).xy - px_uv(ivec2(gl_FragCoord.xy)), 0, 0);
    out_viewz = SKY_Z;
    out_glow = vec3(0);
    return;
  }
  Drawn d = drawn_surface();
  if ((d.kind == KIND_FENCE || (flags & INST_FENCE) != 0) && d.s.opacity < 0.5) discard;
  if (d.inst.alpha < 0.999 && d.inst.alpha <= blue(ivec2(gl_FragCoord.xy), 7u).x) discard;
  float viewz = dot(in_pos - F.eye, F.fwd);
  out_albedo = vec4(to_display(d.s.albedo), d.s.cavity);
  out_normal = vec4(oct_encode(d.s.n), oct_encode(d.ng));
  out_surface = vec4(d.s.rough, d.s.metal, d.s.f0 * 4.0, float(d.flags) / 255.0);
  out_motion = vec4(motion(viewz), 0);
  out_viewz = viewz;
  out_glow = d.s.glow + d.s.albedo * (d.inst.glow + d.light);
}
