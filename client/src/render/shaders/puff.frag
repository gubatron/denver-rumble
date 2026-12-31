in vec3 vPos;
in vec2 vCorner;
in float vStrength;
in vec3 vLight,vLampDir;
in float vAge;
uniform float rich;
uniform bool hot;
uniform sampler2D mask,heatMap;
in float vSun;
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
  if(vKind==0)soft=smoothstep(-.18,.58,gap);
  if(soft<=0.)discard;
  float shape=1.-smoothstep(.0,1.,r);
  if(vKind==3){
    // Spark: additive, with a white-hot heart.
    float heart=shape*shape;
    outColor=vec4((vec3(2.6,1.05,.28)*heart+vec3(3.,2.3,1.3)*heart*heart*heart)*vStrength*3.4*soft,0.);
    return;
  }
  if(vKind==6){
    // A leaf tumbles, so it shows its face and then its edge. All corners share its strength.
    float own=hash(vec2(floor(vStrength*4096.),3.)),turn=time*(1.5+2.*own)+own*40.;
    vec2 q=mat2(cos(turn),sin(turn),-sin(turn),cos(turn))*d;
    q.y/=.18+.5*abs(sin(turn*1.7));
    if(dot(q,q)+abs(q.y)*.5>.8)discard;
    vec3 tint=mix(vec3(.42,.17,.025),vec3(.30,.29,.04),own)*(.75+.5*step(0.,q.y));
    vec3 c=tint*(sunColor*(.10+.22*abs(sin(turn*1.7)))*vSun+mix(groundColor,skyColor,.7)+vLight*.2);
    float a=soft*min(vStrength*3.,1.);
    outColor=vec4(c*a,a);
    return;
  }
  if(vKind==7){
    // Dust shows only where light catches it.
    vec3 c=sunColor*.13*vSun+vLight*.10+skyColor*.02;
    outColor=vec4(c*shape*shape*vStrength*soft,0.);
    return;
  }
  if(vKind>=4){
    // Water in the air. A single drop is clear with a glint, a spray is a crowd of them.
    vec3 around=mix(groundColor,skyColor,.8)*1.1+sunColor*.10*vSun+min(vLight*.22,vec3(.9));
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
    a*=1.-.88*texelFetch(mask,ivec2(gl_FragCoord.xy),0).a;
    outColor=vec4(c*a,a*mix(.95,.5,smoothstep(.25,.75,heat)));
    return;
  }
  vec2 q=vPos.xz*.9+vPos.y*vec2(.4,-.7);
  if(vKind==0 && rich>.5){
    // Curl the outer wisps faster than the core and shear the crown downwind.
    float angle=(.4+vAge*2.6)*(1.-r)+.32*sin(time*1.5+q.x);
    vec2 flow=mat2(cos(angle),sin(angle),-sin(angle),cos(angle))*d;
    flow.x-=(.24+.14*crosswind())*d.y*d.y;
    vec2 base=flow*1.65+q*.57+vec2(.12,-.52)*time;
    float billow=noise(base);
    float curl=noise(base*2.2+billow*1.7);
    float detail=noise(base*5.3+curl);
    float density=dot(vec3(billow,curl,detail),vec3(.52,.32,.16));
    float body=smoothstep(.08,.96,1.-r+(density-.56)*1.32-.29*vAge);
    float a=body*(1.-smoothstep(.64,1.,r))*vStrength*(.48+1.1*density)*soft;
    vec2 uv=gl_FragCoord.xy/vec2(textureSize(depth,0));
    a*=1.-.76*texture(mask,uv).a;
    vec2 slope=d+.72*(vec2(curl,detail)-.5);
    vec3 n=normalize(RIGHT*slope.x+UP*slope.y+EYE*(.22+sqrt(1.-r)));
    vec3 lamp=vLampDir*inversesqrt(.001+dot(vLampDir,vLampDir));
    float sun=clamp(dot(n,sunDir)*.65+.35,0.,1.);
    vec3 light=mix(groundColor,skyColor,.5+.5*n.y)*.72
      +sunColor*(.035+.34*sun+.15*(1.-body))*(.12+.88*vSun)
      +min(vLight,vec3(9.))*(.045+.27*max(0.,dot(n,lamp)));
    vec3 c=vec3(.17,.165,.16)*light*(1.24-.58*body);
    if(hot)c+=vec3(1.9,.39,.052)*texture(heatMap,uv).a*body;
    a=min(a,.64);
    outColor=vec4(c*a,a);
    return;
  }
  float churn=fbm(d*1.5+q+time*vec2(.12,-.2));
  float body=clamp(shape*1.35-(1.-churn)*(vKind==1?.75:.95)*(.35+.65*r)-.05,0.,1.);
  vec3 n=normalize(RIGHT*d.x+UP*d.y+EYE*(sqrt(max(0.,1.-r))+.25)+(churn-.5)*.9);
  vec3 tint=vKind==1?vec3(.26,.005,.007):vec3(.20,.20,.21);
  // Smoke dims towards its shaded side, and glows at a thin edge against the sun.
  float edge=(1.-body)*body*4.;
  vec3 c=tint*(sunColor*(.05+.36*max(0.,dot(n,sunDir)*.65+.35)+.10*edge)*(.12+.88*vSun)+mix(groundColor,skyColor,n.y*.5+.5)*.9+vLight*.13);
  float a=clamp(body*vStrength*(vKind==1?1.15:1.7),0.,1.)*soft;
  if(vKind==0)a*=1.-.82*texelFetch(mask,ivec2(gl_FragCoord.xy),0).a;
  outColor=vec4(c*a,a);
}
