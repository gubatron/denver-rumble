// One strip per seed. Wrap in camera axes, keeping positions fixed in the world.
uniform bool snowing;
uniform float wet,pixelSize;
out vec2 corner;
flat out vec4 dropTint;
flat out int shape;
flat out float age;
void main(){
  gl_Position=vec4(2.,2.,2.,1.);
  int id=gl_InstanceID;
  float seed=float(id);
  vec2 rnd=vec2(hash(vec2(seed,11.)),hash(vec2(seed,37.)));
  float size=hash(vec2(seed,4.));
  float speed=hash(vec2(seed,73.));
  float t=weatherTime;
  bool hit=!snowing && id%4==0;
  float phase=t*(hit?1.9:snowing?.105+.08*speed:1.35+.6*speed)+size*29.;
  age=fract(phase);
  float y=(1.-age)*10.;
  // Resample at the top so successive drops don't trace a dotted line.
  vec2 field=vec2(52.,48.);
  vec2 q=field*fract(rnd+floor(phase)*vec2(.618034,.414214));
  float wind=crosswind();
  if(!hit){
    q.x+=snowing?age*3.+.63*sin(1.6*t+seed)+.8*sin(t*1.17-1.57):age*(2.4+2.*wind);
    if(snowing)q.y+=.42*sin(t*1.38+seed);
  }
  vec2 forward=vec2(-.6,.8);
  vec2 center=vec2(dot(cam.xy,RIGHT.xz),dot(cam.xy,forward));
  // Leave space at the near edge for flakes above eye level.
  vec2 offset=mod(q-center+field*.5-vec2(0.,4.),field)-field*.5+vec2(0.,4.);
  if(abs(offset.x)*cam.z>1.03 || abs(offset.y*.755-(hit?0.:y*.656))*cam.w>(hit?1.55:1.05))return;
  vec2 xz=cam.xy+offset.x*RIGHT.xz+offset.y*forward;
  float top=roofAt(xz);
  corner=vec2(gl_VertexID&1,gl_VertexID>>1)*2.-1.;
  vec3 delta;
  float alpha;
  float px=min(pixelSize,.09);
  if(hit){
    if(top<-.5)return;
    y=top+.035;
    // Look across the edge for the higher surface feeding a drip.
    float eave=max(roofAt(xz+vec2(.28,0.)),roofAt(xz-vec2(0.,.28)));
    if(eave>top+1.4){
      shape=3;
      y=mix(eave,top+.1,age*age);
      delta=RIGHT*corner.x*max(.028,px)+UP*corner.y*(.04+.17*age);
      alpha=.65;
    }else if(top<.12 && puddleLevel(xz)>.565){
      shape=2;
      delta=vec3(corner.x,0.,corner.y)*(.09+.31*age);
      alpha=.56*(1.-age)*wet;
    }else{
      if(age>.52)return;
      shape=1;
      age/=.52;
      delta=RIGHT*corner.x*.16+UP*(corner.y+1.)*.09;
      alpha=.68*(1.-age*age);
    }
  }else{
    if(y<top+.08)return;
    float layer=smoothstep(0.,9.,y);
    alpha=smoothstep(0.,.09,age)*smoothstep(0.,.25,y-top)*(.48+.52*size);
    if(snowing){
      shape=4;
      delta=(RIGHT*corner.x+UP*corner.y)*max(px*1.25,.034+.056*size+.034*layer);
      alpha*=.91;
    }else{
      shape=0;
      float len=.14+.19*size+.13*layer;
      delta=RIGHT*(corner.x*max(.018,px*.82)-corner.y*len*(.32+.34*wind))+UP*corner.y*len;
      alpha*=(.34+.22*wet)*(1.-.37*layer);
    }
  }
  vec3 pos=vec3(xz.x,y,xz.y);
  vec4 clip=project(pos+delta);
  if(any(greaterThan(abs(project(pos).xy),vec2(1.04))))return;
  vec3 tint=vec3(.53,.70,.93)+skyColor*.42+sunColor*.095;
  for(int i=0;i<lightCount;i++){
    vec3 d=lightAt[i].xyz-pos;
    float d2=dot(d,d),r=lightAt[i].w;
    if(d2<r*r){
      float f=1.-d2/(r*r);
      tint+=lightColor[i]*f*f/(d2*.55+2.);
    }
  }
  dropTint=vec4(min(tint,vec3(3.)),alpha);
  gl_Position=clip;
}
