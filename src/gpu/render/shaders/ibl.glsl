// Split-sum IBL in world space; rotate the environment, not the geometry.
#include "environment-common.glsl"
layout(set=0,binding=5) uniform sampler2D diffuseEnvironment;
layout(set=0,binding=6) uniform sampler2D specularEnvironment;
layout(set=0,binding=7) uniform sampler2D environmentBRDF;
vec3 environmentSpace(vec3 v,vec4 settings){return vec3(settings.y*v.x-settings.z*v.z,v.y,settings.z*v.x+settings.y*v.z);}
vec3 environmentLight(vec3 base,float metal,float rough,vec3 n,vec3 v,vec4 settings){
    float nv=max(dot(n,v),0.0);vec3 f0=mix(vec3(0.04),base,metal);
    vec3 f=f0+(max(vec3(1.0-rough),f0)-f0)*pow(1.0-nv,5.0);
    vec3 diffuse=textureLod(diffuseEnvironment,envUV(environmentSpace(n,settings)),0).rgb;
    vec3 reflection=reflect(-v,n);
    vec3 specular=textureLod(specularEnvironment,envUV(environmentSpace(reflection,settings)),rough*settings.w).rgb;
    vec2 integrated=textureLod(environmentBRDF,vec2(nv,rough),0).rg;
    return ((vec3(1.0)-f)*(1.0-metal)*base*diffuse+specular*(f0*integrated.x+integrated.y))*settings.x;
}
