// Directions of the texels of a cube, as Vulkan samples it. Owner: the air job.
#ifndef SKY_CUBE_GLSL
#define SKY_CUBE_GLSL
vec3 cube_dir(uint face, vec2 uv) {
  vec2 p = uv * 2.0 - 1.0;
  vec3 d = face == 0u ? vec3(1, -p.y, -p.x) : face == 1u ? vec3(-1, -p.y, p.x) : face == 2u ? vec3(p.x, 1, p.y)
         : face == 3u ? vec3(p.x, -1, -p.y) : face == 4u ? vec3(p.x, -p.y, 1) : vec3(-p.x, -p.y, -1);
  return normalize(d);
}
#endif
