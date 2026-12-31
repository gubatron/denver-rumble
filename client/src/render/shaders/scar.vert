layout(location=0) in vec4 spot;
layout(location=1) in vec4 style;
flat out vec4 center,detail;
void main(){
  center=spot;
  detail=style;
  vec2 corner=vec2(gl_VertexID&1,gl_VertexID>>1)*2.-1.;
  gl_Position=vec4(project(spot.xyz).xy+corner*cam.zw*(spot.w+0.38),0.,1.);
}
