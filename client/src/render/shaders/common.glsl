// Shared by every pass that lights something. World space is x, height, z.
#ifdef MIRROR
// The world in a puddle is seen from under the ground.
const vec3 EYE=vec3(-.3936,-.755,.5248);
#else
const vec3 EYE=vec3(-.3936,.755,.5248);
#endif
const vec3 RIGHT=vec3(.8,0.,.6);
const vec3 UP=vec3(.453,.656,-.604);
const float PI=3.14159265;
uniform vec4 cam;
uniform float time;
uniform vec3 sunDir,sunColor,skyColor,groundColor;
uniform int lightCount;
uniform vec4 lightAt[24];
uniform vec3 lightColor[24];
#ifdef LAMPS
// Distances around the lights that throw shadows. See lamps.rs.
uniform highp sampler2DShadow lampMap;
uniform vec2 lampShade[24]; // slot, strength
// Where light i sees `pos`, and how far away along that side. Nothing looks straight up.
bool lampSees(int i,vec3 pos,out vec2 q,out vec3 tile){
  vec3 v=pos-lightAt[i].xyz,a=abs(v);
  float d;
  if(a.y>=a.x&&a.y>=a.z){if(v.y>0.)return false;d=a.y;q=v.zx;tile.x=4.;}
  else if(a.x>=a.z){d=a.x;q=v.yz;tile.x=v.x>0.?0.:1.;}
  else{d=a.z;q=v.xy;tile.x=v.z>0.?2.:3.;}
  q=q/d*(.5*LAMP_MARGIN)+.5;
  tile=vec3(tile.x,lampShade[i].x,d);
  return true;
}
float lampLit(vec2 q,vec3 tile){
  const float A=(LAMP_FAR+LAMP_NEAR)/(LAMP_FAR-LAMP_NEAR),B=2.*LAMP_FAR*LAMP_NEAR/(LAMP_FAR-LAMP_NEAR);
  q=(tile.xy+clamp(q,.003,.997))/vec2(LAMP_FACES,LAMP_SLOTS);
  return textureLod(lampMap,vec3(q,.5*(A-B/tile.z)+.5),0.);
}
#endif
float hash(vec2 p){vec3 q=fract(vec3(p.xyx)*.1031);q+=dot(q,q.yzx+33.33);return fract((q.x+q.y)*q.z);}
float noise(vec2 p){
  vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);
  return mix(mix(hash(i),hash(i+vec2(1,0)),f.x),mix(hash(i+vec2(0,1)),hash(i+vec2(1,1)),f.x),f.y);
}
float fbm(vec2 p){
  float s=0.,a=.5;
  for(int i=0;i<4;i++){s+=a*noise(p);p=mat2(1.6,1.2,-1.2,1.6)*p+7.3;a*=.5;}
  return s/.9375;
}
vec4 project(vec3 p){
  vec2 q=p.xz-cam.xy;
  float f=dot(q,vec2(-.6,.8));
  return vec4(dot(q,vec2(.8,.6))*cam.z,(p.y*.656-f*.755)*cam.w,-(f*.656+p.y*.755)*.009,1.);
}

// The overhead depth pass in weather.rs looks down from y=60.
uniform highp sampler2D roofMap;
uniform float weatherTime;
float roofAt(vec2 xz){
  vec2 st=xz/224.+.5;
  if(any(greaterThan(abs(st-.5),vec2(.5))))return -4.;
  return 60.-64.*textureLod(roofMap,st,0.).r;
}
float crosswind(){
  return weatherTime<0.?0.:.54+.29*sin(weatherTime*1.17)+.17*sin(weatherTime*2.41);
}
float puddleLevel(vec2 xz){
  return fbm(xz*.17+3.)*.75+.25*noise(xz*.9);
}
