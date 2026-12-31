in vec2 corner;
flat in vec4 dropTint;
flat in int shape;
flat in float age;
uniform sampler2D depth,mask;
out vec4 outColor;
void main(){
  ivec2 pixel=ivec2(gl_FragCoord.xy);
  if(texelFetch(mask,pixel,0).a>.01 || gl_FragCoord.z>texelFetch(depth,pixel,0).r+.00015)discard;
  float a;
  if(shape==4){
    a=1.-smoothstep(.18,1.,dot(corner,corner));
  }else if(shape==2){
    float r=length(corner);
    a=1.-smoothstep(.04,.18,abs(r-.8));
  }else if(shape==1){
    vec2 q=vec2(abs(corner.x)-.76*age,corner.y+1.-6.*age*(1.-age));
    a=1.-smoothstep(.08,.36,length(q));
  }else{
    a=(1.-abs(corner.x))*(1.-smoothstep(.34,1.,abs(corner.y)));
  }
  outColor=vec4(dropTint.rgb,dropTint.a*a);
}
