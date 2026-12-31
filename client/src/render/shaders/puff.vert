// Camera-facing particles. Color holds the local corner and a negative strength;
// eights added to local x choose the kind: smoke, blood, fire, spark, spray, drop,
// leaf, dust and aging smoke.
layout(location=0) in vec3 p;
layout(location=1) in vec3 color;
out vec3 vPos;
out vec2 vCorner;
out float vStrength;
out vec3 vLight,vLampDir;
out float vAge;
flat out int vKind;
uniform mat4 sunView;
uniform sampler2DShadow shadowMap;
out float vSun; // whether the sun gets here
void main(){
  gl_Position=project(p);
  vKind=int(floor((color.x+4.)/8.));
  vCorner=vec2(color.x-8.*float(vKind),color.y);
  vStrength=-color.z;vPos=p;
  vAge=clamp(1.-vStrength*2.,0.,1.);
  if(vKind==8){
    vAge=abs(color.y)-1.;
    vCorner.y=sign(color.y);
    vKind=0;
  }
  vec3 m=(sunView*vec4(p,1.)).xyz*.5+.5;
  vSun=textureLod(shadowMap,vec3(m.xy,m.z-.001),0.);
  vLight=vec3(0.);vLampDir=vec3(0.);
  for(int i=0;i<lightCount;i++){
    vec3 l=lightAt[i].xyz-p;
    float d2=dot(l,l),r=lightAt[i].w;
    if(d2<r*r){
      float f=1.-d2/(r*r);
      vec3 c=lightColor[i]*f*f/(d2*.6+2.);
      vLight+=c;
      if(vKind==0)vLampDir+=l*inversesqrt(.01+d2)*dot(c,vec3(.3,.6,.1));
    }
  }
}
