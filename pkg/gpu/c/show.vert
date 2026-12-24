#version 460
// One triangle over the whole window. Compiled into show_spv.h, see show.c.
void main() { gl_Position = vec4(gl_VertexIndex == 1 ? 3 : -1, gl_VertexIndex == 2 ? 3 : -1, 0, 1); }
