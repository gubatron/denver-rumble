// Lay the small fog picture over the scene.
in vec2 uv;
uniform sampler2D image;
out vec4 outColor;
void main(){
  // Every ray starts at another depth, so gather enough neighbors to hide it.
  vec2 px=1./vec2(textureSize(image,0));
  vec4 sum=texture(image,uv)*2.;
  for(int i=0;i<4;i++){
    vec2 s=vec2(i&1,i>>1)*2.-1.;
    sum+=texture(image,uv+s*px*.9)+texture(image,uv+(i<2?vec2(s.x,0.):vec2(0.,s.x))*px*1.8)*.5;
  }
  outColor=sum/8.;
}
