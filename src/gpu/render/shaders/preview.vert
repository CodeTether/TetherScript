#version 450
layout(location=0) in vec4 position;
layout(location=1) in vec4 color;
layout(location=2) in vec2 coordinates;
layout(location=3) in vec3 world;
layout(location=4) in vec3 normal;
layout(location=5) in vec4 tangent;
layout(location=0) out vec4 tint;
layout(location=1) out vec2 uv;
layout(location=2) out vec3 worldPosition;
layout(location=3) out vec3 worldNormal;
layout(location=4) out vec4 worldTangent;
void main(){gl_Position=position;tint=color;uv=coordinates;worldPosition=world;worldNormal=normal;worldTangent=tangent;}
