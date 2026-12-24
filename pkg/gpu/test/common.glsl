// What every test shader declares: set 0 as pkg/gpu lays it out.
#extension GL_EXT_buffer_reference : require
#extension GL_EXT_scalar_block_layout : require
#extension GL_EXT_shader_explicit_arithmetic_types_int64 : require
#extension GL_EXT_nonuniform_qualifier : require
#extension GL_EXT_shader_image_load_formatted : require
layout(buffer_reference, scalar, buffer_reference_align = 4) buffer U32s { uint v[]; };
layout(buffer_reference, scalar, buffer_reference_align = 4) buffer F32s { float v[]; };
layout(buffer_reference, scalar, buffer_reference_align = 4) buffer Vec3s { vec3 v[]; };
layout(set = 0, binding = 0) uniform texture2D tex2d[];
layout(set = 0, binding = 0) uniform texture2DArray tex_array[];
layout(set = 0, binding = 0) uniform texture3D tex3d[];
layout(set = 0, binding = 0) uniform textureCube tex_cube[];
layout(set = 0, binding = 1) uniform image2D img2d[];
layout(set = 0, binding = 1) uniform uimage2D uimg2d[];
layout(set = 0, binding = 2) uniform sampler smp[7];
