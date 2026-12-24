// Ambient occlusion from depth. The camera is orthographic, so view space is
// just screen x, screen y and the distance towards the eye.
in vec2 uv;
uniform sampler2D depth;
uniform vec4 cam;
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
  float sum=0.;
  for(int i=0;i<14;i++){
    float k=(float(i)+.5)/14.;
    float a=float(i)*2.3999632+spin;
    float reach=mix(.12,1.5,k*k)*size;
    vec3 d=at(uv+vec2(cos(a),sin(a))*reach*cam.zw*.5)-o;
    float m=length(d);
    sum+=max(0.,dot(n,d)/(m+1e-4)-.12)*smoothstep(2.4,.2,m/size);
  }
  outColor=vec4(clamp(1.-sum/14.*2.5,0.,1.),0.,0.,1.);
}
