// Blur the half-size occlusion without crossing depth edges, then multiply it in.
in vec2 uv;
uniform sampler2D occlusion,depth;
out vec4 outColor;
void main(){
  vec2 px=1./vec2(textureSize(occlusion,0));
  float z=texture(depth,uv).r,w=0.;
  vec2 sum=vec2(0.);
  for(int x=-2;x<=2;x++)for(int y=-2;y<=2;y++){
    vec2 q=uv+vec2(x,y)*px;
    float k=exp(-abs(texture(depth,q).r-z)*420.);
    sum+=k*texture(occlusion,q).rg;w+=k;
  }
  sum/=max(w,1e-4);
  float ao=sum.r*sum.r*(1.6-.6*sum.r);
  // What a hollow bounces back is tinted a little, and direct sun is not held up at all.
  vec3 dim=mix(vec3(.03,.028,.036),vec3(1.),ao);
  outColor=vec4(mix(dim,vec3(1.),sum.g*.5),1.);
}
