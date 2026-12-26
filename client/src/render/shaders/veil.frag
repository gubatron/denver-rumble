// Lay the small fog picture over the scene.
in vec2 uv;
uniform sampler2D image;
out vec4 outColor;
void main(){
  vec2 px=.75/vec2(textureSize(image,0));
  outColor=.25*(texture(image,uv+px)+texture(image,uv-px)+texture(image,uv+vec2(px.x,-px.y))+texture(image,uv+vec2(-px.x,px.y)));
}
