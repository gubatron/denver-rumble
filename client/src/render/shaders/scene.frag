in vec3 vPos,vTint,vNormal,vLocal;
in vec4 vFx; // hurt flash, darkness, rim light, transparency
in vec3 vCut;
flat in int vKind;
uniform vec2 zone;
uniform float cutaway,wet,night;
uniform mat4 sunView;
uniform highp sampler2DShadow shadowMap;
uniform float shadowTexel,bias,gloss;
uniform int ringCount;
uniform vec4 rings[24]; // x, z, radius, strength
out vec4 outColor;
// Surface kinds. Mesh::tri and build.rs use the same numbers.
const int PAINT=1,GLOW=2,POLYMER=3,CLOTH=4,METAL=5,VISOR=6,WOOD=7,LEAF=8,STONE=9,BRICK=10,
          GRASS=11,ROCK=12,ASPHALT=13,WINDOW=14,BLOOD=15,WATER=16,SKIN=17,HAIR=18,EYEBALL=19,WET=20,CAPE=21,GLOSS=22,LACQUER=23;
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
// Overlapping leaves: how light the top one is, how high it lies, and which way it leans.
vec4 leaves(vec2 p){
  vec2 i=floor(p),f=fract(p);
  vec4 top=vec4(0.);
  float best=-1.;
  for(int x=-1;x<=1;x++)for(int y=-1;y<=1;y++){
    vec2 g=vec2(x,y);
    float a=hash(i+g),b=hash(i+g+37.),c=hash(i+g+91.);
    vec2 q=f-g-vec2(a,b),d=vec2(cos(c*6.3),sin(c*6.3));
    q=vec2(dot(q,d),dot(q,vec2(-d.y,d.x)));
    float in_leaf=1.-length(q*vec2(1.25,2.5));
    if(in_leaf>0.&&c>best){
      best=c;
      top=vec4(.35+.65*a,.35+.65*c,d*(b-.5)+vec2(-d.y,d.x)*sign(q.y)*.35);
    }
  }
  return top;
}
void main(){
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
  vec3 axis=abs(n);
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
  if(scenery||vKind==WOOD){grain=SOFT(noise(uv*17.),17);broad=fbm(uv*.55);}
  if(vKind==0||vKind==STONE){
    albedo*=(.66+.54*broad)*(.88+.2*grain);
    albedo*=.93+.12*SOFT(hash(floor(uv*24.)),24);
    // Dirt gathers low on walls and in broad stains on the ground.
    if(axis.y<.5)albedo*=mix(.62,1.,smoothstep(0.,1.1,vPos.y+broad*.6-.2));
    float pits=SOFT(noise(uv*6.5),6.5),chips=SOFT(noise(uv*23.),23);
    tall=.030*pits+.010*chips+.05*broad;
    // Hairline cracks wander over the oldest parts only.
    float vein=abs(noise(uv*.55+.5*noise(uv*2.3))-.5);
    float thin=max(.011,px*.55);
    float split=smoothstep(.0,thin,vein+.012*pits);
    float old=smoothstep(.55,.68,fbm(uv*.17+17.));
    tall-=.03*(1.-split)*old;
    albedo*=mix(1.,mix(.5,1.,split),old);
    if(ground>0.){
      // Trodden concrete: water stains, old gum, and grit that never got swept.
      float stain=.6*noise(uv*.4+31.)+.4*noise(uv*1.1+7.);
      albedo*=mix(.6,1.1,smoothstep(.3,.66,stain));
      vec2 spot=uv*1.7,cell=floor(spot);
      float gum=length(fract(spot)-.25-.5*vec2(hash(cell),hash(cell+7.)))-.05*hash(cell+3.);
      albedo*=mix(.6,1.,max(smoothstep(.0,.03,gum),step(hash(cell+13.),.72)));
      // Bright paint wears through where people and tires go.
      float light=smoothstep(.36,.5,dot(vTint,vec3(.3,.6,.1)))*step(max(vTint.r,vTint.g)-vTint.b,.22);
      if(light>0.){
        float rub=fbm(uv*1.9+5.)*.7+.3*SOFT(noise(uv*13.),13);
        albedo=mix(albedo,vec3(.05,.052,.058),light*smoothstep(.54,.7,rub)*.42);
      }
    }else if(axis.y<.5){
      // Rain draws soot down the walls.
      float streak=noise(vec2(uv.x*5.,uv.y*.45))*.6+noise(vec2(uv.x*17.,uv.y*.8))*.4;
      albedo*=mix(1.,.45,smoothstep(.48,.8,streak));
    }
    rough=.58+.3*grain;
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
      albedo*=.88+.17*wear;
      rough=.27+.2*wear;
      // Enamel over die-cast metal. Paint chips off where the casting turns.
      turn=length(fwidth(n))/(length(fwidth(vPos))+1e-4);
      float chip=smoothstep(5.,13.,turn*(.35+1.1*noise(o.xz*26.+o.y*19.)));
      albedo=mix(albedo,vec3(.50,.49,.47),chip*.85);
      metal=.25+.75*chip;rough=mix(rough,.3,chip);
      // Dents, scratches and soot in the corners.
      float dent=noise(o.xz*13.+o.y*11.),scar=smoothstep(.49,.5,noise(vec2(o.x*7.+o.y*40.,o.z*34.)));
      tall=.012*dent-.004*scar;
      albedo*=.55+.6*dent;
      metal=max(metal,.55);rough=mix(rough,.36+.25*dent,.6);
    }
  }else if(vKind==LACQUER){
    coat=1.;
  }else if(vKind==GLOW){
    glow=albedo*GLOW_LEVEL;rough=.35;
  }else if(vKind==POLYMER){
    rough=.46;bump=.03;
  }else if(vKind==CLOTH){
    // Boiled leather and coarse cloth: creased, stained, a little greasy.
    float lump=noise(o.xz*11.+o.y*9.);
    float crease=abs(noise(o.xz*6.+o.y*vec2(3.1,-2.3)+.8*lump)-.5);
    float fold=smoothstep(.0,.13,crease);
    float weave=sin((o.x+o.z)*140.)*sin(o.y*140.)*(1.-smoothstep(.25,.9,140.*(fwidth(o.x+o.z)+fwidth(o.y))));
    tall=.016*fold+.008*lump+.0012*weave;
    albedo*=(.52+.6*lump)*mix(.45,1.,fold);
    rough=.5+.3*lump;sheen=.2;
  }else if(vKind==METAL){
    float brushed=noise(vec2(o.x+o.z,o.y)*vec2(6.,90.));
    float pit=noise(o.xz*31.+o.y*27.),rust=smoothstep(.52,.8,noise(o.xz*6.+o.y*8.)*.7+pit*.3);
    tall=.007*pit;
    albedo=mix(albedo*(.7+.4*brushed),vec3(.13,.055,.025),rust*.6);
    rough=mix(.24+.22*brushed,.75,rust);metal=1.-.7*rust;
  }else if(vKind==VISOR){
    rough=.06;metal=.0;albedo*=.6;
  }else if(vKind==WOOD){
    float ring=noise(uv*vec2(3.,34.)+broad*3.);
    albedo*=.38+.7*ring;rough=.5+.25*ring;tall=.02*ring+.015*grain;
  }else if(vKind==LEAF){
    // Leaves over dark gaps, in clumps. Far away they melt into one tone.
    vec4 l=leaves(uv*10.5);
    float clump=noise(uv*1.6+3.),near=SEEN(8.);
    float edge=dot(n,EYE);
    // The outline is made of leaves too, not of a ball.
    if(edge<.42&&l.y<(.42-edge)*2.1*near)discard;
    float tone=mix(.5,l.x*smoothstep(.0,.5,l.y),near);
    albedo*=(.34+1.*tone)*(.55+.85*clump);
    albedo=mix(albedo,albedo*vec3(1.35,1.1,.55),smoothstep(.5,.9,l.x*clump*1.6)*.5);
    vec3 side=normalize(cross(n,vec3(.31,.2,.93))),over=cross(n,side);
    n=normalize(n+(side*l.z+over*l.w)*1.1*near+(clump-.5)*side*.5);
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
      tall=.045*(1.-joint)*(1.-smoothstep(.5,1.1,w*4.))+.02*id;
    }
    albedo*=.55+.6*broad;rough=.78;tall+=.018*grain;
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
    tall=.16*pit+.05*strata*step(axis.y,.7)+.03*noise(uv*9.);
    rough=.8;
  }else if(vKind==ASPHALT){
    // Stones in tar, tire tracks polished dark, sealed cracks and squares of newer tar.
    float chip=SOFT(hash(floor(uv*34.)),34);
    albedo*=(.6+.55*broad)*(.72+.5*chip*(.5+grain));
    float crack=abs(noise(uv*.42+.35*noise(uv*2.6))-.5);
    float worn=smoothstep(.5,.66,fbm(uv*.13+21.));
    float seam=1.-smoothstep(.012,max(.03,px*.8),crack);
    albedo*=mix(1.,.42,seam*worn);
    vec2 lot=floor(uv*vec2(.19,.27)+.31*floor(uv.yx*.21));
    float patchy=step(.83,hash(lot+5.));
    albedo*=1.-.3*patchy;
    tall=.012*chip*grain+.05*broad+.012*seam*worn;
    rough=mix(.76,.5,max(seam*worn,patchy*.35));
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
    // Vinyl-toy skin: soft, a little oily, with pores that only show up close.
    float pore=noise(o.xz*95.+o.y*83.);
    albedo*=.95+.07*pore+.05*noise(o.xz*9.+o.y*11.);
    n=normalize(n+(vec3(pore,noise(o.zy*95.),noise(o.xy*97.))-.5)*.05);
    // Dirt and old scars.
    float dirt=fbm(o.xz*5.+o.y*6.);
    albedo*=mix(.55,1.05,smoothstep(.3,.62,dirt));
    rough=.4+.2*pore;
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
    float worn=noise(o.xz*9.+o.y*7.);
    albedo*=.6+.45*worn-.1*scuff;tall=.006*worn;
    rough=.34+.3*scuff+.15*worn;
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
  // Nothing here has been washed for years.
  float plain=dot(albedo,vec3(.3,.58,.12));
  if(vKind!=GLOW&&vKind!=BLOOD)albedo=mix(vec3(plain),albedo,figure?.88:.74)*(figure?1.:.86);
  if(tall!=0.)n=carve(n,tall/fine);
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
  float gleam=ground*wet*max(mirror*.95,.42*smoothstep(.72,.3,rough));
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
  if(vFx.z>0.)c+=vFx.z*pow(1.-nv,2.8)*(skyColor*2.6+sunColor*.15)*(.35+.65*max(n.y,0.));
  c+=glow;
  if(zone.x>0.){
    vec2 edge=abs(vPos.xz)-zone;
    float dist=max(edge.x,edge.y);
    if(dist>0.)c=mix(c,vec3(dot(c,vec3(.3,.5,.2)))*vec3(1.5,.16,.2)+vec3(.12,.0,.01),.62);
    float beam=exp(-abs(dist)*5.)+.7*step(abs(dist),.1);
    c+=vec3(.12,1.9,1.3)*beam*(.75+.25*sin((vPos.x+vPos.z)*2.-time*5.));
  }
  // The scenery leaves a note in alpha: how much of a mirror it is. See wet.frag.
  if(gloss>0.)alpha=1.-(vKind==WATER?.8*step(.8,axis.y)*max(calm,0.):gleam);
  outColor=vec4(clamp(c,0.,80.),alpha);
}
