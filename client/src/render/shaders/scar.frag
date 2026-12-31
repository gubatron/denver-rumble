// Test against the resolved surface, including trim inset from a collision box.
// The fighter mask excludes even a foot flush with the ground.
uniform sampler2D depth,mask;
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
  float grain=noise(q*12.+seed*37.);
  float r=length(q)+.23*(grain-.5)+.19*(noise(q*4.+seed)-.5);
  if(r>1.) discard;
  float lip=smoothstep(.25,.51,r)*(1.-smoothstep(.53,.84,r));
  float crack=0.;
  if(blast){
    float a=atan(q.y,q.x)+seed*6.;
    float fault=abs(sin(a*5.+noise(q*6.)*1.8+sin(a*3.)));
    crack=(1.-smoothstep(.01,.11,fault*r))*(1.-smoothstep(.64,1.,r));
  }
  vec2 slope=q/max(length(q),.01)*lip;
  vec3 dent=normalize(surface-(u*slope.x+w*slope.y)*(burn?.3:1.4));
  float rough=mix(.92,burn?.72:.38,lip);
  float shine=pow(max(dot(dent,normalize(EYE+sunDir)),0.),4./(rough*rough));
  vec3 light=.36*skyColor+sunColor*max(dot(dent,sunDir),0.)+.07;
  vec3 dust=mix(vec3(.16,.105,.068),vec3(.64,.49,.32),grain);
  vec3 pigment=burn?vec3(.017,.011,.008)*(grain+.45):mix(vec3(.005),dust,smoothstep(.34,.54,r));
  vec3 color=pigment*light+shine*(1.-rough)*lip*sunColor*.32;
  color*=1.-crack*.94;
  color+=vec3(1.9,.29,.022)*detail.z*detail.z*(burn?crack*.65+grain*lip*.39:lip*.78);
  float opacity=burn?max(crack,.83*(1.-smoothstep(.21,1.,r))):1.-smoothstep(.55,.98,r);
  outColor=vec4(color,opacity*detail.w);
}
