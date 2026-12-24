in vec3 vPos,vTint,vNormal,vLocal;
in vec4 vFx; // hurt flash, darkness, rim light, transparency
in vec3 vCut;
flat in int vKind;
uniform vec2 zone;
uniform float cutaway,wet,night;
uniform mat4 sunView;
uniform highp sampler2DShadow shadowMap;
uniform float shadowTexel,bias;
out vec4 outColor;
// Surface kinds. Mesh::tri and build.rs use the same numbers.
const int PAINT=1,GLOW=2,POLYMER=3,CLOTH=4,METAL=5,VISOR=6,WOOD=7,LEAF=8,STONE=9,BRICK=10,
          GRASS=11,ROCK=12,ASPHALT=13,WINDOW=14,BLOOD=15,WATER=16,SKIN=17,HAIR=18,EYEBALL=19,WET=20,CAPE=21,GLOSS=22;
vec3 sky(vec3 d,float rough){
  float h=d.y;
  vec3 c=mix(groundColor,skyColor*1.25,smoothstep(-.25,.35,h));
  // A bright horizon and broken cloud give polished surfaces something to reflect.
  c+=mix(sunColor,skyColor,.45)*.22*exp(-abs(h-.06)*7.);
  vec2 q=d.xz/(abs(h)+.35);
  c*=mix(1.,.55+.95*smoothstep(.3,.75,noise(q*2.6+4.)),(1.-rough)*.75);
  return c;
}
float sunlight(vec3 pos,vec3 n){
  float facing=dot(n,sunDir);
  if(facing<=0.)return 0.;
  vec4 s=sunView*vec4(pos+n*(.035+.05*(1.-facing))*bias,1.);
  vec3 q=s.xyz*.5+.5;
  if(any(greaterThan(abs(s.xyz),vec3(1.))))return 1.;
  float a=fract(52.9829189*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))))*6.2831853;
  float lit=0.;
  for(int i=0;i<TAPS;i++){
    float r=sqrt((float(i)+.5)/float(TAPS))*2.4*shadowTexel;
    float t=float(i)*2.3999632+a;
    lit+=texture(shadowMap,vec3(q.xy+r*vec2(cos(t),sin(t)),q.z-.0006));
  }
  lit/=float(TAPS);
  // Slow cloud shadows drift over the arena.
  float cloud=smoothstep(.42,.72,fbm(pos.xz*.022+time*.012));
  return lit*(1.-.38*cloud);
}
vec3 specular(vec3 l,vec3 n,float rough,vec3 f0){
  vec3 h=normalize(l+EYE);
  float nl=max(dot(n,l),0.),nv=max(dot(n,EYE),.05),nh=max(dot(n,h),0.),a=rough*rough,a2=a*a;
  float d=nh*nh*(a2-1.)+1.;
  float k=(rough+1.)*(rough+1.)*.125;
  vec3 f=f0+(1.-f0)*pow(1.-max(dot(EYE,h),0.),5.);
  return min(a2/(PI*d*d)*f/(4.*(nl*(1.-k)+k)*(nv*(1.-k)+k)),vec3(14.))*nl;
}
void main(){
  if(vCut.z>0. && cutaway>0.){
    // Screen-door cutaway keeps depth correct through stacked roads and vehicles.
    float d=fract(52.982*fract(dot(gl_FragCoord.xy,vec2(.06711,.00584))));
    if(d>smoothstep(5.,12.,length(vCut.xy)))discard;
  }
  vec3 face=cross(dFdx(vPos),dFdy(vPos));
  vec3 n=dot(vNormal,vNormal)>.01?normalize(vNormal):normalize(face+vec3(0.,1e-12,0.));
  if(dot(n,EYE)<0.)n=dot(vNormal,vNormal)>.01?normalize(n-EYE*dot(n,EYE)*1.02):-n;
  vec3 axis=abs(n);
  vec3 o=vLocal;
  vec2 uv=axis.y>.6?o.xz:axis.x>axis.z?o.zy:o.xy;
  bool figure=dot(vNormal,vNormal)>.01;
  float turn=0.;
  vec3 albedo=vTint,glow=vec3(0.);
  float rough=.7,metal=0.,sheen=0.,bump=0.,alpha=1.;
  float ground=vPos.y<.12&&axis.y>.8?1.:0.;
  float grain=0.,broad=0.;
  bool scenery=vKind==0||vKind>=STONE&&vKind<=WATER;
  if(scenery||vKind==WOOD){grain=noise(uv*17.);broad=fbm(uv*.55);}
  if(vKind==0||vKind==STONE){
    albedo*=(.72+.42*broad)*(.88+.2*grain);
    albedo*=.93+.12*hash(floor(uv*24.));
    // Dirt gathers low on walls and in broad stains on the ground.
    if(axis.y<.5)albedo*=mix(.62,1.,smoothstep(0.,1.1,vPos.y+broad*.6-.2));
    rough=.62+.25*grain;bump=.10;
  }else if(vKind==PAINT){
    float wear=noise(o.xz*9.+o.y*7.);
    albedo*=.88+.17*wear;
    rough=.27+.2*wear;
    if(figure){
      // Enamel over die-cast metal. Paint chips off where the casting turns.
      turn=length(fwidth(n))/(length(fwidth(vPos))+1e-4);
      float chip=smoothstep(5.,13.,turn*(.35+1.1*noise(o.xz*26.+o.y*19.)));
      albedo=mix(albedo,vec3(.50,.49,.47),chip*.85);
      metal=.25+.75*chip;rough=mix(rough,.3,chip);
      bump=.028;
    }
  }else if(vKind==GLOW){
    glow=albedo*GLOW_LEVEL;rough=.35;
  }else if(vKind==POLYMER){
    rough=.46;bump=.03;
  }else if(vKind==CLOTH){
    // Pressed clay: matte, slightly lumpy, with traces of fingerprints.
    float lump=noise(o.xz*11.+o.y*9.);
    vec2 w=uv*7.+noise(uv*5.)*1.5;
    float print=sin(length(fract(w)-.5)*46.)*smoothstep(.5,.2,length(fract(w)-.5));
    albedo*=.84+.26*lump+.05*print;
    n=normalize(n+EYE*print*.05);
    rough=.74;sheen=.35;bump=.09;
  }else if(vKind==METAL){
    float brushed=noise(vec2(o.x+o.z,o.y)*vec2(6.,90.));
    rough=.26+.2*brushed;metal=1.;
  }else if(vKind==VISOR){
    rough=.06;metal=.0;albedo*=.6;
  }else if(vKind==WOOD){
    float ring=noise(uv*vec2(3.,34.)+broad*3.);
    albedo*=.62+.55*ring;rough=.55+.2*ring;bump=.06;
  }else if(vKind==LEAF){
    // Model-railway foliage: clumps of dyed foam.
    float leaf=noise(o.xz*11.+o.y*8.)*.45+noise(o.zy*27.+o.x*19.)*.55;
    albedo*=.25+1.35*leaf*leaf+.2*leaf;
    n=normalize(n+(vec3(noise(o.zy*15.+o.x*9.),noise(o.xz*15.+o.y*9.),noise(o.xy*15.+o.z*9.))-.5)*1.25);
    rough=.62;sheen=.5;
  }else if(vKind==BRICK){
    if(axis.y<.6){
      vec2 b=vec2(uv.x/.58,uv.y/.235);
      b.x+=.5*mod(floor(b.y),2.);
      vec2 g=abs(fract(b)-.5);
      float w=fwidth(b.y);
      float joint=max(smoothstep(.45-w*.4,.485+w*.2,g.y),smoothstep(.475-w*.2,.492+w*.1,g.x))*(1.-smoothstep(.35,.8,w));
      float id=hash(floor(b));
      albedo*=.66+.55*id;
      albedo=mix(albedo,vec3(.36,.31,.27),joint*.75);
      n=normalize(n+vec3(0.,(fract(b.y)-.5)*.16*joint,0.));
    }
    albedo*=.8+.35*broad;rough=.82;bump=.08;
  }else if(vKind==GRASS){
    float blades=noise(vec2(uv.x*31.,uv.y*11.)+broad*4.)*.55+noise(uv.yx*vec2(37.,14.))*.45;
    albedo*=(.42+.95*blades)*(.72+.5*broad);
    albedo=mix(albedo,albedo*vec3(1.5,1.12,.5),smoothstep(.56,.8,fbm(uv*.21+9.))*.6);
    albedo=mix(vec3(dot(albedo,vec3(.3,.6,.1))),albedo,.72);
    n=normalize(n+vec3(noise(uv*19.)-.5,0.,noise(uv*23.+5.)-.5)*.8);
    rough=.78;sheen=.4;
  }else if(vKind==ROCK){
    float strata=noise(vec2(vPos.y*5.+broad*2.5,3.));
    float pit=fbm(uv*2.7);
    albedo*=mix(1.,.62+.62*strata,axis.y<.7?1.:.25)*(.6+.72*pit);
    albedo=mix(vec3(dot(albedo,vec3(.3,.6,.1))),albedo,.8);
    rough=.88;bump=.32;
  }else if(vKind==ASPHALT){
    float chip=hash(floor(uv*34.));
    albedo*=(.74+.3*broad)*(.78+.42*chip*grain);
    float crack=abs(noise(uv*.7+.35*noise(uv*6.))-.5)+.05*noise(uv*9.);
    float worn=smoothstep(.5,.72,fbm(uv*.13+21.));
    albedo*=mix(1.,mix(.55,1.,smoothstep(.022,.045,crack)),worn);
    rough=.8;bump=.12;
  }else if(vKind==WINDOW){
    // Rooms behind the panes: some lit, with blinds and furniture shapes.
    vec2 room=floor(uv*vec2(.42,.36)+.13);
    float on=step(.6,hash(room+3.7))*night;
    float shape=.45+.55*noise(uv*vec2(2.7,1.6)+room*9.);
    float blinds=.8+.2*noise(uv*vec2(.7,9.));
    if(axis.y<.6)glow=mix(vec3(1.,.55,.22),vec3(.6,.78,1.),step(.86,hash(room)))*on*shape*blinds*GLOW_WINDOWS;
    albedo*=.5;rough=.07;
  }else if(vKind==WATER){
    vec2 w=uv*2.2;
    n=normalize(vec3(noise(w+time*.9)-noise(w-time*.7+5.),4.2,noise(w.yx+time*.8+9.)-noise(w-time)));
    albedo*=.35;rough=.05;
  }else if(vKind==BLOOD){
    alpha=1.-vFx.w;
    float clot=noise(uv*9.);
    rough=mix(.13,.62,vFx.y)+.12*clot;
    albedo*=(.45+.7*clot)*(.6+.6*fbm(uv*1.7));
    n=normalize(n+vec3(noise(uv*6.)-.5,0.,noise(uv*6.+8.)-.5)*.3*(1.-vFx.y));
  }
  else if(vKind==SKIN){
    // Vinyl-toy skin: soft, a little oily, with pores that only show up close.
    float pore=noise(o.xz*95.+o.y*83.);
    albedo*=.95+.07*pore+.05*noise(o.xz*9.+o.y*11.);
    n=normalize(n+(vec3(pore,noise(o.zy*95.),noise(o.xy*97.))-.5)*.05);
    rough=.44+.1*pore;
  }else if(vKind==HAIR){
    float strand=noise(vec2(o.x*18.+o.y*14.,o.z*26.)+noise(o.xz*9.)*3.)*.4+noise(vec2(o.z*130.+o.y*30.,o.x*130.-o.y*40.))*.6;
    albedo*=.62+.68*strand;
    n=normalize(n+(vec3(strand,noise(o.zy*vec2(20.,60.)),strand)-.5)*.22);
    rough=.56;sheen=.0;
  }else if(vKind==EYEBALL){
    rough=.09;
  }else if(vKind==GLOSS){
    // Sprayed plastic with a few scuffs.
    float scuff=smoothstep(.62,.8,noise(o.xz*31.+o.y*47.));
    albedo*=.93+.09*noise(o.xz*9.+o.y*7.)-.1*scuff;
    rough=.3+.25*scuff;
  }else if(vKind==WET){
    rough=.16;
  }else if(vKind==CAPE){
    // Heavy cloth with a woven glint.
    vec2 w=vec2(o.x+o.z,o.y)*150.;
    albedo*=.88+.1*sin(w.x)*sin(w.y)+.12*noise(o.zy*7.);
    rough=.6;sheen=.0;
  }
  if(bump>0.)n=normalize(n+(vec3(noise(uv*8.+2.),noise(uv*8.+31.),noise(uv*8.+57.))-.5)*bump*2.);
  // Standing water after rain: dark, flat and glossy.
  if(ground>0. && wet>0. && (vKind==0||vKind==STONE||vKind==ASPHALT||vKind==BRICK||vKind==PAINT)){
    float level=fbm(vPos.xz*.17+3.)*.75+.25*noise(vPos.xz*.9);
    float damp=smoothstep(.44,.70,level)*wet,pool=smoothstep(.635,.70,level)*wet;
    albedo*=1.-.42*damp;
    rough=mix(rough,.34,damp*.7);
    rough=mix(rough,.045,pool);
    vec2 r=vPos.xz*3.;
    n=normalize(mix(n,vec3((noise(r+time)-.5)*.04,1.,(noise(r-time+7.)-.5)*.04),max(pool,damp*.6)));
  }
  float mirror=ground*wet*(1.-smoothstep(.04,.2,rough));
  float hurt=max(vFx.x,0.);
  if(vFx.x<0.){
    // Invincible: the figure is cast in polished gold.
    albedo=vec3(1.,.62,.13)*(.8+.2*noise(o.xz*9.+o.y*7.));
    metal=1.;rough=.2;
    glow=vec3(1.,.55,.08)*(.16+.12*sin(time*9.+vPos.y*4.));
  }
  albedo=mix(albedo,vec3(.9,.012,.01),hurt*.8);
  glow+=vec3(1.5,.03,.02)*hurt*.55;
  albedo*=1.-vFx.y*(vKind==BLOOD?0.:1.);
  vec3 f0=mix(vec3(.04+.055*mirror),albedo,metal);
  vec3 diffuse=albedo*(1.-metal);
  float nv=max(dot(n,EYE),0.);
  float lit=sunlight(vPos,n);
  vec3 c=sunColor*lit*(diffuse*max(dot(n,sunDir),0.)/PI+specular(sunDir,n,rough,f0));
  if(vKind==SKIN){
    // Light that went in comes out redder, just past the edge of the shadow.
    float edge=dot(n,sunDir);
    c+=sunColor*diffuse*vec3(.13,.035,.02)*smoothstep(-.45,.1,edge)*smoothstep(.75,.1,edge)*(.35+.65*lit);
  }
  // Light through leaves and grass.
  if(sheen>0.&&vKind==LEAF||vKind==GRASS)c+=sunColor*diffuse*albedo.g*sheen*max(0.,dot(-n,sunDir)*.5+.35)*.5;
  vec3 up=mix(groundColor,skyColor,n.y*.5+.5);
  c+=diffuse*up;
  vec3 env=sky(reflect(-EYE,n),rough);
  vec4 e=rough*vec4(-1.,-.0275,-.572,.022)+vec4(1.,.0425,1.04,-.04);
  float g=min(e.x*e.x,exp2(-9.28*nv))*e.x+e.y;
  vec2 ab=vec2(-1.04,1.04)*g+e.zw;
  c+=env*(f0*ab.x+ab.y);
  for(int i=0;i<lightCount;i++){
    vec3 l=lightAt[i].xyz-vPos;
    float d2=dot(l,l),r=lightAt[i].w;
    if(d2>r*r)continue;
    float fall=1.-d2*d2/(r*r*r*r);
    l/=sqrt(d2+1e-4);
    vec3 power=lightColor[i]*fall*fall/(d2+1.);
    c+=power*(diffuse*max(dot(n,l)*.85+.15,0.)/PI+specular(l,n,max(rough,.12),f0));
  }
  // A cool edge separates fighters from the ground at any hour.
  if(vFx.z>0.)c+=vFx.z*pow(1.-nv,3.)*(skyColor*1.4+sunColor*.12)*(.35+.65*max(n.y,0.));
  c+=glow;
  if(zone.x>0.){
    vec2 edge=abs(vPos.xz)-zone;
    float dist=max(edge.x,edge.y);
    if(dist>0.)c=mix(c,vec3(dot(c,vec3(.3,.5,.2)))*vec3(1.5,.16,.2)+vec3(.12,.0,.01),.62);
    float beam=exp(-abs(dist)*5.)+.7*step(abs(dist),.1);
    c+=vec3(.12,1.9,1.3)*beam*(.75+.25*sin((vPos.x+vPos.z)*2.-time*5.));
  }
  outColor=vec4(c,alpha);
}
