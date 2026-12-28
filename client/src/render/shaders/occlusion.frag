// Ambient occlusion from depth, near and far. The camera is orthographic, so view space
// is just screen x, screen y and the distance towards the eye. Green holds how much of the
// light here comes straight from the sun: hollows only lose what the sky sends them.
in vec2 uv;
uniform sampler2D depth;
uniform mat4 sunView;
uniform sampler2DShadow shadowMap;
uniform float size;
out vec4 outColor;
vec3 at(vec2 p){
  // This pass has half the pixels, so its centers fall between two rows of depth.
  // Always take the same one, or rounding draws stripes.
  vec2 grid=vec2(textureSize(depth,0));
  p=(floor(p*grid+.01)+.5)/grid;
  return vec3((p*2.-1.)/cam.zw,(texture(depth,p).r*2.-1.)/-.009);
}
void main(){
  vec3 o=at(uv);
  vec2 px=1./vec2(textureSize(depth,0));
  vec3 r=at(uv+vec2(px.x,0.))-o,l=o-at(uv-vec2(px.x,0.));
  vec3 u=at(uv+vec2(0.,px.y))-o,b=o-at(uv-vec2(0.,px.y));
  vec3 n=normalize(cross(abs(r.z)<abs(l.z)?r:l,abs(u.z)<abs(b.z)?u:b));
  float spin=fract(52.9829189*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))))*6.2831853;
  float near=0.,wide=0.;
  for(int i=0;i<18;i++){
    // Two thirds look into corners, the rest at walls and vehicles nearby.
    bool far=i%3==2;
    float k=(float(i)+.5)/18.;
    float a=float(i)*2.3999632+spin;
    float reach=(far?mix(.8,4.2,k):mix(.1,1.4,k*k))*size;
    vec3 d=at(uv+vec2(cos(a),sin(a))*reach*cam.zw*.5)-o;
    float m=length(d),up=max(0.,dot(n,d)/(m+1e-4)-.12);
    if(far)wide+=up*smoothstep(6.5,1.,m/size);else near+=up*smoothstep(2.4,.2,m/size);
  }
  float ao=clamp(1.-near/12.*2.7,0.,1.)*clamp(1.-wide/6.*1.1,.25,1.);
  float y=.656*o.y+.755*o.z,f=.656*o.z-.755*o.y;
  vec3 p=vec3(cam.xy+vec2(.8,.6)*o.x+vec2(-.6,.8)*f,y).xzy;
  vec3 up=RIGHT*n.x+UP*n.y+EYE*n.z,q=(sunView*vec4(p+up*.12,1.)).xyz*.5+.5;
  float sun=max(dot(up,sunDir),0.)*texture(shadowMap,vec3(q.xy,q.z-.0006))*dot(sunColor,vec3(.1,.19,.03));
  outColor=vec4(ao,sun/(sun+dot(skyColor,vec3(.3,.58,.12))+.02),0.,1.);
}
