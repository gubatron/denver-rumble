// A line around every fighter: friend, enemy or you.
in vec2 uv;
uniform sampler2D mask;
uniform float width;
out vec4 outColor;
void main(){
  vec2 px=width/vec2(textureSize(mask,0));
  vec4 near=vec4(0.);
  for(int i=0;i<12;i++){
    float a=float(i)*.5235988;
    vec2 d=vec2(cos(a),sin(a))*px;
    vec4 c=texture(mask,uv+d);
    if(c.a>near.a)near=c;
    c=texture(mask,uv+d*.5);
    if(c.a>near.a)near=c;
  }
  // Edges of the mask blend with black, so take the color back out.
  outColor=vec4(pow(near.rgb/max(near.a,.01),vec3(2.2))*.95,near.a*.85*(1.-texture(mask,uv).a));
}
