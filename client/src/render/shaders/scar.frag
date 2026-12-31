// Test against the resolved surface, including trim inset from a collision box.
// The fighter mask excludes even a foot flush with the ground.
uniform sampler2D depth,mask;
uniform bool detailed;
flat in vec4 center,detail;
out vec4 outColor;
void main(){
  ivec2 pixel=ivec2(gl_FragCoord.xy);
  vec2 xy=gl_FragCoord.xy/vec2(textureSize(depth,0));
  vec2 v=(xy*2.-1.)/cam.zw;
  float z=(texelFetch(depth,pixel,0).r*2.-1.)/-.009;
  vec3 delta=RIGHT*v.x+(UP*v.y+EYE*z)/(.755*.755+.656*.656)+vec3(cam.x,0.,cam.y)-center.xyz;
  vec3 n=detail.x==0.?vec3(0,1,0):abs(detail.x)==1.?vec3(detail.x,0,0):vec3(0,0,detail.x*.5);
  vec3 surface=normalize(cross(dFdx(delta),dFdy(delta)));
  if(dot(surface,n)<.48 || abs(dot(delta,n))>(n.y==1.?.16:.38) || texelFetch(mask,pixel,0).a>.01) discard;
  vec3 u=n.y==1.?RIGHT:cross(n,vec3(0,1,0)),w=cross(u,n);
  float seed=hash(center.xz+center.y);
  vec2 q=vec2(dot(delta,u),dot(delta,w))/center.w;
  bool saw=detail.y==13.,blast=detail.y==7.,burn=blast||detail.y==12.;
  if(saw) q.y=(q.y-q.x*(seed-.5)*.8)*5.;
  if(dot(q,q)>1.5) discard;
  float grain=noise(q*12.+seed*37.);
  float r=length(q)+.23*(grain-.5)+(detailed?.19*(noise(q*4.+seed)-.5):0.);
  if(r>1.) discard;
  float lip=smoothstep(.25,.51,r)*(1.-smoothstep(.53,.84,r));
  float crack=0.,soot=r;
  if(blast){
    float a=atan(q.y,q.x)+seed*6.;
    float fault=abs(sin(a*5.+noise(q*6.)*1.8+sin(a*3.)));
    soot=r*(1.+.68*fault);
    crack=(1.-smoothstep(.009,.065,fault*r))*(1.-smoothstep(.77,1.,r));
  }
  float opacity=burn?max(crack,.98*(1.-smoothstep(.37,1.08,soot))):1.-smoothstep(.68,.95,r);
  vec3 glow=vec3(4.,.58,.035)*smoothstep(0.,.85,detail.z)*(burn?crack*.66+grain*lip*.25:lip);
  if(!detailed){
    vec3 chip=vec3(.96,.78,.57)*(.5+grain)*smoothstep(.37,.48,r);
    outColor=vec4((burn?vec3(.008):chip)+glow,opacity*detail.w);
    return;
  }
  vec2 slope=q/max(length(q),.01)*lip;
  vec3 dent=normalize(surface-(u*slope.x+w*slope.y)*(burn?.3:1.4));
  float rough=mix(.92,burn?.72:.38,lip);
  float shine=pow(max(dot(dent,normalize(EYE+sunDir)),0.),4./(rough*rough));
  vec3 light=.36*skyColor+sunColor*max(dot(dent,sunDir),0.)+.07;
  vec3 dust=mix(vec3(.53,.37,.22),vec3(1.35,1.16,.89),grain);
  vec3 pigment=burn?vec3(.017,.011,.008)*(grain+.45):mix(vec3(.005),dust,smoothstep(.37,.48,r));
  vec3 color=pigment*light+shine*(1.-rough)*lip*sunColor*.32;
  if(!burn) color+=dust*lip*.29;
  color*=1.-crack*.94;
  outColor=vec4(color+glow,opacity*detail.w);
}
