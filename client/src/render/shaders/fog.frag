// Mist that lies low over the ground and dust that hangs above it, lit by the sun, the
// lamps and the fight. Shadows cut the light into shafts, and lamps get a cone. The
// camera is orthographic, so every ray runs along EYE. Color holds the light on the
// way, alpha what is left of the scene behind it.
in vec2 uv;
uniform sampler2D depth;
uniform mat4 sunView;
uniform highp sampler2DShadow shadowMap;
uniform float haze;
out vec4 outColor;
const float TOP=7.5;
const int STEPS=12;
void main(){
  vec2 s=(uv*2.-1.)/cam.zw;
  float d=(texture(depth,uv).r*2.-1.)/-.009;
  float y=.656*s.y+.755*d,f=.656*d-.755*s.y;
  vec3 p=vec3(cam.xy+vec2(.8,.6)*s.x+vec2(-.6,.8)*f,y).xzy;
  float spin=fract(52.9829189*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))));
  float low=max(p.y,-1.),span=max(TOP-low,0.)/EYE.y/float(STEPS);
  vec3 sum=vec3(0.);
  float left=1.;
  vec3 ambient=mix(groundColor,skyColor,.7)*.15;
  for(int i=0;i<STEPS;i++){
    vec3 q=p+EYE*span*(float(i)+spin);
    float swirl=fbm(q.xz*.13+vec2(time*.035,-time*.022)+q.y*.18);
    float dense=haze*(.0045*exp(-max(q.y,0.)*.16)*(.6+.8*swirl)+.13*exp(-max(q.y,0.)*1.25)*smoothstep(.36,.72,swirl));
    vec3 m=(sunView*vec4(q,1.)).xyz*.5+.5;
    vec3 light=ambient+sunColor*.13*texture(shadowMap,vec3(m.xy,m.z-.001));
    for(int j=0;j<lightCount;j++){
      vec3 l=lightAt[j].xyz-q;
      float d2=dot(l,l),r=lightAt[j].w;
      if(d2<r*r){
        float k=1.-d2/(r*r);
        k*=k/(d2+3.)*.055;
#ifdef LAMPS
        vec2 at;vec3 tile;
        if(lampShade[j].y>0.&&lampSees(j,q,at,tile))k*=1.-lampShade[j].y*(1.-lampLit(at,tile));
#endif
        light+=lightColor[j]*k;
      }
    }
    float cut=exp(-dense*span*2.2);
    sum+=left*(1.-cut)*light;
    left*=cut;
  }
  outColor=vec4(sum,left);
}
