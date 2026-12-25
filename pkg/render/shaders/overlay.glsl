// The 2D layer's tables and push constants (overlay.blood).
struct Quad { vec4 box; vec4 uv; uint color; uint pic; };
struct Pic { uint first; uint w; uint h; uint mask; };
REF(Quad, Quads);
REF(Pic, Pics);
PUSH(Quads quads; Pics pics; Uints texels; Uints palette; vec2 size; uint screen; float white; float gamma;)
