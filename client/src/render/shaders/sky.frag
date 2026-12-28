// The world around the arena as one HDR picture, painted when the arena loads: broken
// cloud lit from the sun's side, the Front Range in the west and downtown in the east.
// The disc of the sun is left out, because sunlight is worked out exactly elsewhere.
in vec2 uv;
uniform float night;
out vec4 outColor;
void main(){
  float a=(uv.x-.5)*2.*PI,b=uv.y*PI;
  vec3 d=vec3(cos(a)*sin(b),cos(b),sin(a)*sin(b));
  float toSun=dot(d,sunDir),day=clamp(dot(sunColor,vec3(.1,.2,.04))-.15,0.,1.);
  float low=exp(-max(d.y,0.)*4.5);
  vec3 c=skyColor*mix(.78,1.35,low)+sunColor*.045*low*(1.2+toSun);
  // Haze glows around the sun.
  c+=sunColor*(.05*pow(max(toSun,0.),5.)+.32*pow(max(toSun,0.),48.));
  if(d.y>0.){
    vec2 q=d.xz/(d.y+.16);
    float thick=fbm(q*.95+3.)*.75+.25*fbm(q*3.1),veil=smoothstep(.46,.72,thick)*smoothstep(0.,.14,d.y);
    float thin=fbm(q*.95+3.+normalize(sunDir.xz)*.22)*.75+.25*fbm(q*3.1);
    vec3 puffed=skyColor*.85+sunColor*(.05+.34*clamp(.5+(thick-thin)*4.,0.,1.)+.25*pow(max(toSun,0.),8.));
    c=mix(c,puffed,veil*.85);
  }
  // Mountains on one side, towers on the other. The windows are lit after dark.
  float west=smoothstep(.15,-.25,d.x),ridge=.05+.13*fbm(vec2(uv.x*17.,2.))+.03*noise(vec2(uv.x*90.,5.));
  vec3 far=mix(groundColor*.45,skyColor*.55,.6);
  c=mix(c,far,west*smoothstep(.006,-.006,d.y-ridge));
  float lot=uv.x*76.,n=floor(lot),tall=.05+.36*pow(hash(vec2(n,4.)),2.2)*smoothstep(-.1,.45,d.x);
  if(d.y<tall&&d.y>-.05&&d.x>-.1){
    vec2 cell=vec2(floor(fract(lot)*5.),floor(d.y*70.));
    float side=.35+.65*max(dot(normalize(d.xz),-normalize(sunDir.xz)),0.);
    c=mix(groundColor,skyColor,.45)*.6+sunColor*.05*side*(1.-night);
    c+=vec3(1.7,1.,.45)*night*step(.62,hash(cell+n*7.))*step(.05,d.y);
  }
  vec3 floor_=groundColor*(.8+.5*fbm(d.xz/(abs(d.y)+.1)*2.))+vec3(.5,.28,.1)*night*.25*exp(d.y*5.);
  c=mix(c,floor_,smoothstep(.0,-.05,d.y));
  outColor=vec4(min(c,vec3(30.)),1.);
}
