#version 460
#extension GL_GOOGLE_include_directive : require
// Corners of maps, doors, models and the gun, for gbuffer.frag and front.frag. No vertex buffers: everything is read by address.
#include "common.glsl"
#include "saw_flags.glsl"
PUSH(uint inst;)
layout(location = 0) out vec3 out_pos;       // in the world
layout(location = 1) out vec3 out_prev;      // where it was in the last frame
layout(location = 2) out vec3 out_normal;    // in the world, models only
layout(location = 3) out vec2 out_uv;
layout(location = 4) flat out uint out_face;
layout(location = 5) out vec3 out_local;
void main() {
  Insts is = F.insts;
  uint flags = is.at[pc.inst].flags;
  bool model = (flags & INST_MODEL) != 0;
  uint at = is.at[pc.inst].first_vert + gl_VertexIndex;
  Vert v;
  if (model) v = F.dyn_verts.at[at]; else v = F.verts.at[at];
  vec3 old = v.pos;
  if (model && (flags & INST_JUMPED) == 0) old = F.prev_dyn_verts.at[is.at[pc.inst].prev_vert + gl_VertexIndex].pos;
  mat4x3 xform = is.at[pc.inst].xform;
  vec3 p = xform * vec4(v.pos, 1.0);
  out_pos = p;
  out_prev = is.at[pc.inst].prev_xform * vec4(old, 1.0);
  out_normal = model ? mat3(xform) * oct_unpack(v.normal) : vec3(0, 0, 1);
  out_uv = v.uv;
  out_face = v.face;
  out_local = v.pos;
  gl_Position = F.view_proj * vec4(p, 1.0);
  // The gun lies in the nearest twentieth of the depth range, in front of all walls.
  // The end of a chainsaw's bar goes into what it cuts.
  if ((flags & INST_GUN) != 0 && ((flags & INST_SINK) == 0 || v.pos.x < SAW_SINK_X)) gl_Position.z = 0.95 * gl_Position.w + 0.05 * gl_Position.z;
}
