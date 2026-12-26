// Blur the half-size occlusion without crossing depth edges, then multiply it in.
in vec2 uv;
uniform sampler2D occlusion,depth;
out vec4 outColor;
void main(){
  vec2 px=1./vec2(textureSize(occlusion,0));
  float z=texture(depth,uv).r,sum=0.,w=0.;
  for(int x=-2;x<=2;x++)for(int y=-2;y<=2;y++){
    vec2 q=uv+vec2(x,y)*px;
    float k=exp(-abs(texture(depth,q).r-z)*420.);
    sum+=k*texture(occlusion,q).r;w+=k;
  }
  float ao=sum/max(w,1e-4);
  outColor=vec4(mix(vec3(.018,.02,.035),vec3(1.),ao*ao*(1.6-.6*ao)),1.);
}
