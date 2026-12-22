in vec3 vPos;
in vec2 vCorner;
in float vStrength;
in vec3 vLight;
flat in int vKind;
uniform sampler2D depth;
out vec4 outColor;
void main(){
  vec2 d=vCorner;
  float r=dot(d,d);
  if(r>1.)discard;
  // Compare with the scene, and fade where a particle meets a surface.
  float scene=(texelFetch(depth,ivec2(gl_FragCoord.xy),0).r*2.-1.)/-.009;
  float gap=(gl_FragCoord.z*2.-1.)/-.009-scene;
  float soft=clamp(gap*(vKind==3?6.:2.2)+(vKind==3?1.:.35),0.,1.);
  if(soft<=0.)discard;
  float shape=1.-smoothstep(.0,1.,r);
  if(vKind==3){
    // Spark: additive.
    outColor=vec4(vec3(2.6,1.25,.42)*shape*shape*vStrength*4.*soft,0.);
    return;
  }
  vec2 q=vPos.xz*.9+vPos.y*vec2(.4,-.7);
  float churn=fbm(d*1.5+q+time*vec2(.12,-.2));
  float body=clamp(shape*1.35-(1.-churn)*(vKind==1?.75:.95)*(.35+.65*r)-.05,0.,1.);
  if(vKind==2){
    // Fire cools from yellow-white through orange to soot. Each tongue hides
    // what is behind it, so the fireball keeps its shape.
    float edge=smoothstep(.06,.42,body);
    float heat=clamp(vStrength*(.35+.95*body)*(.55+.75*churn),0.,1.2);
    vec3 c=mix(vec3(.018,.015,.014),vec3(.95,.10,.012),smoothstep(.12,.42,heat));
    c=mix(c,vec3(3.4,.95,.12),smoothstep(.36,.68,heat));
    c=mix(c,vec3(7.,4.6,1.9),smoothstep(.70,1.05,heat));
    float a=edge*soft*clamp(vStrength*2.6,0.,.94);
    outColor=vec4(c*a,a);
    return;
  }
  vec3 n=normalize(RIGHT*d.x+UP*d.y+EYE*(sqrt(max(0.,1.-r))+.25)+(churn-.5)*.9);
  vec3 tint=vKind==1?vec3(.26,.005,.007):vec3(.20,.20,.21);
  vec3 c=tint*(sunColor*(.16+.25*max(0.,dot(n,sunDir)*.65+.35))+mix(groundColor,skyColor,n.y*.5+.5)*.9+vLight*.13);
  float a=clamp(body*vStrength*(vKind==1?1.15:1.7),0.,1.)*soft;
  outColor=vec4(c*a,a);
}
