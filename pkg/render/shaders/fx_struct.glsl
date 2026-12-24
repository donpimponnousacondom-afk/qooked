// The record of effects.blood's FxItem, field by field. Include it between common.glsl and PUSH(...).
struct FxItem {
  vec3 pos; float size;      // half its width in units
  vec3 dir; float life;      // speed of a particle; other things: see effects.blood. life 1 new .. 0 gone
  vec3 color; float glow;    // linear
  uint kind; uint seed; uint a; uint b;
};
layout(buffer_reference, scalar, buffer_reference_align = 4) readonly buffer FxItems { FxItem at[]; };
// noise: fx_noise.comp's 3D image. copy: the picture before the effects, for FX_HEAT.
#define FX_PUSH PUSH(FxItems items; uint noise; uint copy;)
