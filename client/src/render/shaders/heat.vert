layout(location=0) in vec3 p;
layout(location=1) in vec3 color;
out vec3 plume;
out vec2 world;
void main(){
  gl_Position=project(p);
  plume=vec3(color.xy,-color.z);
  world=vec2(dot(p,RIGHT),dot(p,UP));
}
