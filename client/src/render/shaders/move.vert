// How far every fighter travels while the shutter is open, as a share of the screen.
layout(location=0) in vec3 p;
layout(location=1) in vec3 color; // the way, in units of the world
flat out vec2 way;
void main(){
  gl_Position=project(p);
  way=(project(p+color).xy-gl_Position.xy)*.5;
}
