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
layout(location=1) in vec3 n;
layout(location=2) in vec4 color;
layout(location=3) in vec4 rowX;
layout(location=4) in vec4 rowY;
layout(location=5) in vec4 rowZ;
layout(location=6) in vec4 accent;
layout(location=7) in vec4 fx;
layout(location=8) in vec4 bend0;
layout(location=9) in vec4 bend1;
out vec3 vPos,vTint,vNormal,vLocal;
out vec4 vFx;
out vec3 vCut;
flat out int vKind;
vec3 spin(vec3 v,vec3 r){
  float a=length(r);
  if(a<1e-5)return v;
  vec3 k=r/a;
  float c=cos(a),s=sin(a);
  return v*c+cross(k,v)*s+k*dot(k,v)*(1.-c);
}
void main(){
  int kind=int(color.a*255.+.5);
  bool team=kind>=128;
  if(team)kind-=128;
  vec3 pos=p,nor=n;
  if(kind!=21&&bend0.w>=0.){
    if(dot(bend0.xyz,bend0.xyz)>1e-10){
      float t=clamp(1.-(pos.x-bend0.w)/.11,0.,1.);
      float bw=.5*t*t*(3.-2.*t);
      if(bw>0.){
        vec3 pivot=vec3(bend0.w,0.,0.),r=bend0.xyz*bw;
        pos=pivot+spin(pos-pivot,r);
        nor=spin(nor,r);
      }
    }
    if(dot(bend1.xyz,bend1.xyz)>1e-10){
      float t=clamp(1.-(bend1.w-pos.x)/.11,0.,1.);
      float bw=.5*t*t*(3.-2.*t);
      if(bw>0.){
        vec3 pivot=vec3(bend1.w,0.,0.),r=bend1.xyz*bw;
        pos=pivot+spin(pos-pivot,r);
        nor=spin(nor,r);
      }
    }
  }
  vec4 q=vec4(pos,1.);
  vec3 w=vec3(dot(rowX,q),dot(rowY,q),dot(rowZ,q));
  // Divide by the squared axis lengths, so stretched props keep correct normals.
  vec3 s=nor/vec3(dot(vec3(rowX.x,rowY.x,rowZ.x),vec3(rowX.x,rowY.x,rowZ.x)),
                  dot(vec3(rowX.y,rowY.y,rowZ.y),vec3(rowX.y,rowY.y,rowZ.y)),
                  dot(vec3(rowX.z,rowY.z,rowZ.z),vec3(rowX.z,rowY.z,rowZ.z)));
  vNormal=vec3(dot(rowX.xyz,s),dot(rowY.xyz,s),dot(rowZ.xyz,s));
  if(kind==8){
    float reach=min(.075,max(0.,p.z)*.022);
    float gust=.6+.6*noise(w.xz*.12+time*.35);
    w.x+=reach*gust*(sin(time*1.7+w.x*.8+w.z*.5)+.12*sin(time*4.3+dot(p,vec3(7.,9.,4.))));
    w.z+=reach*gust*sin(time*1.3+w.z*.9);
  }
  if(kind==21){
    // Capes hang from the shoulders and billow towards the hem.
    float u=clamp(-p.z/.94,0.,1.);
    if(dot(bend0.xyz,bend0.xyz)+dot(bend1.xyz,bend1.xyz)>1e-10){
      w+=bend0.xyz*(4.*u*(1.-u))+bend1.xyz*(u*(2.*u-1.));
      vec3 down=-vec3(rowX.z,rowY.z,rowZ.z)*.94;
      vec3 d1=down+bend0.xyz*(4.-8.*u)+bend1.xyz*(4.*u-1.);
      float dl=length(down),d1l=length(d1);
      if(dl>1e-5&&d1l>1e-5){
        vec3 a=down/dl,b=d1/d1l,ax=cross(a,b);
        float sl=length(ax);
        if(sl>1e-5)vNormal=spin(vNormal,ax*(atan(sl,dot(a,b))/sl));
      }
    }
    float loose=u*u;
    w.x+=.11*loose*crosswind();
    vec3 away=normalize(vec3(rowX.x,rowY.x,rowZ.x));
    float phase=time*3.1+p.z*4.5+w.x*.7+w.z*.4;
    w+=away*loose*(.045*sin(phase+p.y*3.)+.025*sin(phase*1.7+p.y*9.));
  }
  vKind=kind;vPos=w;vLocal=p.xzy;vFx=vec4(accent.a,fx.y,fx.x,0.);
  vTint=pow(color.rgb*(team?accent.rgb:vec3(1.)),vec3(2.2))*(kind==2?fx.z:1.);
#ifdef MASK
  vTint=accent.rgb;
#endif
  vCut=vec3(0.,0.,-1.);
  if(fx.w>0.){
    vec2 e=w.xz-cam.xy;
    vCut=vec3(dot(e,vec2(.8,.6)),w.y*.656-dot(e,vec2(-.6,.8))*.755,50.+dot(e,vec2(-.6,.8)));
  }
  gl_Position=PLACE(w);
}
