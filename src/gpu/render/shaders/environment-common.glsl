// UV zero is the upper left; longitude zero is +X, +Y is the north pole.
const float ENV_PI=3.141592653589793;
vec2 envUV(vec3 d){return vec2(atan(d.z,d.x)/(2.0*ENV_PI)+0.5,acos(clamp(d.y,-1.0,1.0))/ENV_PI);}
vec3 envDirection(vec2 uv){float a=(uv.x-0.5)*2.0*ENV_PI,p=uv.y*ENV_PI;return vec3(sin(p)*cos(a),cos(p),sin(p)*sin(a));}
mat3 envBasis(vec3 n){vec3 axis=abs(n.y)<0.999?vec3(0,1,0):vec3(1,0,0);vec3 t=normalize(cross(axis,n));return mat3(t,cross(n,t),n);}
vec2 envXi(uint i,uint count){return vec2((float(i)+0.5)/float(count),float(bitfieldReverse(i))*2.3283064365386963e-10);}
vec3 envGGX(vec2 xi,vec3 n,float rough){float alpha=max(rough*rough,0.002025),a2=alpha*alpha;
    float phi=2.0*ENV_PI*xi.x,c=sqrt((1.0-xi.y)/(1.0+(a2-1.0)*xi.y)),s=sqrt(max(1.0-c*c,0.0));
    return normalize(envBasis(n)*vec3(cos(phi)*s,sin(phi)*s,c));}
