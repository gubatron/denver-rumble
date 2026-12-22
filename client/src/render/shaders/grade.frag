in vec2 uv;
uniform sampler2D image,bloom,blurred;
uniform float exposure,time;
uniform vec3 shadowsTint,lightsTint;
out vec4 outColor;
// Narkowicz-style filmic curve with a softer shoulder for saturated lights.
vec3 film(vec3 x){return clamp(x*(2.51*x+.03)/(x*(2.43*x+.59)+.14),0.,1.);}
void main(){
  vec3 c=texture(image,uv).rgb;
  vec4 soft=texture(blurred,uv);
  c=mix(c,soft.rgb,smoothstep(.04,.3,soft.a));
  c+=texture(bloom,uv).rgb*.055;
  vec2 d=uv-.5;
  c*=exposure*(1.-dot(d,d)*.55);
  // Very bright colors drift to white, as they do on film.
  float peak=max(c.r,max(c.g,c.b));
  c=mix(c,vec3(peak),smoothstep(1.4,9.,peak)*.55);
  c=pow(film(c),vec3(1./2.2));
  float l=dot(c,vec3(.25,.65,.1));
  c*=mix(shadowsTint,lightsTint,smoothstep(.1,.75,l));
  c=mix(vec3(l),c,1.2);
  c=mix(c,c*c*(3.-2.*c),.42);
  c+=(fract(52.98*fract(dot(gl_FragCoord.xy+fract(time)*60.,vec2(.0671,.00584))))-.5)*.014;
  outColor=vec4(c,1.);
}
