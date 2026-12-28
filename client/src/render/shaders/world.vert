#ifdef SUN
uniform mat4 sunView;
#define PLACE(q) (sunView*vec4(q,1.))
#elif defined(MASK)
// A little closer than the same fighter in the scene, so they never fight for depth.
#define PLACE(q) (project(q)-vec4(0.,0.,.0008,0.))
#elif defined(MIRROR)
#define PLACE(q) project((q)*vec3(1.,-1.,1.))
#else
#define PLACE(q) project(q)
#endif
layout(location=0) in vec3 p;
layout(location=1) in vec3 color;
uniform float tick;
out vec3 vPos,vTint,vNormal,vLocal;
out vec4 vFx;
out vec3 vCut;
flat out int vKind;
// Vertex color carries more than a color. See Mesh::tri and impact.rs.
void main(){
  vec3 c=color;
  gl_Position=PLACE(p);
  vPos=p;vLocal=p;vNormal=vec3(0.);vFx=vec4(0.);vCut=vec3(0.,0.,-1.);vKind=0;
  if(c.r<0.){
    // Blood. Red is opacity, green the tick it fell, blue the shade.
    float seconds=max(0.,tick-c.g)/30.;
    vFx.w=1.+c.r*(1.-smoothstep(68.,90.,seconds));
    float drying=1.-exp(-seconds/40.);
    vTint=mix(vec3(.15,.003,.004),vec3(.055,.007,.006),drying)*c.b;
    vFx.y=drying;
    vKind=15;
    return;
  }
  if(c.g>3.){
    c.g-=4.;
    vec2 q=p.xz-cam.xy;
    vCut=vec3(dot(q,vec2(.8,.6)),p.y*.656-dot(q,vec2(-.6,.8))*.755,50.+dot(q,vec2(-.6,.8)));
  }
  vKind=int(floor(c.b/8.));
  c.b-=8.*float(vKind);
#ifdef MASK
  vTint=c;
#else
  vTint=pow(max(c,0.),vec3(2.2));
#endif
}
