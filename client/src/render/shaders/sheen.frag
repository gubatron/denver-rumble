// Lay the half-size reflections over the scene, drawn out a little up and down.
in vec2 uv;
uniform sampler2D image;
out vec4 outColor;
void main(){
  vec2 px=1./vec2(textureSize(image,0));
  // Rays are scattered from pixel to pixel, so gather a patch that is wide enough to
  // hide it. Each sample falls between four pixels.
  vec4 sum=vec4(0.);
  for(int x=-1;x<=1;x++)for(int y=-2;y<=2;y++){
    vec2 d=vec2(x,y);
    sum+=texture(image,uv+(d*2.+.5*vec2(sign(d.x),sign(d.y)))*px)*exp(-dot(d,d*vec2(.5,.25)));
  }
  outColor=sum/7.45;
}
