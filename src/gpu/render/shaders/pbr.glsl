// Isotropic GGX NDF, height-correlated Smith visibility and Schlick Fresnel.
const float PI=3.141592653589793;
vec3 brdf(vec3 base,float metal,float rough,vec3 n,vec3 v,vec3 l){
    float nv=max(dot(n,v),0.0),nl=max(dot(n,l),0.0);
    if(nv<=0.0||nl<=0.0)return vec3(0.0);
    vec3 sum=v+l;if(dot(sum,sum)<1e-12)return vec3(0.0);
    vec3 h=normalize(sum);float nh=max(dot(n,h),0.0),vh=max(dot(v,h),0.0);
    float alpha=max(rough*rough,0.002025),a2=alpha*alpha;
    float d=nh*nh*(a2-1.0)+1.0;
    float distribution=a2/(PI*d*d);
    float visibility=0.5/max(nl*sqrt(nv*nv*(1.0-a2)+a2)+nv*sqrt(nl*nl*(1.0-a2)+a2),1e-7);
    vec3 f0=mix(vec3(0.04),base,metal);
    vec3 f=f0+(vec3(1.0)-f0)*pow(1.0-vh,5.0);
    vec3 diffuse=(vec3(1.0)-f)*(1.0-metal)*base/PI;
    return (diffuse+distribution*visibility*f)*nl;
}
vec3 toSRGB(vec3 value){return mix(12.92*value,1.055*pow(value,vec3(1.0/2.4))-0.055,greaterThan(value,vec3(0.0031308)));}

vec3 unitOr(vec3 v,vec3 fallback){float m=max(max(abs(v.x),abs(v.y)),abs(v.z));return m>0.0&&!isinf(m)&&!isnan(m)?normalize(v/m):fallback;}
