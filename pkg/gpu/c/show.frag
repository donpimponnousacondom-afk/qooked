#version 460
#extension GL_EXT_nonuniform_qualifier : require
#extension GL_EXT_samplerless_texture_functions : require
layout(set = 0, binding = 0) uniform texture2D tex[];
layout(push_constant) uniform P { uint image, decode; };
layout(location = 0) out vec4 color;
void main() {
    vec3 c = texelFetch(tex[image], ivec2(gl_FragCoord.xy), 0).rgb;
    // The picture is encoded already. A window that encodes by itself must get it linear.
    if (decode != 0) c = mix(c / 12.92, pow((c + 0.055) / 1.055, vec3(2.4)), greaterThan(c, vec3(0.04045)));
    color = vec4(c, 1);
}
