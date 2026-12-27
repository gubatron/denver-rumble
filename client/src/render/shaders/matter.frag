// Paints the materials once, when the game starts: one seamless square of each, four units
// wide. Scene.frag lays them over everything. Heights are in units of the world.
in vec2 uv;
uniform int layer;
layout(location=0) out vec4 tone; // color to multiply with, halved, and roughness
layout(location=1) out vec4 form; // slope, height and how open to the sky
const float SIDE=4.;
float H(vec2 p){vec3 q=fract(vec3(p.xyx)*.1031);q+=dot(q,q.yzx+33.33);return fract((q.x+q.y)*q.z);}
// Every pattern repeats after n cells, so that the square has no seams.
float gn(vec2 p,float n,float seed){
  vec2 i=floor(p),f=fract(p),u=f*f*f*(f*(f*6.-15.)+10.);
  float v[4];
  for(int k=0;k<4;k++){
    vec2 o=vec2(k&1,k>>1);
    float a=H(mod(i+o,n)+seed)*6.2831853;
    v[k]=dot(vec2(cos(a),sin(a)),f-o);
  }
  return mix(mix(v[0],v[1],u.x),mix(v[2],v[3],u.x),u.y)*1.5;
}
float fb(vec2 p,float n,int octaves,float seed){
  float s=0.,a=.5;
  for(int i=0;i<octaves;i++){s+=a*gn(p*n,n,seed+float(i)*17.);n*=2.;a*=.5;}
  return s;
}
// Nearest and second nearest point, then a number of its own for the nearest cell.
vec3 cells(vec2 p,float n,float seed){
  p*=n;
  vec2 i=floor(p),f=fract(p);
  vec3 r=vec3(9.,9.,0.);
  for(int x=-1;x<=1;x++)for(int y=-1;y<=1;y++){
    vec2 g=vec2(x,y),c=mod(i+g,n)+seed;
    float d=length(g+vec2(H(c),H(c+71.))*.86+.07-f);
    if(d<r.x)r=vec3(d,r.x,H(c+29.));else r.y=min(r.y,d);
  }
  return r;
}
float crack(vec2 p,float n,float seed,float width){
  p+=.03*vec2(fb(p,8.,4,seed+3.),fb(p,8.,4,seed+9.));
  vec3 c=cells(p,n,seed);
  return 1.-smoothstep(0.,width*n,(c.y-c.x)*.5);
}
struct Matter{float h;vec3 c;float r;};
Matter concrete(vec2 p){
  float cloud=fb(p,3.,5,1.),grit=fb(p,48.,3,5.);
  vec3 s=cells(p,86.,40.),hole=cells(p,30.,12.);
  float sand=smoothstep(.5,.1,s.x);
  float pit=smoothstep(.02+.5*max(hole.z-.8,0.),.0,hole.x+.05*fb(p,60.,2,3.))*step(.8,hole.z);
  float old=smoothstep(.02,.24,fb(p,2.,3,77.));
  float split=crack(p,3.,60.,.0032)*old;
  float spall=smoothstep(.17,.3,fb(p,5.,5,33.));
  Matter m;
  m.h=.012*cloud+.007*grit+.004*sand-.016*pit-.02*split-.010*spall;
  float k=1.02+.34*cloud+.2*grit;
  m.c=vec3(k)*mix(vec3(1.),vec3(.8+.5*s.z)*mix(vec3(1.05,1.,.92),vec3(.94,1.,1.06),s.z),.25*sand);
  m.c*=1.-.45*pit;
  m.c*=1.-.62*split;
  m.c*=mix(vec3(1.),vec3(.80,.77,.72),spall*.7);
  m.r=.74+.14*grit+.1*spall-.1*cloud;
  return m;
}
Matter asphalt(vec2 p){
  // Crushed stone of three sizes, sunk in tar to different depths.
  float worn=smoothstep(-.12,.2,fb(p,3.,4,2.));
  vec3 a=cells(p,58.,7.),b=cells(p+.013,104.,19.),d=cells(p,170.,31.);
  float big=smoothstep(.52,.18,a.x)*step(.35,a.z),mid=smoothstep(.5,.2,b.x)*step(.3,b.z),fine=smoothstep(.5,.2,d.x);
  float net=crack(p,9.,90.,.0026)*smoothstep(.06,.22,fb(p,2.,3,44.));
  float split=crack(p,2.,63.,.0042);
  split=max(split,net);
  float sealed=0.;
  Matter m;
  float stone=max(big,mid*.8);
  m.h=.0085*big*(.5+.5*worn)+.006*mid+.003*fine+.010*fb(p,4.,4,55.)-.03*split;
  float id=big>mid*.8?a.z:b.z;
  vec3 rock=mix(vec3(1.25,1.2,1.12),mix(vec3(.75,.78,.85),vec3(1.75,1.62,1.42),smoothstep(.75,1.,id)),step(.55,id));
  m.c=mix(vec3(.72,.73,.76),rock,stone*(.35+.5*worn));
  m.c*=.92+.25*fine*worn+.5*fb(p,3.,5,8.);
  m.c*=1.-.72*split;
  m.r=mix(.66,.9,worn)-.18*stone*(1.-worn);
  return m;
}
Matter rock(vec2 p){
  // Broken faces at several sizes, layered beds and grit in the hollows.
  vec2 w=p+.05*vec2(fb(p,4.,5,1.),fb(p,4.,5,6.));
  vec3 a=cells(w,5.,3.),b=cells(w,13.,8.),c=cells(w*1.,34.,15.);
  float face=(a.z-.5)*.7+.6*a.x,chip=(b.z-.5)*.7+.7*b.x,small=(c.z-.5)*.6+.6*c.x;
  float ridge=1.-abs(fb(p,6.,6,20.))*3.2;
  float beds=fb(vec2(p.x+.02*fb(p,6.,3,9.),p.y*6.),6.,3,29.);
  float split=crack(w,3.,50.,.005)*smoothstep(-.05,.2,fb(p,3.,4,39.))+.5*crack(w,11.,58.,.0025)*smoothstep(.05,.25,fb(p,4.,4,93.));
  Matter m;
  m.h=.05*face+.030*chip+.013*small+.03*ridge+.07*beds+.014*fb(p,40.,3,2.)-.06*split;
  float k=.98+.3*(a.z-.5)+.3*(b.z-.5)+.28*fb(p,24.,4,71.)+.3*beds;
  m.c=vec3(k)*mix(vec3(1.),mix(vec3(1.08,.98,.88),vec3(.9,.97,1.08),b.z),.6);
  m.c*=1.-.6*split;
  // Lichen and mineral stains.
  m.c=mix(m.c,m.c*vec3(1.18,1.2,1.06)+.1,smoothstep(.16,.3,fb(p,7.,5,81.))*.5);
  m.r=.86-.12*ridge*.5+.08*small;
  return m;
}
Matter brick(vec2 p){
  // Seven bricks wide, sixteen courses high.
  vec2 b=p*vec2(7.,16.);
  b+=.03*vec2(fb(p,14.,3,2.),fb(p,14.,3,4.));
  float row=floor(b.y);
  b.x+=.5*mod(row,2.);
  vec2 id=vec2(mod(floor(b.x),7.),mod(row,16.)),f=(fract(b)-.5)*vec2(SIDE/7.,SIDE/16.);
  float own=H(id+3.),tilt=H(id+40.)-.5;
  vec2 half_=vec2(SIDE/14.,SIDE/32.)-.017;
  float worn=.012*fb(p,30.,4,6.)+.02*max(0.,fb(p,9.,3,61.)-.1);
  vec2 q=abs(f)-half_+.018+worn;
  float edge=length(max(q,0.))+min(max(q.x,q.y),0.)-.018;
  float body=smoothstep(.007,-.007,edge);
  float grit=fb(p,60.,3,9.),holes=smoothstep(.2,.05,cells(p,70.,5.).x)*step(.7,H(floor(p*70.)));
  Matter m;
  m.h=mix(-.034+.008*grit,.004*tilt+.02*tilt*f.x*4.+.006*grit-.012*holes+.006*fb(p,20.,3,4.),body);
  vec3 fired=mix(vec3(.62,.6,.66),vec3(1.32,1.12,.98),own);
  if(H(id+90.)>.9)fired*=vec3(.55,.55,.62);
  m.c=mix(vec3(1.12,1.18,1.16)*(.75+.4*grit),fired*(1.+.45*grit+.4*fb(p,12.,4,30.))*(1.-.4*holes),body);
  // Lime washed out of the joints.
  m.c=mix(m.c,vec3(1.5,1.5,1.45),smoothstep(.12,.34,fb(p,4.,5,25.))*.22);
  m.r=mix(.93,.74+.15*grit,body);
  return m;
}
Matter grass(vec2 p){
  // Blade over blade, each with its own lean, length and shade of green.
  const float N=30.;
  float top=-.2,shade=.35;
  vec3 color=vec3(.30,.27,.2)*(1.+.8*fb(p,40.,3,3.));
  for(int l=0;l<7;l++){
    float fl=float(l);
    vec2 q=p*N+vec2(.37,.71)*fl,i=floor(q),f=fract(q);
    for(int x=-2;x<=2;x++)for(int y=-2;y<=2;y++){
      vec2 g=vec2(x,y),c=mod(i+g,N)+fl*31.;
      float a=H(c)*6.2831853,len=.8+1.1*H(c+5.),dry=H(c+11.);
      vec2 r=f-g-vec2(H(c+17.),H(c+23.)),d=vec2(cos(a),sin(a));
      float t=dot(r,d)/len;
      if(t<0.||t>1.)continue;
      float bend=(H(c+37.)-.5)*.7*t*t*len,s=dot(r,vec2(-d.y,d.x))-bend,w=.095*(1.-t*t)+.008;
      if(abs(s)>w)continue;
      float h=.1*fl+.62*sin(min(t*1.9,1.57))-.3*t*t+.18*(1.-abs(s)/w);
      if(h>top){
        top=h;
        vec3 green=mix(vec3(.62,.82,.5),vec3(1.3,1.42,.95),H(c+3.)*.6+.4*t);
        if(dry>.86)green=mix(vec3(1.7,1.35,.75),vec3(1.2,1.,.62),t);
        color=green*(.72+.4*abs(s)/w*step(0.,s)+.25*t);
      }
    }
  }
  Matter m;
  float open=smoothstep(-.1,1.1,top);
  m.h=.05*top;
  m.c=color*mix(.32,1.28,open)*(1.+.45*fb(p,3.,4,60.));
  m.r=.72;
  return m;
}
Matter wood(vec2 p){
  // The grain runs along x, around a few knots.
  vec2 q=p;
  float pull=0.;
  for(int i=0;i<5;i++){
    vec2 k=vec2(H(vec2(i,3.)),H(vec2(i,8.))),d=fract(p-k+.5)-.5;
    float near=exp(-dot(d*vec2(9.,26.),d*vec2(9.,26.)));
    q.y+=.012*sign(d.y)*near;pull=max(pull,exp(-dot(d*vec2(34.,60.),d*vec2(34.,60.))));
  }
  q.y+=.006*fb(p,3.,3,4.);
  float ring=fb(vec2(q.x,q.y*8.),6.,3,2.),fibre=gn(vec2(q.x*12.,q.y*220.),12.*220.,9.)*.6+gn(vec2(q.x*30.,q.y*420.),30.*420.,21.)*.4;
  // Those two only repeat along x. Fade them across the seam.
  float bands=sin((q.y*18.+1.2*ring)*6.2831853);
  float check=smoothstep(.5,.62,gn(vec2(q.x*5.,q.y*64.),320.,33.));
  Matter m;
  m.h=.006*fibre+.006*bands-.02*check-.006*pull;
  m.c=mix(vec3(.78,.72,.66),vec3(1.22,1.2,1.16),.5+.5*bands*.7+.3*fibre)*(1.+.5*ring);
  m.c*=1.-.65*check;m.c*=mix(vec3(1.),vec3(.35,.28,.24),pull);
  // Gray where rain and boots get at it.
  float gray=smoothstep(0.,.3,fb(p,3.,5,41.));
  m.c=mix(m.c,vec3(dot(m.c,vec3(.33)))*vec3(1.02,1.05,1.1),gray*.55);
  m.r=.68+.12*fibre+.12*gray;
  return m;
}
Matter cloth(vec2 p){
  // Twill, and the creases that wearing it leaves.
  const float N=64.;
  vec2 q=p*N,i=floor(q),f=fract(q)-.5;
  float over=step(mod(i.x+i.y,4.),1.5);
  float yarn=over>.5?1.-abs(f.y)*2.:1.-abs(f.x)*2.;
  yarn=sqrt(max(yarn,0.))*(.8+.2*cos((over>.5?f.x:f.y)*3.));
  float fold=1.-abs(fb(p+.04*vec2(fb(p,4.,3,8.),fb(p,4.,3,5.)),5.,3,13.))*4.;
  float rumple=fb(p,4.,4,50.),fuzz=fb(p,90.,2,3.);
  Matter m;
  m.h=.022*yarn+.10*max(fold,0.)+.10*rumple+.006*fuzz;
  float dirt=smoothstep(.02,.34,fb(p,3.,5,70.));
  m.c=vec3(.62+.5*yarn)*(1.+.2*fuzz)*(.86+.22*max(fold,0.))*(.92+.16*H(vec2(over>.5?i.y:i.x,over)));
  m.c=mix(m.c,m.c*vec3(.62,.54,.44),dirt*.6);
  m.r=.86-.08*yarn;
  return m;
}
Matter leather(vec2 p){
  vec2 w=p+.012*vec2(fb(p,12.,3,1.),fb(p,12.,3,2.));
  vec3 a=cells(w,34.,4.),b=cells(w,78.,9.);
  float grain=smoothstep(0.,.35,a.y-a.x)*.7+smoothstep(0.,.4,b.y-b.x)*.3;
  float crease=smoothstep(.09,.0,abs(fb(w,6.,4,30.))),scuff=smoothstep(.12,.32,fb(vec2(p.x,p.y),14.,5,66.));
  Matter m;
  m.h=.022*grain-.05*crease+.05*fb(p,4.,3,18.);
  m.c=vec3(.70+.42*grain)*(1.-.35*crease);
  m.c=mix(m.c,m.c*1.35+.12,scuff*.5);
  m.r=.52-.12*grain+.3*scuff+.15*crease;
  return m;
}
Matter metal(vec2 p){
  float scratch=0.;
  for(int i=0;i<34;i++){
    float fi=float(i);
    vec2 a=vec2(H(vec2(fi,1.)),H(vec2(fi,2.))),d=fract(p-a+.5)-.5;
    float t=H(vec2(fi,3.))*6.2831853,len=.03+.13*H(vec2(fi,4.));
    vec2 e=vec2(cos(t),sin(t));
    float x=dot(d,e),y=dot(d,vec2(-e.y,e.x))+.4*x*x*(H(vec2(fi,6.))-.5);
    scratch=max(scratch,smoothstep(.0016,.0004,abs(y))*smoothstep(len,len*.4,abs(x))*(.4+.6*H(vec2(fi,5.))));
  }
  float brushed=gn(p*vec2(8.,256.),2048.,2.),pit=smoothstep(.22,.05,cells(p,52.,6.).x)*step(.55,H(floor(p*52.)));
  float flake=fb(p,9.,6,12.),rust=smoothstep(.2,.34,flake+.35*fb(p,3.,3,90.));
  float scale=fb(p,44.,4,17.);
  Matter m;
  m.h=.05*fb(p,3.,3,7.)-.014*scratch-.014*pit+rust*(.016*scale+.008);
  m.c=vec3(.96+.16*brushed+.25*fb(p,5.,4,3.))+scratch*.45-pit*.3;
  // Rust is the only part that keeps its own color. Scene.frag finds it by roughness.
  m.c=mix(m.c,vec3(.62,.31,.15)*(1.+.9*scale),rust);
  m.r=mix(.30+.10*brushed+.12*flake-.05*scratch,.92,rust);
  return m;
}
Matter dirt(vec2 p){
  // Packed earth with grit, pebbles half buried, and dried crust.
  float soil=fb(p,5.,6,1.),grit=fb(p,70.,3,4.);
  vec3 a=cells(p,22.,2.),b=cells(p,52.,13.),c=cells(p,110.,26.);
  float bumpy=.16*fb(p,46.,2,9.);
  float big=smoothstep(.40,.0,a.x/(.35+.65*a.z)+bumpy)*step(.86,a.z),mid=smoothstep(.42,.08,b.x+bumpy)*step(.76,b.z),small=smoothstep(.42,.1,c.x)*step(.45,c.z);
  float crust=crack(p,13.,31.,.0022)*smoothstep(.02,.2,fb(p,3.,3,52.));
  Matter m;
  m.h=.05*soil+.010*grit+.05*sqrt(big)+.022*sqrt(mid)+.008*small-.018*crust;
  m.c=vec3(1.+.75*soil+.35*grit);
  float stone=max(big,max(mid,small*.6));
  vec3 pebble=mix(vec3(.72,.74,.8),vec3(1.5,1.38,1.25),fract(a.z*7.+b.z*5.+c.z*3.));
  m.c=mix(m.c,pebble,smoothstep(.05,.3,stone)*.75);
  m.c*=1.-.5*crust;
  // Shade gathers around the stones.
  m.c*=1.-.35*(1.-smoothstep(.0,.2,stone))*max(smoothstep(.62,.36,a.x)*step(.86,a.z),smoothstep(.62,.4,b.x)*step(.76,b.z)*.7);
  m.r=.9-.14*stone;
  return m;
}
Matter at(vec2 p){
  if(layer==0)return concrete(p);
  if(layer==1)return asphalt(p);
  if(layer==2)return rock(p);
  if(layer==3)return brick(p);
  if(layer==4)return grass(p);
  if(layer==5)return wood(p);
  if(layer==6)return cloth(p);
  if(layer==7)return leather(p);
  if(layer==8)return metal(p);
  return dirt(p);
}
void main(){
  const float E=1./512.;
  Matter m=at(uv);
  float x=at(uv+vec2(E,0.)).h,y=at(uv+vec2(0.,E)).h;
  vec2 slope=(vec2(x,y)-m.h)/(E*SIDE);
  // Low ground sees less of the sky.
  float around=0.;
  for(int i=0;i<8;i++){
    float a=float(i)*.7853982+.3,r=(i&1)==0?.006:.014;
    around+=at(uv+r*vec2(cos(a),sin(a))).h*.125;
  }
  float open=clamp(1.-max(around-m.h,0.)*34.,.25,1.);
  tone=vec4(clamp(m.c*.5,0.,1.),clamp(m.r,.04,1.));
  form=vec4(clamp(slope*.4+.5,0.,1.),clamp(m.h*3.5+.5,0.,1.),open);
}
