// What the sky looks like in a direction, for pixels that show it. Owner: the air job; this is a first version.
#ifndef SKY_GLSL
#define SKY_GLSL
vec3 sky_color(vec3 dir) { return sky_light(dir, 0.0); }
#endif
