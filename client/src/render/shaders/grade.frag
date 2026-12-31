in vec2 uv;
uniform sampler2D heatMap;
uniform bool hot;
uniform sampler2D image,bloom,blurred,mask,moves;
uniform float exposure,time;
uniform vec3 shadowsTint,lightsTint;
uniform vec2 pan; // what stands still moves this far while the shutter is open
uniform float shutter;
out vec4 outColor;
// AgX, after Troy Sobotka, with Benjamin Wrensch's fit: bright colors pale the way they do
// on film, and no lamp turns into a flat patch of pure yellow.
vec3 film(vec3 c){
  c=mat3(.842479062253094,.0423282422610123,.0423756549057051,.0784335999999992,.878468636469772,.0784336,.0792237451477643,.0791661274605434,.879142973793104)*c;
  c=clamp((log2(max(c,1e-7))+12.47393)/16.5,0.,1.);
  vec3 q=c*c,f=q*q;
  c=15.5*f*q-40.14*f*c+31.96*f-6.868*q*c+.4298*q+.1191*c-.00232;
  // A stronger print of it: deeper blacks and more color.
  c=pow(max(c,0.),vec3(1.8));
  float l=dot(c,vec3(.2126,.7152,.0722));
  c=max(l+1.30*(c-l),0.);
  return clamp(mat3(1.19687900512017,-.0528968517574562,-.0529716355144438,-.0980208811401368,1.15190312990417,-.0980434501171241,-.0990297440797205,-.0989611768448433,1.15107367264116)*c,0.,1.);
}
vec3 squeeze(vec3 x){return x/(1.+x);}
void main(){
  vec2 sampleAt=uv;
  if(hot){
    vec4 air=texture(heatMap,uv);
    vec2 bend=clamp(air.xy-.5*air.a,-.32,.32);
    sampleAt+=bend*vec2(6.,3.)/vec2(textureSize(image,0))*(1.-texture(mask,uv).a);
  }
  vec3 c=texture(image,sampleAt).rgb;
  vec4 soft=texture(blurred,sampleAt);
  vec2 px=1./vec2(textureSize(image,0));
  float grain=fract(52.98*fract(dot(gl_FragCoord.xy+fract(time)*60.,vec2(.0671,.00584))));
  c=mix(c,soft.rgb,smoothstep(.04,.3,soft.a));
  // Crisp edges: the lens is sharp now, so bring out cracks and rivets. Squeezed first,
  // or every highlight would get a dark rim.
  vec3 near=.25*(squeeze(texture(image,sampleAt+vec2(px.x,0.)).rgb)+squeeze(texture(image,sampleAt-vec2(px.x,0.)).rgb)+squeeze(texture(image,sampleAt+vec2(0.,px.y)).rgb)+squeeze(texture(image,sampleAt-vec2(0.,px.y)).rgb));
  vec3 own=squeeze(c);
  c*=1.+clamp((own-near)/(own+.05),-.25,.25)*.42;
  if(shutter>0.){
    // Fighters smear along their own way, the ground against the way of the camera. The
    // mask keeps the two apart, so whoever the camera follows stays sharp.
    vec2 runs=texture(moves,sampleAt).xy,way=runs+pan;
    if(dot(runs/px,runs/px)<.3){
      // Nobody runs here, so only the ground can move.
      if(dot(pan/px,pan/px)>.6&&texture(mask,sampleAt).a<.5){
        vec3 sum=c;
        for(int i=0;i<5;i++){
          vec2 b=sampleAt+pan*((float(i)+grain)/5.-.5);
          sum+=mix(min(texture(image,b).rgb,vec3(18.)),c,texture(mask,b).a);
        }
        c=sum/6.;
      }
    }else if(max(dot(way/px,way/px),dot(pan/px,pan/px))>.6){
      vec3 sum=vec3(0.);
      for(int i=0;i<7;i++){
        float t=(float(i)+grain)/7.-.5;
        vec2 a=sampleAt+way*t,b=sampleAt+pan*t;
        vec3 back=mix(texture(image,b).rgb,c,texture(mask,b).a);
        sum+=min(mix(back,texture(image,a).rgb,texture(mask,a).a),vec3(18.));
      }
      c=sum/7.;
    }
  }
  // Glare, a little redder than what causes it, as in the back of a film.
  c+=texture(bloom,uv).rgb*vec3(.058,.048,.044);
  vec2 d=uv-.5;
  c*=2.1*exposure*(1.-smoothstep(.14,.66,dot(d,d))*.5);
  c=film(c);
  // A gentle S: open lights, firm shadows.
  c=mix(c,c*c*(3.-2.*c),.38)*1.04;
  // Split toning: every arena has its own shadows and its own lights.
  float l=dot(c,vec3(.25,.65,.1));
  c*=mix(shadowsTint,lightsTint,smoothstep(.08,.7,l));
  c=mix(vec3(l),c,mix(.9,1.06,smoothstep(.05,.5,l)));
  // Grain sits in the middle tones.
  c+=(grain-.5)*mix(.010,.022,4.*l*(1.-l));
  outColor=vec4(c,1.);
}
