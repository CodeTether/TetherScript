#version 450
layout(location=0) in vec4 tint;
layout(location=0) out vec4 color;
layout(location=1) in vec2 uv;
layout(set=0,binding=0) uniform sampler2D baseColor;
void main() {
    vec3 linear=clamp(tint.rgb*texture(baseColor,uv).rgb,0.0,1.0);
    vec3 srgb=mix(12.92*linear,1.055*pow(linear,vec3(1.0/2.4))-0.055,greaterThan(linear,vec3(0.0031308)));
    color=vec4(srgb,1.0);
}
