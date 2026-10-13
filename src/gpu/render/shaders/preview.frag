#version 450
#extension GL_GOOGLE_include_directive : require
#include "pbr.glsl"
#include "ibl.glsl"
layout(location=0) in vec4 tint;
layout(location=1) in vec2 uv;
layout(location=2) in vec3 worldPosition;
layout(location=3) in vec3 worldNormal;
layout(location=4) in vec4 worldTangent;
layout(location=0) out vec4 color;
layout(set=0,binding=0) uniform sampler2D baseColor;
layout(set=0,binding=1) uniform sampler2D metallicRoughness;
layout(set=0,binding=2) uniform sampler2D normalMap;
layout(set=0,binding=3) uniform sampler2D occlusionMap;
layout(set=0,binding=4) uniform sampler2D emissiveMap;
layout(push_constant) uniform Material {vec4 eye;vec4 light;vec4 lightColor;vec4 emissive;vec4 factors;vec4 flags;vec4 environment;} p;
void main(){
    if(!gl_FrontFacing && p.flags.y<0.5)discard;
    vec4 texel=texture(baseColor,uv);
    float coverage=clamp(tint.a*texel.a,0.0,1.0);
    if(p.flags.z>0.5 && p.flags.z<1.5 && coverage<p.flags.w)discard;
    float alpha=p.flags.z>1.5?coverage:1.0;
    if(p.flags.z>1.5 && alpha<=0.0)discard;
    vec3 base=clamp(tint.rgb*texel.rgb,0.0,1.0);
    if(p.factors.w>0.5){color=vec4(base,alpha);return;}
    vec3 n=unitOr(worldNormal,vec3(0.0,0.0,1.0));
    vec3 t=worldTangent.xyz-dot(n,worldTangent.xyz)*n;
    if(p.flags.x>0.5 && dot(t,t)>1e-12){
        t=normalize(t);vec3 b=cross(n,t)*worldTangent.w;
        vec3 sampled=texture(normalMap,uv).xyz*2.0-1.0;
        sampled.xy*=p.emissive.w;
        sampled=unitOr(sampled,vec3(0.0,0.0,1.0));n=unitOr(mat3(t,b,n)*sampled,n);
    }
    if(!gl_FrontFacing)n=-n;
    vec4 mr=texture(metallicRoughness,uv);
    float metal=clamp(p.factors.x*mr.b,0.0,1.0),rough=clamp(p.factors.y*mr.g,0.0,1.0);
    vec3 delta=p.eye.xyz-worldPosition;vec3 v=unitOr(delta,n);
    vec3 direct=brdf(base,metal,rough,n,v,p.light.xyz)*p.lightColor.rgb*p.light.w;
    float ao=mix(1.0,texture(occlusionMap,uv).r,p.factors.z);
    vec3 ambient=base*(1.0-metal)*p.lightColor.w*ao;
    if(p.environment.w>=0.0)ambient=environmentLight(base,metal,rough,n,v,p.environment)*ao;
    vec3 radiance=max(direct+ambient+p.emissive.rgb*texture(emissiveMap,uv).rgb,vec3(0.0))*p.eye.w;
    color=vec4(radiance/(vec3(1.0)+radiance),alpha);
}
