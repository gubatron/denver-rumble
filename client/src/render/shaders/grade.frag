in vec2 uv;
uniform sampler2D image,bloom,blurred;
uniform float exposure,time;
uniform vec3 shadowsTint,lightsTint;
out vec4 outColor;
// Narkowicz-style filmic curve with a softer shoulder for saturated lights.
vec3 film(vec3 x){return clamp(x*(2.51*x+.03)/(x*(2.43*x+.59)+.14),0.,1.);}
vec3 squeeze(vec3 x){return x/(1.+x);}
void main(){
  vec3 c=texture(image,uv).rgb;
  vec4 soft=texture(blurred,uv);
  c=mix(c,soft.rgb,smoothstep(.04,.3,soft.a));
  // Crisp edges: the lens is sharp now, so bring out cracks and rivets. Squeezed first,
  // or every highlight would get a dark rim.
  vec2 px=1./vec2(textureSize(image,0));
  vec3 near=.25*(squeeze(texture(image,uv+vec2(px.x,0.)).rgb)+squeeze(texture(image,uv-vec2(px.x,0.)).rgb)+squeeze(texture(image,uv+vec2(0.,px.y)).rgb)+squeeze(texture(image,uv-vec2(0.,px.y)).rgb));
  vec3 own=squeeze(c);
  c*=1.+clamp((own-near)/(own+.05),-.3,.3)*.55;
  c+=texture(bloom,uv).rgb*.05;
  vec2 d=uv-.5;
  c*=.96*exposure*(1.-smoothstep(.12,.62,dot(d,d))*.62);
  // Very bright colors drift to white, as they do on film.
  float peak=max(c.r,max(c.g,c.b));
  c=mix(c,vec3(peak),smoothstep(1.4,9.,peak)*.55);
  c=pow(film(c),vec3(1./2.2));
  float l=dot(c,vec3(.25,.65,.1));
  c*=mix(shadowsTint,lightsTint,smoothstep(.1,.75,l));
  c=mix(vec3(l),c,mix(.86,1.12,smoothstep(.08,.6,l)));
  c=mix(c,c*c*(3.-2.*c),.5);
  c+=(fract(52.98*fract(dot(gl_FragCoord.xy+fract(time)*60.,vec2(.0671,.00584))))-.5)*.014;
  outColor=vec4(c,1.);
}
