// Lay the half-size reflections over the scene, drawn out a little up and down.
in vec2 uv;
uniform sampler2D image;
out vec4 outColor;
void main(){
  vec2 px=1./vec2(textureSize(image,0));
  // Each sample falls between four pixels, so eight of them cover a wide patch.
  vec4 sum=vec4(0.);
  for(int i=0;i<8;i++){
    float y=float(i/2)*2.-3.;
    sum+=texture(image,uv+vec2(i%2==0?-.6:.6,y)*px)*(abs(y)<2.?.17:.08);
  }
  outColor=sum;
}
