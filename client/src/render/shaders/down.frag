in vec2 uv;
uniform sampler2D image;
uniform float threshold;
out vec4 outColor;
vec3 tap(vec2 p){
  vec3 c=min(texture(image,p).rgb,vec3(24.));
  float l=max(c.r,max(c.g,c.b));
  // Weight by brightness on the first level, so single hot pixels do not flicker.
  return threshold>0.?c*smoothstep(threshold,threshold*2.2,l)/(1.+l*.12):c;
}
void main(){
  vec2 px=1./vec2(textureSize(image,0));
  vec3 c=tap(uv)*.25;
  for(int i=0;i<4;i++){
    vec2 s=vec2(i&1,i>>1)*2.-1.;
    c+=tap(uv+s*px*1.)*.125+tap(uv+(i<2?vec2(s.x,0.)*2.:vec2(0.,s.x)*2.)*px)*.0625;
  }
  outColor=vec4(c,1.);
}
