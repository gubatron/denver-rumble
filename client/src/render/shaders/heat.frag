in vec3 plume;
in vec2 world;
uniform sampler2D depth;
out vec4 outColor;
void main(){
  float r=dot(plume.xy,plume.xy);
  if(r>=1.)discard;
  float gap=texture(depth,gl_FragCoord.xy*2./vec2(textureSize(depth,0))).r-gl_FragCoord.z;
  float a=plume.z*(1.-smoothstep(.02,1.,r))*smoothstep(0.,.002,gap);
  // A shared rising field keeps overlapping sources moving together.
  vec2 q=world*vec2(3.,1.8)-vec2(.24,2.8)*time;
  vec2 bend=vec2(noise(q),noise(q.yx+17.));
  outColor=vec4(bend*a,a,a);
}
