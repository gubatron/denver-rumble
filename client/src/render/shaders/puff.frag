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
    // Spark: additive, with a white-hot heart.
    float heart=shape*shape;
    outColor=vec4((vec3(2.6,1.05,.28)*heart+vec3(3.,2.3,1.3)*heart*heart*heart)*vStrength*3.4*soft,0.);
    return;
  }
  if(vKind>=4){
    // Water in the air. A single drop is clear with a glint, a spray is a crowd of them.
    vec3 around=mix(groundColor,skyColor,.8)*1.1+sunColor*.10+min(vLight*.22,vec3(.9));
    float a;
    if(vKind==5){
      float glint=smoothstep(.45,.0,length(d-vec2(.2,.35)));
      a=(.35+.5*smoothstep(.2,.9,r)+glint)*smoothstep(1.,.75,r);
      around*=.8+1.6*glint;
    }else{
      vec2 g=d*4.5+vPos.xz*2.+vPos.y*3.;
      float beads=noise(g)*.5+noise(g*2.7)*.5;
      a=shape*(.25+.95*smoothstep(.42,.66,beads));
    }
    a=clamp(a*vStrength,0.,1.)*soft;
    outColor=vec4(around*vec3(.86,.95,1.)*a,a*.8);
    return;
  }
  vec2 q=vPos.xz*.9+vPos.y*vec2(.4,-.7);
  float churn=fbm(d*1.5+q+time*vec2(.12,-.2));
  float body=clamp(shape*1.35-(1.-churn)*(vKind==1?.75:.95)*(.35+.65*r)-.05,0.,1.);
  if(vKind==2){
    // Tongues tear along noise that rises through the world, so neighbors burn as one
    // fire. It cools from yellow-white through orange to soot, and glows more than it hides.
    vec2 w=vec2(dot(vPos,RIGHT),dot(vPos,UP));
    // Close up, as on the champion screen, a torch needs tongues of its own size.
    w*=clamp(.014/max(fwidth(w.x),1e-4),1.,5.);
    float slow=fbm(w*1.3-vec2(0.,time*1.5));
    float fast=noise(w*5.+slow*3.-vec2(0.,time*5.));
    float lick=slow*.65+fast*.35;
    float flesh=clamp(shape*1.55-(1.-lick)*1.2,0.,1.);
    float heat=clamp(vStrength*(.3+1.15*flesh)*(.5+.95*lick),0.,1.25);
    vec3 c=mix(vec3(.016,.013,.012),vec3(.75,.07,.008),smoothstep(.10,.32,heat));
    c=mix(c,vec3(3.2,.72,.06),smoothstep(.28,.58,heat));
    c=mix(c,vec3(7.,4.1,1.3),smoothstep(.62,1.05,heat));
    float a=smoothstep(0.,.42,flesh)*soft*clamp(vStrength*2.4,0.,.92);
    outColor=vec4(c*a,a*mix(.95,.5,smoothstep(.25,.75,heat)));
    return;
  }
  vec3 n=normalize(RIGHT*d.x+UP*d.y+EYE*(sqrt(max(0.,1.-r))+.25)+(churn-.5)*.9);
  vec3 tint=vKind==1?vec3(.26,.005,.007):vec3(.20,.20,.21);
  vec3 c=tint*(sunColor*(.16+.25*max(0.,dot(n,sunDir)*.65+.35))+mix(groundColor,skyColor,n.y*.5+.5)*.9+vLight*.13);
  float a=clamp(body*vStrength*(vKind==1?1.15:1.7),0.,1.)*soft;
  outColor=vec4(c*a,a);
}
