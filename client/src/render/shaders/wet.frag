// What wet ground and open water mirror. The camera is orthographic and the ground is
// level, so every reflected ray runs straight up the screen: .99 of a unit up and .14
// closer to the eye for each unit it travels.
in vec2 uv;
uniform sampler2D image,depth;
uniform vec4 cam;
uniform float time;
out vec4 outColor;
const int STEPS=13;
const float REACH=9.;
float far(vec2 p){return (texture(depth,p).r*2.-1.)/-.009;}
void main(){
  float gloss=1.-texture(image,uv).a;
  outColor=vec4(0.);
  if(gloss<.04)return;
  float from=far(uv);
  float spin=fract(52.9829189*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))));
  float side=fract(spin*7.31)-.5;
  // Thin water lies still. Damp tar scatters what it mirrors.
  float rough=1.-smoothstep(.5,.85,gloss);
  float ripple=sin(uv.y/cam.w*9.+time*1.7)*.02;
  float last=0.;
  for(int i=0;i<STEPS;i++){
    float t=(float(i)+spin)/float(STEPS);
    t=.06+REACH*t*t;
    vec2 q=uv+vec2((side*rough*.35+ripple)*min(t,3.)*cam.z,t*.99*cam.w)*.5;
    if(q.y>1.)break;
    float gap=far(q)-(from+.14*t);
    if(gap>.02&&gap<.7+.5*(t-last)+.3*t){
      vec4 seen=texture(image,q);
      float fade=(1.-smoothstep(REACH*.35,REACH,t))*smoothstep(1.,.9,q.y);
      float k=mix(.24,.62,gloss*gloss)*fade;
      outColor=vec4(min(seen.rgb,vec3(9.))*k,k*.8);
      return;
    }
    last=t;
  }
}
