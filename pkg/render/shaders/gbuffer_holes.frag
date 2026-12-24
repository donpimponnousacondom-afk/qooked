#version 460
#extension GL_GOOGLE_include_directive : require
// Fences, skins with holes, and things that are half gone. See gbuffer.glsl.
#define HOLES
#include "common.glsl"
PUSH(uint inst;)
#include "gbuffer.glsl"
