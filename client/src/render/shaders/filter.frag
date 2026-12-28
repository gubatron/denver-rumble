// Blurs the painted sky as much as a surface of one roughness would. The last level
// gathers a whole hemisphere: the light that falls on something matt.
in vec2 uv;
uniform sampler2D image;
uniform float rough; // below zero: matt
out vec4 outColor;
const float PI=3.14159265;
const int TAKE=96;
void main(){
  float a=(uv.x-.5)*2.*PI,b=uv.y*PI;
  vec3 n=vec3(cos(a)*sin(b),cos(b),sin(a)*sin(b));
  if(rough==0.){outColor=textureLod(image,uv,0.);return;}
  vec3 t=normalize(cross(abs(n.y)<.9?vec3(0.,1.,0.):vec3(1.,0.,0.),n)),s=cross(n,t);
  vec3 sum=vec3(0.);float w=0.;
  for(int i=0;i<TAKE;i++){
    float u=(float(i)+.5)/float(TAKE),p=float(i)*2.3999632;
    float z;vec3 l;
    if(rough<0.){
      z=sqrt(1.-u);l=n*z+(t*cos(p)+s*sin(p))*sqrt(u);
      z=1.;
    }else{
      float r2=rough*rough*rough*rough;
      z=sqrt((1.-u)/(1.+(r2-1.)*u));
      vec3 h=n*z+(t*cos(p)+s*sin(p))*sqrt(max(1.-z*z,0.));
      l=2.*dot(n,h)*h-n;z=dot(n,l);
    }
    if(z<=0.)continue;
    vec2 at=vec2(atan(l.z,l.x+1e-6)/(2.*PI)+.5,acos(clamp(l.y,-1.,1.))/PI);
    sum+=textureLod(image,at,rough<0.?4.:1.+3.*rough).rgb*z;w+=z;
  }
  outColor=vec4(sum/max(w,1e-3),1.);
}
