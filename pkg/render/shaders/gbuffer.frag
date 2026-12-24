#version 460
#extension GL_GOOGLE_include_directive : require
// Surfaces without holes: the card tests depth before it runs this. See gbuffer.glsl.
#include "common.glsl"
PUSH(uint inst;)
#include "gbuffer.glsl"
