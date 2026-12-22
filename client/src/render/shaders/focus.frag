// Tilt-shift lens. Blur follows real distance from the focal plane, so a band
// across the arena stays sharp while far streets and tall roofs melt away,
// which is what makes a full-size place read as a tabletop model.
in vec2 uv;
uniform sampler2D image,depth;
uniform vec3 focus; // plane, sharp half-depth, depth to full blur
uniform float radius;
out vec4 outColor;
float circle(vec2 p){
  float z=(texture(depth,p).r*2.-1.)/-.009;
  return clamp((abs(z-focus.x)-focus.y)/focus.z,0.,1.);
}
void main(){
  float own=circle(uv);
  vec2 px=1./vec2(textureSize(image,0));
  vec3 sum=min(texture(image,uv).rgb,vec3(18.));
  float w=1.,widest=own;
  for(int i=0;i<36;i++){
    float k=sqrt((float(i)+.5)/36.),a=float(i)*2.3999632;
    vec2 q=uv+vec2(cos(a),sin(a))*k*radius*px;
    float c=circle(q);
    // A sample counts only if its own disc reaches this pixel.
    float reach=smoothstep(k-.12,k+.06,min(c,max(own,.0)+.25*c));
    vec3 s=min(texture(image,q).rgb,vec3(18.));
    float bright=1.+min(max(s.r,max(s.g,s.b)),6.)*.35;
    sum+=s*reach*bright;w+=reach*bright;
  }
  outColor=vec4(sum/w,own);
}
