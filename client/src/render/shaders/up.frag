in vec2 uv;
uniform sampler2D image;
out vec4 outColor;
void main(){
  vec2 px=1./vec2(textureSize(image,0));
  vec3 c=texture(image,uv).rgb*4.;
  for(int i=0;i<4;i++){
    vec2 s=vec2(i&1,i>>1)*2.-1.;
    c+=texture(image,uv+s*px).rgb+texture(image,uv+(i<2?vec2(s.x,0.):vec2(0.,s.x))*px).rgb*2.;
  }
  outColor=vec4(c/16.,1.);
}
