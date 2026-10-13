// Height-correlated Smith visibility, consistent with the direct-light BRDF.
vec2 envIntegrate(float nv,float rough){
    vec3 n=vec3(0,0,1),v=vec3(sqrt(max(1.0-nv*nv,0.0)),0,nv);vec2 result=vec2(0.0);
    float alpha=max(rough*rough,0.002025),a2=alpha*alpha;
    for(uint i=0u;i<256u;i++){
        vec3 h=envGGX(envXi(i,256u),n,rough);float vh=max(dot(v,h),0.0);vec3 l=2.0*vh*h-v;
        float nl=max(l.z,0.0),nh=max(h.z,0.0);
        if(nl>0.0&&nh>0.0){
            float den=nl*sqrt(nv*nv*(1.0-a2)+a2)+nv*sqrt(nl*nl*(1.0-a2)+a2);
            float weight=2.0*vh*nl/max(nh*den,1e-7),f=pow(1.0-vh,5.0);
            result+=vec2(1.0-f,f)*weight;
        }
    }return result/256.0;
}
