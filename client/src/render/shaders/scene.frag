in vec3 vPos,vTint,vNormal,vLocal;
in vec4 vFx; // hurt flash, darkness, rim light, transparency
in vec3 vCut;
flat in int vKind;
uniform vec2 zone;
uniform bool snowCover;
uniform float cutaway,wet,night;
uniform mat4 sunView;
uniform highp sampler2DShadow shadowMap;
uniform sampler2D shadowRaw; // the same map, to read distances from
uniform vec2 sunSpan;        // half its width and half its depth, in units of the world
uniform float bias,rich;
uniform sampler2D around;    // the sky, blurrier in every level. See sky.frag.
#ifndef MIRROR
uniform sampler2D reflected; // the scene upside down, as level ground mirrors it
uniform float mirrored;
#endif
// Light that bounced and how much sky is in view, by place. See bounce.rs.
uniform sampler3D bounceLight,bounceLean;
uniform vec3 bounceFrom,bounceSpan;
uniform float bounced;
uniform highp sampler2DArray tones,forms; // see matter.frag
uniform int ringCount;
uniform vec4 rings[24]; // x, z, radius, strength
out vec4 outColor;
// Surface kinds. Mesh::tri and build.rs use the same numbers.
const int PAINT=1,GLOW=2,POLYMER=3,CLOTH=4,METAL=5,VISOR=6,WOOD=7,LEAF=8,STONE=9,BRICK=10,
          GRASS=11,ROCK=12,ASPHALT=13,WINDOW=14,BLOOD=15,WATER=16,SKIN=17,HAIR=18,EYEBALL=19,WET=20,CAPE=21,GLOSS=22,LACQUER=23;
vec3 sky(vec3 d,float level){
  return textureLod(around,vec2(atan(d.z,d.x+1e-5)/(2.*PI)+.5,acos(clamp(d.y,-1.,1.))/PI),level).rgb;
}
const float MATT=5.; // the level that holds light for matt surfaces
// `flat_` is the surface without its relief. It says how a wide filter has to lean.
float sunlight(vec3 pos,vec3 n,vec3 flat_){
  float facing=dot(n,sunDir);
  if(facing<=0.)return 0.;
  vec4 s=sunView*vec4(pos+n*(.035+.05*(1.-facing))*bias,1.);
  vec3 q=s.xyz*.5+.5;
  float lit=1.;
  if(all(lessThan(abs(s.xyz),vec3(1.)))){
#ifdef MIRROR
    lit=texture(shadowMap,vec3(q.xy,q.z-.0006));
#else
    // Shadows are sharp where they begin and melt with distance from what throws them.
    float turn=fract(52.9829189*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))))*6.2831853;
    vec2 lean=vec2(dot(vec3(sunView[0][0],sunView[1][0],sunView[2][0]),flat_),dot(vec3(sunView[0][1],sunView[1][1],sunView[2][1]),flat_))
      *sunSpan.x*sunSpan.x/sunSpan.y/max(dot(flat_,sunDir),.3);
    float widest=.6*bias/(2.*sunSpan.x),sum=0.,hits=0.;
    float wide=.05*bias/(2.*sunSpan.x);
    if(rich>0.)for(int i=0;i<SEEK;i++){
      float t=float(i)*2.3999632+turn;
      vec2 o=sqrt((float(i)+.5)/float(SEEK))*widest*vec2(cos(t),sin(t));
      float z=textureLod(shadowRaw,q.xy+o,0.).r;
      if(z<q.z+dot(o,lean)-.0005){sum+=z;hits++;}
    }
    if(hits>0.||rich==0.){
      if(hits>0.)wide=clamp(max(q.z-sum/hits,0.)*2.*sunSpan.y*.045,.03,.6*bias)/(2.*sunSpan.x);
      // Deep inside a shadow a few looks are enough.
      int taps=hits>float(SEEK)-.5?4:TAPS;
      lit=0.;
      for(int i=0;i<taps;i++){
        float t=float(i)*2.3999632+turn;
        vec2 o=sqrt((float(i)+.5)/float(taps))*wide*vec2(cos(t),sin(t));
        lit+=texture(shadowMap,vec3(q.xy+o,q.z+dot(o,lean)-.0005));
      }
      lit/=float(taps);
    }
#endif
  }
  // Slow cloud shadows drift over the arena.
  float cloud=smoothstep(.42,.72,fbm(pos.xz*.022+time*.012));
  return lit*(1.-.38*cloud);
}
// How much sunlight comes out here after going in on the other side: the shadow map knows
// how thick the thing is.
float through(vec3 pos,vec3 n,float dense){
  vec3 q=(sunView*vec4(pos-n*.02,1.)).xyz*.5+.5;
  float thick=max(q.z-textureLod(shadowRaw,q.xy,0.).r,0.)*2.*sunSpan.y;
  return exp(-thick*dense);
}
#ifdef LAMPS
// How much of light i arrives. Lamps are larger than points, so the edge is soft.
float lamplight(int i,vec3 pos,vec3 n,vec3 l,float d){
  vec2 s=lampShade[i];
  if(s.y<=0.)return 1.;
  vec2 q;vec3 tile;
  float flat_=clamp(dot(n,l),0.,1.);
  if(!lampSees(i,pos+n*(.03+.011*d*(1.6-flat_))+l*.02,q,tile))return 1.;
  tile.z-=.02;
  float turn=fract(52.9829189*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))))*6.2831853,lit=0.;
  float wide=(.05+.012*d)*.5/tile.z;
  for(int k=0;k<LAMP_TAPS;k++){
    float t=float(k)*2.3999632+turn;
    lit+=lampLit(q+sqrt((float(k)+.5)/float(LAMP_TAPS))*wide*vec2(cos(t),sin(t)),tile);
  }
  return 1.-s.y*(1.-lit/float(LAMP_TAPS));
}
#endif
vec3 specular(vec3 l,vec3 n,float rough,vec3 f0){
  vec3 h=normalize(l+EYE);
  float nl=max(dot(n,l),0.),nv=max(dot(n,EYE),.05),nh=max(dot(n,h),0.),a=rough*rough,a2=a*a;
  float d=nh*nh*(a2-1.)+1.;
  float k=(rough+1.)*(rough+1.)*.125;
  vec3 f=f0+(1.-f0)*pow(1.-clamp(dot(EYE,h),0.,1.),5.);
  return min(a2/(PI*d*d)*f/(4.*(nl*(1.-k)+k)*(nv*(1.-k)+k)),vec3(14.))*nl;
}
// Tilts a normal by a height in units of the world, without needing coordinates.
vec3 carve(vec3 n,float h){
  vec3 sx=dFdx(vPos),sy=dFdy(vPos);
  vec3 a=cross(sy,n),b=cross(n,sx);
  float det=dot(sx,a);
  vec3 slope=sign(det)*(dFdx(h)*a+dFdy(h)*b);
  slope/=abs(det)+1e-9;
  float steep=length(slope);
  // At the edge of a triangle the differences mean nothing.
  float sure=smoothstep(.1,.4,dot(n,EYE));
  return steep<1e4?normalize(n-slope*min(1.,1.1/(steep+1e-4))*sure):n;
}
// The painted materials, by layer.
const int CONCRETE=0,TAR=1,CLIFF=2,WALL=3,TURF=4,TIMBER=5,WEAVE=6,HIDE=7,PLATE=8,EARTH=9;
struct Matter{vec3 c;float rough,open,h,shade;vec2 slope;vec2 qx,qy;};
// `side` and `up` are the two directions of `uv` in the world, `n` is what they lie on.
// `deep` is how far the relief sinks in, and `mixed` hides that the square repeats.
Matter lay(int layer,vec2 uv,vec3 side,vec3 up,vec3 n,float deep,bool mixed){
  vec2 q=uv*.25,dx=dFdx(q),dy=dFdy(q);
  float l=float(layer);
  if(deep>0.){
    // Looking at an angle, low places show what lies behind their rim.
    vec2 lean=vec2(dot(EYE,side),dot(EYE,up))/max(dot(EYE,n),.3)*deep*.25;
    float h=textureGrad(forms,vec3(q,l),dx,dy).b;
    h=textureGrad(forms,vec3(q+lean*(h-.5),l),dx,dy).b;
    q+=lean*(h-.5);
  }
  vec4 t=textureGrad(tones,vec3(q,l),dx,dy),f=textureGrad(forms,vec3(q,l),dx,dy);
#ifndef MIRROR
  if(mixed){
    // A second copy, turned and a little larger, takes over in patches.
    vec2 r=vec2(-q.y,q.x)*.83+.37,rx=vec2(-dx.y,dx.x)*.83,ry=vec2(-dy.y,dy.x)*.83;
    vec4 t2=textureGrad(tones,vec3(r,l),rx,ry),f2=textureGrad(forms,vec3(r,l),rx,ry);
    f2.xy=vec2(f2.y,1.-f2.x);
    float k=smoothstep(.42,.58,noise(uv*.23+l*7.)+.35*(f2.b-f.b));
    t=mix(t,t2,k);f=mix(f,f2,k);
  }
#endif
  Matter m;
  m.c=t.rgb*2.;m.rough=t.a;m.open=f.a;m.h=f.b;m.slope=(f.xy-.5)*2.5;
  // The relief throws small shadows of its own.
  m.shade=1.;
  if(deep>0.){
    vec2 low=vec2(dot(sunDir,side),dot(sunDir,up))/max(dot(sunDir,n),.35);
    float rise=max(textureGrad(forms,vec3(q+low*.006,l),dx,dy).b,textureGrad(forms,vec3(q+low*.015,l),dx,dy).b-.04);
    m.shade=1.-clamp((rise-f.b)*7.,0.,.75);
  }
  return m;
}
// Geometry supplies the gaps. A common tint across nearby leaves keeps sprays legible.
float leaves(vec3 p){
  return noise((p.xz+p.y*vec2(.46,-.74))*4.5);
}
// The same for figures, which have no flat sides: seen along the axis they face most.
Matter wrap(int layer,vec3 o,float times){
  vec3 f=abs(cross(dFdx(o),dFdy(o)));
  bool top=f.y>f.x&&f.y>f.z,end=f.x>f.z;
  vec2 q=top?o.xz:end?o.zy:o.xy;
  vec3 ox=dFdx(o),oy=dFdy(o);
  Matter m;
  m.qx=top?ox.xz:end?ox.zy:ox.xy;m.qy=top?oy.xz:end?oy.zy:oy.xy;
  vec3 at=vec3(q*times*.25+.13,float(layer));
  vec4 t=texture(tones,at),g=texture(forms,at);
  m.c=t.rgb*2.;m.rough=t.a;m.open=g.a;m.h=g.b;m.shade=1.;m.slope=(g.xy-.5)*2.5;
  return m;
}
// Leans a normal by the painted relief of a material that was wrapped around a figure.
vec3 press(vec3 n,Matter m,float k){
  vec3 sx=dFdx(vPos),sy=dFdy(vPos),a=cross(sy,n),b=cross(n,sx);
  vec3 t=a*m.qx.x+b*m.qy.x,u=a*m.qx.y+b*m.qy.y;
  float big=max(dot(t,t),dot(u,u));
  if(big<1e-20)return n;
  return normalize(n-(t*m.slope.x+u*m.slope.y)/sqrt(big)*sign(dot(sx,a))*k*smoothstep(.05,.4,dot(n,EYE)));
}
// Plates that have seen a war: matt paint, ground down to steel where they turn, with dirt
// that stayed in the hollows.
void armor(vec3 o,inout vec3 n,inout vec3 albedo,inout float rough,inout float metal,inout float tall,inout float open){
  Matter m=wrap(PLATE,o,1.9),d=wrap(CONCRETE,o.yzx,2.6);
  float turn=length(fwidth(n))/(length(fwidth(vPos))+1e-4);
  float bare=smoothstep(6.,26.,turn*(.3+1.5*d.h));
  bare=max(bare,smoothstep(.60,.70,noise(o.xz*15.+o.y*13.)*.7+.45*(d.h-.3)));
  float dust=smoothstep(.35,.75,fbm(o.xz*4.+o.y*5.));
  float l=dot(albedo,vec3(.3,.58,.12));
  albedo=mix(vec3(l),albedo,.72)*.78*(.62+.42*d.c.r);
  albedo=mix(albedo,vec3(.16,.13,.095)*d.c,dust*.42);
  albedo=mix(albedo,vec3(.34,.33,.32)*m.c,bare*.85);
  rough=mix(mix(.46,.8,dust),clamp(m.rough,.28,.6),bare);
  metal=.9*bare;tall=.02*d.h/2.6;open=d.open;
  n=press(press(n,d,.55),m,.35*bare);
}
// Festoon cables can occupy a single texel. A shelter extends beyond
// that texel along both axes.
bool sheltered(vec3 pos){
  vec2 q=pos.xz;
  float h=pos.y+.08;
  if(roofAt(q)<=h)return false;
  vec2 d=vec2(.22,0.);
  return (roofAt(q+d)>h || roofAt(q-d)>h) &&
         (roofAt(q+d.yx)>h || roofAt(q-d.yx)>h);
}
void paint(){
  if(vCut.z>0. && cutaway>0.){
    // Screen-door cutaway keeps depth correct through stacked roads and vehicles.
    float d=fract(52.982*fract(dot(gl_FragCoord.xy,vec2(.06711,.00584))));
    // Only what stands between the player and the camera has to give way.
    float hides=smoothstep(-.6,.6,vCut.z-50.);
    if(d>mix(1.,smoothstep(5.,12.,length(vCut.xy)),hides))discard;
  }
  vec3 face=cross(dFdx(vPos),dFdy(vPos));
  vec3 n=dot(vNormal,vNormal)>.01?normalize(vNormal):normalize(face+vec3(0.,1e-12,0.));
  if(dot(n,EYE)<0.)n=dot(vNormal,vNormal)>.01?normalize(n-EYE*dot(n,EYE)*1.02):-n;
  vec3 axis=abs(n),flat_=n;
  vec3 o=vLocal;
  vec2 uv=axis.y>.6?o.xz:axis.x>axis.z?o.zy:o.xy;
  bool figure=dot(vNormal,vNormal)>.01;
  // Up close, scenery needs finer grain.
  float fine=!figure&&bias<.5?2.6:1.;
  uv*=fine;
  // Detail finer than a pixel only glitters, so it fades to its average.
  vec2 fw=max(abs(dFdx(uv)),abs(dFdy(uv)));
  float px=max(fw.x,fw.y);
#define SEEN(f) (1.-smoothstep(.22,.6,float(f)*px))
#define SOFT(v,f) mix(.5,v,SEEN(f))
  float turn=0.,coat=0.,calm=1.;
  vec3 albedo=vTint,glow=vec3(0.);
  float rough=.7,metal=0.,sheen=0.,bump=0.,alpha=1.;
  float ground=vPos.y<.12&&axis.y>.8?1.:0.;
  float grain=0.,broad=0.;
  float tall=0.; // height of the carving, in units of the world
  bool scenery=vKind==0||vKind>=STONE&&vKind<=WATER;
  if(scenery||vKind==WOOD)broad=fbm(uv*.55);
  vec3 side=axis.y>.6||axis.x<=axis.z?vec3(1.,0.,0.):vec3(0.,0.,1.),over=axis.y>.6?vec3(0.,0.,1.):vec3(0.,1.,0.);
  float open=1.,shade=1.;
  Matter mt;
  int layer=vKind==0||vKind==STONE?CONCRETE:vKind==ASPHALT?TAR:vKind==BRICK&&axis.y<.6?WALL:vKind==BRICK?CONCRETE:vKind==GRASS?TURF:vKind==ROCK?(axis.y>.8?EARTH:CLIFF):vKind==WOOD?TIMBER:-1;
  if(layer>=0){
    vec2 at=uv;vec3 a=side,b=over;
#ifdef MIRROR
    const float relief=0.;
#else
    const float relief=1.;
#endif
    float deep=figure?0.:layer==CLIFF?.24:layer==WALL?.10:layer==TURF?.2:layer==EARTH?.13:layer==TAR?.05:layer==CONCRETE?.035:.03;
    mt=lay(layer,at,a,b,n,relief*deep/fine,layer!=WALL&&layer!=TIMBER);
    float k=layer==CLIFF?1.1:layer==TURF?.8:1.;
    if(!figure)n=normalize(n-(a*mt.slope.x+b*mt.slope.y)*k*max(dot(n,EYE),.0));
    open=mt.open;shade=mt.shade;grain=mt.h;
  }
  if(vKind==0||vKind==STONE){
    // Things that were painted keep more of their own color.
    albedo*=mix(vec3(1.),mt.c,.9)*(.74+.44*broad);
    // Dirt gathers low on walls and in broad stains on the ground.
    if(axis.y<.5)albedo*=mix(.58,1.,smoothstep(0.,1.1,vPos.y+broad*.6-.2));
    if(ground>0.){
      // Trodden concrete: water stains, old gum, and grit that never got swept.
      float stain=.6*noise(uv*.4+31.)+.4*noise(uv*1.1+7.);
      albedo*=mix(.62,1.1,smoothstep(.3,.66,stain));
      vec2 spot=uv*1.7,cell=floor(spot);
      float gum=length(fract(spot)-.25-.5*vec2(hash(cell),hash(cell+7.)))-.05*hash(cell+3.);
      albedo*=mix(.6,1.,max(smoothstep(.0,.03,gum),step(hash(cell+13.),.72)));
      // Bright paint wears through where people and tires go.
      float light=smoothstep(.36,.5,dot(vTint,vec3(.3,.6,.1)))*step(max(vTint.r,vTint.g)-vTint.b,.22);
      if(light>0.){
        float rub=fbm(uv*1.9+5.)*.7+.5*(mt.h-.35);
        albedo=mix(albedo,vec3(.05,.052,.058)*mt.c,light*smoothstep(.54,.66,rub)*.6);
      }
    }else if(axis.y<.5){
      // Rain draws soot down the walls.
      float streak=noise(vec2(uv.x*5.,uv.y*.45))*.6+noise(vec2(uv.x*17.,uv.y*.8))*.4;
      albedo*=mix(1.,.45,smoothstep(.48,.8,streak));
    }
    rough=mt.rough;
  }else if(vKind==PAINT){
    float wear=noise(o.xz*9.+o.y*7.);
    if(!figure){
      // Big moving things have been through a lot: grime in patches, scuffs, dull and greasy spots.
      vec2 hide=uv*1.3+vec2(dot(vTint,vec3(3.,7.,5.)));
      float grime=fbm(hide),scuff=SOFT(noise(uv*vec2(5.,23.)),23);
      albedo*=(.72+.34*grime)*(.88+.2*scuff);
      albedo=mix(albedo,vec3(.06,.05,.045),.14*smoothstep(.5,.25,grime));
      rough=.3+.3*grime+.12*scuff;tall=.02*grime+.004*wear*SEEN(9);
    }else if(vFx.z<=0.){
      coat=1.;
    }else{
      armor(o,n,albedo,rough,metal,tall,open);
    }
  }else if(vKind==LACQUER){
    coat=1.;
  }else if(vKind==GLOW){
    glow=albedo*GLOW_LEVEL;rough=.35;
  }else if(vKind==POLYMER){
    rough=.46;bump=.03;
  }else if(vKind==CLOTH){
    // Coarse cloth and boiled leather: creased, stained, a little greasy.
    mt=wrap(WEAVE,o,6.);
    float lump=fbm(o.xz*5.+o.y*vec2(4.,-3.)),fold=smoothstep(0.,.12,abs(noise(o.xz*6.+o.y*vec2(3.1,-2.3)+lump)-.5));
    albedo*=mt.c*(.55+.6*lump)*mix(.55,1.05,fold);
    tall=.016*fold+.012*lump;
    n=press(n,mt,.7);
    rough=mt.rough;sheen=.35;open=mt.open*mix(.6,1.,fold);
  }else if(vKind==METAL){
    mt=wrap(PLATE,o,figure?1.6:.6);
    float rust=smoothstep(.62,.9,mt.rough);
    // The painted square is nearly white where the metal is clean.
    albedo=mix(albedo*mt.c,mt.c*vec3(.30,.27,.25),rust);
    rough=mt.rough;metal=1.-.85*rust;open=mt.open;
    n=press(n,mt,.6);
  }else if(vKind==VISOR){
    rough=.06;metal=.0;albedo*=.6;
  }else if(vKind==WOOD){
    albedo*=mt.c*(.66+.5*broad);rough=mt.rough;
  }else if(vKind==LEAF){
    float patchLight=leaves(o);
    albedo*=mix(vec3(.66,.74,.76),vec3(1.31,1.17,.91),patchLight);
    rough=.65;sheen=.64;
  }else if(vKind==BRICK){
    albedo*=mt.c*(.62+.55*broad);rough=mt.rough;
    if(axis.y<.5){
      albedo*=mix(.6,1.,smoothstep(0.,1.3,vPos.y+broad*.7-.2));
      albedo*=mix(1.,.55,smoothstep(.5,.8,noise(vec2(uv.x*4.,uv.y*.4))));
    }
  }else if(vKind==GRASS){
    float dry=smoothstep(.5,.78,fbm(uv*.21+9.));
    albedo*=mt.c*(.66+.55*broad);
    albedo=mix(albedo,albedo*vec3(1.6,1.15,.55),dry*.7);
    // Where everybody walks, the soil comes through.
    float bare=smoothstep(.60,.74,fbm(uv*.33+40.)+.3*(.5-mt.h));
    albedo=mix(albedo,vec3(.105,.075,.045)*(.6+.8*mt.open),bare*.8);
    albedo=mix(vec3(dot(albedo,vec3(.3,.6,.1))),albedo,.8);
    rough=mt.rough;sheen=.4;
  }else if(vKind==ROCK){
    float strata=noise(vec2(vPos.y*3.1+broad*1.7,3.)),bed=noise(vec2(vPos.y*11.+broad*2.,8.));
    albedo*=mt.c*(.66+.5*broad);
    if(axis.y<.8)albedo*=mix(vec3(.62,.58,.60),vec3(1.22,1.14,1.04),.65*strata+.35*bed);
    albedo=mix(vec3(dot(albedo,vec3(.3,.6,.1))),albedo,.84);
    rough=mt.rough;
  }else if(vKind==ASPHALT){
    // Tire tracks polished dark, oil, and squares of newer tar.
    vec2 lot=floor(uv*vec2(.19,.27)+.31*floor(uv.yx*.21));
    float patchy=step(.83,hash(lot+5.)),oil=smoothstep(.66,.8,noise(uv*.7+13.));
    albedo*=mt.c*(.62+.6*broad)*(1.-.3*patchy)*(1.-.45*oil);
    rough=mix(mt.rough,.42,max(patchy*.35,oil*.7));
  }else if(vKind==WINDOW){
    // Rooms behind the panes: some lit, with blinds and furniture shapes.
    vec2 room=floor(uv*vec2(.42,.36)+.13);
    float on=step(.6,hash(room+3.7))*night;
    float shape=.45+.55*noise(uv*vec2(2.7,1.6)+room*9.);
    float blinds=.8+.2*noise(uv*vec2(.7,9.));
    if(axis.y<.6)glow=mix(vec3(1.,.55,.22),vec3(.6,.78,1.),step(.86,hash(room)))*on*shape*blinds*GLOW_WINDOWS;
    albedo*=.5;rough=.07;
  }else if(vKind==WATER){
    // Night water: slow swell, fine ripples, and rings around whoever wades through.
    vec2 w=uv*.8;
    vec2 tilt=vec2(noise(w+time*.35)-noise(w-time*.3+5.),noise(w.yx+time*.32+9.)-noise(w-time*.38+3.))*.10;
    w=uv*vec2(2.3,3.4);
    tilt+=vec2(noise(w+time*.9)-noise(w-time*.7+5.),noise(w.yx+time*.8+9.)-noise(w-time))*.09*SEEN(3.4);
    float foam=0.,crest=0.;
    if(axis.y>.8)for(int i=0;i<ringCount;i++){
      vec2 v=vPos.xz-rings[i].xy;
      float d=length(v),g=d-rings[i].z,k=rings[i].w;
      if(g>.45||k<=0.)continue;
      // A steep front with smaller waves behind it.
      vec2 wave=v/(d+.01)*sin(g*11.)*exp(g*(g<0.?1.3:-9.))*k;
      tilt+=wave*.8;
      // Slopes that face the sky's bright side shine, the others go dark.
      crest+=dot(wave,vec2(.5,-.86));
      foam+=k*smoothstep(1.,.2,d/(.4+.6*rings[i].z))+.55*k*k*exp(-g*g*60.);
    }
    n=normalize(vec3(-tilt.x,1.,-tilt.y));
    // White water breaks up into bubbles.
    if(foam>0.){
      vec2 b=vPos.xz*7.;
      float froth=noise(b+time*.8)*.55+noise(b*2.3-time)*.45;
      foam=smoothstep(.55,.85,froth+.5*min(foam,1.)-.2)*min(foam*2.,1.);
    }
    albedo=mix(albedo*.3,vec3(.55,.64,.66),foam*.9);rough=mix(.06,.6,foam);
    glow+=(skyColor*.9+sunColor*.05)*max(crest,0.)*.5;albedo*=1.-.6*clamp(-crest,0.,1.);
    calm=1.-foam-min(dot(tilt,tilt)*2.,.45);
  }else if(vKind==BLOOD){
    alpha=1.-vFx.w;
    float clot=noise(uv*9.);
    rough=mix(.13,.62,vFx.y)+.12*clot;
    albedo*=(.45+.7*clot)*(.6+.6*fbm(uv*1.7));
    n=normalize(n+vec3(noise(uv*6.)-.5,0.,noise(uv*6.+8.)-.5)*.3*(1.-vFx.y));
  }
  else if(vKind==SKIN){
    // Pores and fine creases, blood under thin skin, and a film of oil where it stretches.
    Matter pores=wrap(CONCRETE,o,6.);
    float flush=smoothstep(.42,.72,fbm(o.xz*7.+o.y*6.)),spots=SOFT(noise(o.xy*41.+o.z*37.),41);
    albedo*=mix(vec3(1.),vec3(1.03,.88,.85),flush*.4);
    albedo*=(.88+.16*pores.c.r)*(.90+.16*spots);
    // Dirt and sweat.
    albedo*=mix(.91,1.03,smoothstep(.28,.6,fbm(o.xz*5.+o.y*6.)));
    n=press(n,pores,.22);tall=.0011*spots;open=.8+.2*pores.open;
    rough=.60-.10*spots+.10*pores.h;
  }else if(vKind==HAIR){
    // Strands run down the sides and back over the top, in locks that wander a little.
    vec3 facet=abs(cross(dFdx(o),dFdy(o)));
    float lock=noise(vec2(o.z*9.+o.y*3.,o.x*9.-o.y*4.));
    float across=(facet.z>max(facet.x,facet.y)?o.x:o.z)+.035*lock+.006*sin((o.x+o.y)*31.);
    float px2=length(vec2(dFdx(o.x)+dFdx(o.z),dFdy(o.x)+dFdy(o.z)))*.8;
    // Strands thinner than a pixel melt into their average.
    float strand=.5,share=.62;
    for(float f=85.;f<460.;f*=1.9){
      strand+=(noise(vec2(across*f,(o.y+o.x)*f*.07+f))-.5)*share*(1.-smoothstep(.3,.7,px2*f));
      share*=.85;
    }
    strand=clamp(.5+(strand-.5)*2.1,0.,1.);
    albedo*=(.30+1.2*strand)*(.62+.6*lock);
    n=normalize(n+vec3(.6,0.,.8)*(strand-.5)*.6);
    // Light runs along hair in a band, not in a spot.
    vec3 along=normalize(vec3(n.x*n.y,-(n.x*n.x+n.z*n.z)-.02,n.z*n.y)+.25*(strand-.5));
    float t1=dot(along,normalize(sunDir+EYE)+n*.12);
    glow+=albedo*(sunColor*.10+skyColor*.35)*pow(max(1.-t1*t1,0.),20.)*(.15+.9*strand)*.6;
    rough=.62;open=.45+.55*strand;sheen=.0;
  }else if(vKind==EYEBALL){
    rough=.09;
  }else if(vKind==GLOSS){
    armor(o,n,albedo,rough,metal,tall,open);
  }else if(vKind==WET){
    // Raw tissue: blotched, threaded with vessels, slick only where slime runs.
    vec3 w=o*3.1;
    float blotch=noise(w.xz*1.7+w.y*1.3)*.6+noise(w.zy*3.9+w.x*2.1)*.4;
    float thread=abs(noise(w.xz*2.3+w.y*1.9+1.4*blotch)-.5);
    float vessel=1.-smoothstep(.012,.05,thread);
    float slime=smoothstep(.4,.7,noise(w.zx*2.7-w.y*2.2));
    float gray=dot(albedo,vec3(.3,.6,.1));
    albedo=mix(vec3(gray),albedo,.78)*(.42+.75*blotch);
    albedo=mix(albedo,albedo*vec3(.6,.16,.2),vessel*.65);
    tall=.012*blotch+.006*vessel;
    rough=mix(.42,.1,slime);
  }else if(vKind==CAPE){
    // Heavy cloth with a woven glint.
    vec2 w=vec2(o.x+o.z,o.y)*150.;
    albedo*=.88+.1*sin(w.x)*sin(w.y)*(1.-smoothstep(.25,.9,fwidth(w.x)+fwidth(w.y)))+.12*noise(o.zy*7.);
    rough=.6;sheen=.0;
  }
  if(coat>0.){
    // Car paint: a smooth clear coat over color, with road dirt creeping up from below.
    float dust=fbm(vPos.xz*1.3+vPos.y*1.7);
    float road=smoothstep(.95,.1,vPos.y+.5*dust)*step(axis.y,.8);
    float film=.55*road+.3*smoothstep(.45,.75,dust);
    albedo=mix(albedo*(.8+.2*dust),vec3(.10,.085,.07),film*.75);
    rough=mix(.13,.62,min(film*1.5,1.));
    tall=0.;
  }
  if(scenery&&vKind!=WATER&&vKind!=BLOOD){
    // No two corners of a street have aged alike: warmer, colder, paler over many steps,
    // and hands, feet and rain leave some places smoother than others.
    float age=.7*noise(vPos.xz*.09+vPos.y*.09+11.)+.3*noise(vPos.xz*.31+5.),worn=.5+.5*(noise(uv*1.3+vec2(23.,4.))-.5+broad-.5);
    albedo*=mix(vec3(.80,.86,.95),vec3(1.16,1.07,.96),smoothstep(.3,.7,age));
    rough=clamp(rough+(worn-.55)*.34,.05,1.);
  }
  // Nothing here has been washed for years.
  float plain=dot(albedo,vec3(.3,.58,.12));
  if(vKind!=GLOW&&vKind!=BLOOD)albedo=mix(vec3(plain),albedo,figure?.84:.76)*(figure?1.:.86);
  if(tall!=0.)n=carve(n,tall/fine);
  if(bump>0.)n=normalize(n+(vec3(noise(uv*8.+2.),noise(uv*8.+31.),noise(uv*8.+57.))-.5)*bump*2.);
  // Standing water after rain: dark, flat and glossy.
  if(ground>0. && wet>0. && (vKind==0||vKind==STONE||vKind==ASPHALT||vKind==BRICK||vKind==PAINT)){
    float level=fbm(vPos.xz*.17+3.)*.75+.25*noise(vPos.xz*.9);
    float damp=smoothstep(.40,.60,level)*wet,pool=smoothstep(.565,.60,level)*wet;
    // Moving crests break the reflection only in exposed patches of water.
    vec2 ripple=vec2(0.);
    if(pool>.05 && weatherTime>=0. && !snowCover && !sheltered(vPos)){
      vec2 cell=vPos.xz*.72;
      float seed=hash(floor(cell));
      float cycle=weatherTime*1.34+seed*37.;
      vec2 start=vec2(hash(vec2(seed,floor(cycle))),hash(vec2(floor(cycle),seed)));
      vec2 wave=fract(cell)-(.26+.48*start);
      float age=fract(cycle);
      float rim=abs(length(wave)-(.03+.20*age));
      float crest=(1.-smoothstep(.004,.024,rim))*smoothstep(0.,.13,age)*(1.-age)*pool;
      glow+=skyColor*crest*(.25+9.*dot(wave,vec2(.6,.8))*dot(wave,vec2(.6,.8)));
      ripple=wave*crest*2.;
    }
    albedo*=1.-.42*damp;
    rough=mix(rough,.34,damp*.7);
    rough=mix(rough,.045,pool);
    vec2 r=vPos.xz*3.;
    n=normalize(mix(n,vec3((noise(r+time)-.5)*.04,1.,(noise(r-time+7.)-.5)*.04),max(pool,damp*.6))+vec3(ripple.x,0.,ripple.y));
  }
  // Only static scenery receives snow. Scorch decals land over it later.
  if(snowCover && vKind!=WATER && vKind!=GLOW && flat_.y>.56 && !sheltered(vPos)){
    float drift=noise(vPos.xz*.49)+.36*noise(vPos.xz*4.);
    float dusting=smoothstep(.56,.94,flat_.y)*smoothstep(.25,.87,drift);
    albedo=mix(albedo,vec3(.77,.85,.94),dusting*.84);
    rough=mix(rough,.91,dusting);
    metal*=1.-dusting;
    coat*=1.-dusting;
  }
  float mirror=ground*wet*(1.-smoothstep(.04,.2,rough));
  float gleam=vKind==WATER?.85*step(.8,axis.y)*max(calm,0.):ground*wet*max(mirror*.95,.42*smoothstep(.72,.3,rough));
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
  vec3 f0=mix(vec3(.04+.055*mirror+.03*coat),albedo,metal);
  vec3 diffuse=albedo*(1.-metal);
  float nv=clamp(dot(n,EYE),0.,1.);
  // Relief finer than a pixel spreads a highlight instead of making it glitter.
  vec3 jx=dFdx(n),jy=dFdy(n);
  rough=sqrt(sqrt(min(rough*rough*rough*rough+min(.35*(dot(jx,jx)+dot(jy,jy)),.12),1.)));
  float lit=sunlight(vPos,n,flat_)*shade;
  // A figure shades itself in coarse steps where the light only grazes it. Fade before that.
  if(figure)lit*=smoothstep(.0,.38,dot(n,sunDir));
  vec3 c=sunColor*1.2*lit*(diffuse*max(dot(n,sunDir),0.)/PI+specular(sunDir,n,rough,f0));
  vec3 under=sunColor*diffuse*(1.-vFx.y);
  if(vKind==SKIN||vKind==WET){
    // Light that went in comes out redder around the edge of a shadow, and straight
    // through ears, noses and fingers.
    float edge=dot(n,sunDir),wrapped=smoothstep(-.5,.1,edge)*smoothstep(.8,.1,edge);
    c+=under*vec3(.24,.06,.03)*wrapped*(.35+.65*lit);
    c+=under*vec3(.55,.10,.045)*through(vPos,n,11./bias)*smoothstep(.15,-.5,edge);
  }else if(vKind==LEAF||vKind==CAPE||vKind==CLOTH&&figure){
    // Leaves and thin cloth light up when the sun stands behind them.
    float behind=smoothstep(.25,-.5,dot(n,sunDir));
    if(behind>0.)c+=under*(vKind==LEAF?vec3(.42,.50,.12):vec3(.16))*behind*through(vPos,n,vKind==LEAF?2.2:9.);
  }
  if(vKind==LEAF||vKind==GRASS)c+=sunColor*diffuse*albedo.g*sheen*max(0.,dot(-n,sunDir)*.5+.35)*.5;
  vec3 around_=sky(n,MATT)*.84;
  float view=1.;
  if(bounced>0.){
    // Ask a step in front of the surface, or the inside of the wall would have a say.
    vec3 at=(vPos+flat_*1.2-bounceFrom)/bounceSpan;
    vec4 b=texture(bounceLight,at);
    view=mix(1.,smoothstep(-.05,.85,b.a),bounced);
    around_*=.22+.78*view;
    around_+=b.rgb*max(1.+2.*dot(n,texture(bounceLean,at).xyz),.12)*1.5*bounced;
  }
  c+=diffuse*around_*open;
  vec3 env=sky(reflect(-EYE,n),rough*4.);
  vec4 e=rough*vec4(-1.,-.0275,-.572,.022)+vec4(1.,.0425,1.04,-.04);
  float g=min(e.x*e.x,exp2(-9.28*nv))*e.x+e.y;
  vec2 ab=vec2(-1.04,1.04)*g+e.zw;
  c+=env*(f0*ab.x+ab.y)*open*(.3+.7*view);
#ifdef MIRROR
  int shining=min(lightCount,10);
#else
  int shining=lightCount;
#endif
  for(int i=0;i<shining;i++){
    vec3 l=lightAt[i].xyz-vPos;
    float d2=dot(l,l),r=lightAt[i].w;
    if(d2>r*r)continue;
    float fall=1.-d2*d2/(r*r*r*r);
    float d=sqrt(d2+1e-4);
    l/=d;
    vec3 power=lightColor[i]*fall*fall/(d2+1.);
#ifdef LAMPS
    power*=lamplight(i,vPos,flat_,l,d);
#endif
    c+=power*(diffuse*max(dot(n,l)*.85+.15,0.)/PI+specular(l,n,max(rough,.12),f0));
  }
#ifndef MIRROR
  if(gleam>.03&&mirrored>0.){
    // The upside down picture lies exactly under its reflection. Ripples push it around,
    // and damp tar draws it out towards the eye.
    vec2 size=2./cam.zw,at=vec2(dot(vPos.xz-cam.xy,vec2(.8,.6)),-dot(vPos.xz-cam.xy,vec2(-.6,.8))*.755)/size+.5;
    float dull=smoothstep(.06,.4,rough);
    vec2 push=(n.xz-flat_.xz)*mat2(RIGHT.x,RIGHT.z,-.6*.755,.8*.755);
    at+=push*1.5*cam.zw*.5;
    float jump=.42*dull*cam.w*.5;
    vec4 seen=vec4(0.);
    for(int i=-1;i<=1;i++)seen+=textureLod(reflected,at+vec2(0.,float(i)*1.6*jump),dull*3.6)*(2.-abs(float(i)));
    seen*=.25;
    float k=mix(.16,.58,gleam*gleam);
    c=c*(1.-k*.85*seen.a)+min(seen.rgb,vec3(12.))*k;
  }
#endif
  // A cool edge separates fighters from the ground at any hour.
  if(vFx.z>0.)c+=vFx.z*pow(1.-nv,2.8)*(skyColor*2.6+sunColor*.15)*(.35+.65*max(n.y,0.));
  c+=glow;
  if(zone.x>0.){
    vec2 edge=abs(vPos.xz)-zone;
    float dist=max(edge.x,edge.y);
    if(dist>0.)c=mix(c,vec3(dot(c,vec3(.3,.5,.2)))*vec3(1.5,.16,.2)+vec3(.12,.0,.01),.62);
    float beam=exp(-abs(dist)*5.)+.7*step(abs(dist),.1);
    c+=vec3(.12,1.9,1.3)*beam*(.75+.25*sin((vPos.x+vPos.z)*2.-time*5.));
  }
  outColor=vec4(clamp(c,0.,80.),alpha);
}
void main(){
#ifdef MIRROR
  // Level ground is the mirror itself, and what lies under it is not in the picture. Some
  // drivers finish the shader even after a discard, so do not start it at all.
  if(vPos.y<.1){outColor=vec4(0.);discard;}
  else paint();
#else
  paint();
#endif
}
