// The nearest solid surface of each pixel, for all passes that light it. The images are described in common.glsl.
#include "surface.glsl"
#ifndef HOLES
layout(early_fragment_tests) in;
#endif
layout(location = 0) out vec4 out_albedo;
layout(location = 1) out vec4 out_normal;
layout(location = 2) out vec4 out_surface;
layout(location = 3) out vec4 out_motion;
layout(location = 4) out float out_viewz;
layout(location = 5) out vec3 out_glow;
void main() {
  uint flags = F.insts.at[pc.inst].flags;
#ifndef HOLES
  // Here and not for surfaces with holes: the sky is none, and after a `return` in a branch no `discard` may follow (tools/shaders.sh).
  if ((flags & INST_MODEL) == 0 && F.faces.at[in_face].kind == KIND_SKY) {
    // The sky is endlessly far away, whatever its faces are.
    vec3 dir = view_ray(px_uv(ivec2(gl_FragCoord.xy)));
    out_albedo = vec4(0);
    out_normal = vec4(oct_encode(normalize(-dir)).xyxy);
    out_surface = vec4(1, 0, 0, 0);
    vec3 old = prev_project_dir(dir);
    out_motion = vec4(old.z > 0.01 ? old.xy - px_uv(ivec2(gl_FragCoord.xy)) : vec2(0), 0, 0);
    out_viewz = SKY_Z;
    out_glow = vec3(0);
    return;
  }
#endif
  Drawn d = drawn_surface();
#ifdef HOLES
  float chance = d.inst.alpha < 0.999 ? blue(ivec2(gl_FragCoord.xy), 7u).x : -1.0;
  if (((d.kind == KIND_FENCE || (flags & INST_FENCE) != 0) && d.s.opacity < 0.5) || d.inst.alpha <= chance) discard;
#endif
  float viewz = dot(in_pos - F.eye, F.fwd);
  out_albedo = vec4(to_display(d.s.albedo), d.s.cavity);
  out_normal = vec4(oct_encode(d.s.n), oct_encode(d.ng));
  out_surface = vec4(d.s.rough, d.s.metal, pack_f0(d.s.f0), float(d.flags) / 255.0);
  out_motion = vec4(motion(viewz), 0);
  out_viewz = viewz;
  out_glow = d.s.glow + d.s.albedo * (d.inst.glow + d.light);
}
