// Camera-facing particles. Color holds the local corner and a negative strength;
// eights added to local x choose the kind: smoke, blood, fire, spark, spray, drop.
layout(location=0) in vec3 p;
layout(location=1) in vec3 color;
out vec3 vPos;
out vec2 vCorner;
out float vStrength;
out vec3 vLight;
flat out int vKind;
void main(){
  gl_Position=project(p);
  vKind=int(floor((color.x+4.)/8.));
  vCorner=vec2(color.x-8.*float(vKind),color.y);
  vStrength=-color.z;vPos=p;
  vLight=vec3(0.);
  for(int i=0;i<lightCount;i++){
    vec3 l=lightAt[i].xyz-p;
    float d2=dot(l,l),r=lightAt[i].w;
    if(d2<r*r){float f=1.-d2/(r*r);vLight+=lightColor[i]*f*f/(d2*.6+2.);}
  }
}
