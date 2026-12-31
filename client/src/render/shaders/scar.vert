layout(location=2) in vec2 corner;
layout(location=0) in vec4 spot;
layout(location=1) in vec4 style;
flat out vec4 center,detail;
void main(){
  center=spot;
  detail=style;
  gl_Position=vec4(project(spot.xyz).xy+(corner*2.-1.)*cam.zw*(spot.w+0.38),0.,1.);
}
