// Motor de transiciones de cupcraft (WebGL2). Código original.
//
// Mezcla dos imágenes: A (clip que sale) y B (clip que entra). Cada transición
// es una receta de piezas separadas por espacios ("pieza:arg,arg"):
//   movimiento  push, cube, flip, spin, zin, card, fan, cover…   (una)
//   m-*         máscara que decide por dónde aparece B            (una)
//   w-*         distorsión de las dos imágenes                    (varias)
//   s-*         desenfoque / separación de color                  (varias)
//   l-*         luz y color                                       (varias)
//   p-*         partículas                                        (varias)
//   soft, e, inv, g, ease   ajustes de la máscara, borde, dibujo y ritmo
// En p=0 siempre se ve A intacta y en p=1 siempre B intacta.

const VERT = `#version 300 es
in vec2 a; out vec2 v;
void main(){ v=vec2(a.x*.5+.5,.5-a.y*.5); gl_Position=vec4(a,0.,1.); }`;

const COMMON = `#version 300 es
precision highp float;
in vec2 v; out vec4 O;
uniform sampler2D uA,uB,uG;
uniform float p,asp;
uniform vec2 R;
#define PI 3.14159265
float K,D,E;
float h1(float n){return fract(sin(n*127.1+3.7)*43758.5453);}
float h(vec2 q){return fract(sin(dot(q,vec2(127.1,311.7)))*43758.5453);}
vec2 h2(vec2 q){return vec2(h(q),h(q+17.31));}
float n2(vec2 x){vec2 i=floor(x),f=fract(x);f=f*f*(3.-2.*f);
 return mix(mix(h(i),h(i+vec2(1,0)),f.x),mix(h(i+vec2(0,1)),h(i+vec2(1,1)),f.x),f.y);}
float fbm(vec2 x){float s=0.,a=.5;for(int i=0;i<4;i++){s+=a*n2(x);x=x*2.03+7.1;a*=.5;}return s/.9375;}
mat2 rot(float a){float s=sin(a),c=cos(a);return mat2(c,-s,s,c);}
vec2 dirv(float deg){float a=deg*PI/180.;return vec2(cos(a),sin(a));}
float eio(float t){t=clamp(t,0.,1.);return t*t*t*(t*(t*6.-15.)+10.);}
float eo(float t){t=clamp(t,0.,1.);return 1.-pow(1.-t,3.);}
float ei(float t){t=clamp(t,0.,1.);return t*t*t;}
float bk(float t){t=clamp(t,0.,1.);float q=t-1.;return 1.+2.4*q*q*q+1.4*q*q;}
float bnc(float t){t=clamp(t,0.,1.);return 1.-abs(cos(t*t*PI*2.5))*pow(1.-t,1.6);}
vec3 hue(float x){return clamp(abs(mod(x*6.+vec3(0.,4.,2.),6.)-3.)-1.,0.,1.);}
vec4 over(vec4 a,vec4 b){return a+b*(1.-a.a);}
vec4 txm(sampler2D t,vec2 u){u=mod(u,2.);u=mix(u,2.-u,step(1.,u));return texture(t,u);}
float ins(vec2 u){vec2 s=step(vec2(0.),u)*step(u,vec2(1.));return s.x*s.y;}
float luma(vec3 c){return dot(c,vec3(.299,.587,.114));}
vec2 toC(vec2 u){return (u-.5)*vec2(asp,1.);}
vec2 toU(vec2 c){return c/vec2(asp,1.)+.5;}
vec4 G(float i,vec2 u){if(ins(u)<.5)return vec4(0.);return texture(uG,vec2((u.x+i)*.25,u.y));}
vec3 voro(vec2 x){vec2 n=floor(x),f=fract(x),id=vec2(0.);float d=9.,d2=9.;
 for(int j=-1;j<=1;j++)for(int i=-1;i<=1;i++){vec2 g=vec2(i,j),o=h2(n+g)*.8+.1;float q=length(g+o-f);
 if(q<d){d2=d;d=q;id=n+g;}else if(q<d2)d2=q;}return vec3(id,d2-d);}
vec2 vc(vec2 id){return id+h2(id)*.8+.1;}
vec2 hexid(vec2 q){vec2 s=vec2(1.,1.7320508);vec4 k=floor(vec4(q,q-vec2(.5,1.))/s.xyxy)+.5;
 vec4 g=vec4(q-k.xy*s,q-(k.zw+.5)*s);return dot(g.xy,g.xy)<dot(g.zw,g.zw)?k.xy*s:(k.zw+.5)*s;}
`;

// 3D: rayo contra un plano girado alrededor de un pivote (coordenadas centradas).
const SPACE = `
float gz;
vec2 ray(vec2 c,vec2 pv,vec3 an,vec3 tr){
 float cy=cos(an.x),sy=sin(an.x),cp=cos(an.y),sp=sin(an.y),cr=cos(an.z),sr=sin(an.z);
 vec3 X=vec3(cy,0.,sy),Y=vec3(0.,cp,sp),N;
 Y=normalize(Y-X*dot(Y,X));N=cross(X,Y);
 vec3 X2=X*cr+Y*sr;Y=Y*cr-X*sr;X=X2;
 vec3 C=vec3(pv,0.)+tr,o=vec3(0.,0.,-1.6),d=vec3(c,1.6);
 float dn=dot(d,N);if(abs(dn)<1e-4){gz=-1.;return vec2(9.);}
 float t=dot(C-o,N)/dn;gz=t;if(t<.05)return vec2(9.);
 vec3 P=o+d*t-C;return toU(vec2(dot(P,X),dot(P,Y))+pv);}
vec4 sh(vec4 c,float k){return vec4(c.rgb*k,c.a);}
vec4 PA(vec2 c,vec2 pv,vec3 an,vec3 tr){vec2 u=ray(c,pv,an,tr);return SA(u)*ins(u);}
vec4 PB(vec2 c,vec2 pv,vec3 an,vec3 tr){vec2 u=ray(c,pv,an,tr);return SB(u)*ins(u);}
vec4 fr(vec2 q,float s,float bd,float bot,float isB,vec3 col){
 q/=max(s,.001);vec2 u=toU(q),b=vec2(bd/asp,bd);
 if(ins(u)>.5)return isB>.5?SB(u):SA(u);
 if(u.x>-b.x&&u.x<1.+b.x&&u.y>-b.y&&u.y<1.+b.y+bot)return vec4(col,1.);
 vec2 m=max(vec2(-b.x,-b.y)-u,u-vec2(1.+b.x,1.+b.y+bot));float d=max(max(m.x*asp,m.y),0.);
 return vec4(0.,0.,0.,.45*exp(-d*22.)*min(1.,bd*30.));}
vec4 bgd(vec2 u){vec4 a=vec4(0.),b=a;for(int i=0;i<9;i++){vec2 o=vec2(i%3-1,i/3-1)*.035;a+=txm(uA,u+o);b+=txm(uB,u+o);}
 vec4 c=mix(a,b,smoothstep(.3,.7,p))/9.;return vec4(c.rgb*.3,max(c.a,.001));}
`;

const f = (value, fallback) => {
  const number = Number(value === undefined || value === '' ? fallback : value);
  const text = String(Number.isFinite(number) ? number : fallback ?? 0);
  return /[.e]/.test(text) ? text : `${text}.`;
};
const col = (value, fallback = '#ffffff') => {
  let hex = String(value || fallback).replace('#', '');
  if (hex.length === 3) hex = [...hex].map((c) => c + c).join('');
  const n = parseInt(hex, 16) || 0;
  return `vec3(${[n >> 16, (n >> 8) & 255, n & 255].map((c) => (c / 255).toFixed(3)).join(',')})`;
};

/* Distorsiones: cuerpo de vec2 (vec2 u, float k). k sube hasta 1 a mitad. */
const WARPS = {
  ripple: (a) => `vec2 c=toC(u);float r=length(c)+1e-4;return u+c/r*sin(r*${f(a[0], 30)}-p*18.)*${f(a[1], 0.04)}*k/vec2(asp,1.);`,
  wave: (a) => `return u+vec2(sin(u.y*${f(a[0], 12)}+p*12.),${f(a[2], 0)}*cos(u.x*${f(a[0], 12)}+p*12.))*${f(a[1], 0.06)}*k;`,
  swirl: (a) => `vec2 c=toC(u);float r=length(c);return toU(rot(${f(a[0], 5)}*k*exp(-r*${f(a[1], 1.6)}))*c);`,
  bulge: (a) => `vec2 c=toC(u);float r=length(c)/D;return toU(c*mix(1.,pow(r+.02,${f(a[0], 1)})*1.1,k*.8));`,
  pinch: (a) => `vec2 c=toC(u);float r=length(c)/D;return toU(c*(1.+${f(a[0], 1.5)}*k*(1.-r)));`,
  liquid: (a) => `vec2 q=u*${f(a[0], 4)};return u+(vec2(fbm(q+p*2.),fbm(q+9.-p*2.))-.5)*${f(a[1], 0.5)}*k;`,
  shake: (a) => `float s=floor(p*${f(a[1], 22)});return u+(vec2(h1(s),h1(s+50.))-.5)*${f(a[0], 0.12)}*k;`,
  blocks: (a) => `vec2 b=floor(u*vec2(${f(a[0], 8)},${f(a[0], 8)}*1.6));float s=floor(p*16.),g=h(b+s);return u+(vec2(h(b+s+3.),h(b+s+8.))-.5)*${f(a[1], 0.35)}*k*step(1.-k*.8,g);`,
  slices: (a) => `float b=floor(u.y*${f(a[0], 16)}),s=floor(p*14.);return u+vec2((h(vec2(b,s))-.5)*${f(a[1], 0.4)}*k*step(.35,h(vec2(b,s+9.))),0.);`,
  slicesv: (a) => `float b=floor(u.x*${f(a[0], 16)}),s=floor(p*14.);return u+vec2(0.,(h(vec2(b,s))-.5)*${f(a[1], 0.5)}*k);`,
  tv: (a) => `return u+vec2(sin(u.y*40.+p*60.)*.012*k+(n2(vec2(u.y*9.,p*30.))-.5)*.12*k,eio(p)*${f(a[0], 2)});`,
  pixel: (a) => `float n=mix(260.,${f(a[0], 14)},pow(k,.5));vec2 q=vec2(n*asp,n);return k<.02?u:(floor(u*q)+.5)/q;`,
  kaleido: (a) => `vec2 c=toC(u);float r=length(c),s=2.*PI/${f(a[0], 6)},g=atan(c.y,c.x)+k*2.;g=abs(mod(g,s)-s*.5);return mix(u,toU(vec2(cos(g),sin(g))*r),smoothstep(0.,.35,k));`,
  melt: (a) => `float q=n2(vec2(u.x*${f(a[0], 14)},3.));return u-vec2(0.,q*q*${f(a[1], 0.9)}*k);`,
  shear: (a) => `return u+vec2((u.y-.5)*${f(a[0], 1)}*k,(u.x-.5)*${f(a[1], 0)}*k);`,
  stretch: (a) => `vec2 c=u-.5;return .5+c*mix(vec2(1.),vec2(${f(a[0], 0.1)},${f(a[1], 1)}),k);`,
  zoom: (a) => `return .5+(u-.5)/(1.+${f(a[0], 0.6)}*k);`,
  pulse: (a) => `return .5+(u-.5)/(1.+${f(a[0], 0.25)}*abs(sin(p*PI*${f(a[1], 4)}))*k);`,
  tilt: (a) => `return toU(rot(${f(a[0], 0.3)}*sin(p*PI*2.))*toC(u)/(1.+.5*k));`,
  ribs: (a) => `float q=fract(u.x*${f(a[0], 24)})-.5;return u+vec2(q*${f(a[1], 0.12)}*k,0.);`,
  ribsd: (a) => `float q=fract((u.x+u.y)*${f(a[0], 14)})-.5;return u+vec2(q,-q)*${f(a[1], 0.14)}*k;`,
  tiles: (a) => `return mix(u,fract(u*${f(a[0], 3)}),step(.12,k));`,
  heat: (a) => `return u+vec2(n2(vec2(u.x*18.,u.y*10.+p*14.))-.5,n2(vec2(u.x*12.+5.,u.y*16.+p*18.))-.5)*${f(a[0], 0.09)}*k;`,
  paper: (a) => `vec3 q=voro(u*${f(a[0], 5)});return u+(h2(q.xy)-.5)*.14*k;`,
  flipv: () => `return vec2(u.x,mix(u.y,1.-u.y,step(.3,k)));`,
};

/* Desenfoques: cuerpo de vec4 (sampler2D t, vec2 u, float k). */
const loop = (n, body) => `vec4 s=vec4(0.);float j=h(u*R)-.5;for(int i=0;i<${n};i++){float q=(float(i)+.5+j*.8)/${n}.-.5;${body}}return s/${n}.;`;
const BLURS = {
  zoom: (a) => loop(16, `s+=txm(t,.5+(u-.5)*(1.+q*k*${f(a[0], 0.7)}));`),
  dir: (a) => loop(16, `s+=txm(t,u+dirv(${f(a[0], 0)})*q*k*${f(a[1], 0.3)});`),
  spin: (a) => loop(16, `s+=txm(t,toU(rot(q*k*${f(a[0], 0.8)})*toC(u)));`),
  gauss: (a) => `vec4 s=vec4(0.);float w=0.,j=h(u*R)*6.28;for(int i=0;i<26;i++){float r=sqrt((float(i)+.5)/26.),g=float(i)*2.39996+j;s+=txm(t,u+vec2(cos(g)/asp,sin(g))*r*k*${f(a[0], 0.06)})*(1.2-r);w+=1.2-r;}return s/w;`,
  grainy: (a) => `return txm(t,u+(h2(u*R+p)-.5)*k*${f(a[0], 0.12)});`,
};
const CHROMA = {
  rgb: (a) => `vec2 o=dirv(${f(a[1], 0)})*${f(a[0], 0.03)}*k;vec4 g=S0(t,u,k);return vec4(S0(t,u+o,k).r,g.g,S0(t,u-o,k).b,g.a);`,
  prism: (a) => `vec2 o=(u-.5)*${f(a[0], 0.12)}*k;vec4 g=S0(t,u,k);return vec4(S0(t,u-o,k).r,g.g,S0(t,u+o,k).b,g.a);`,
};

/* Máscaras: cuerpo de float (vec2 u, vec2 c). 0 = B aparece primero, 1 = al final. */
const LIN = (deg) => `(dot(c,dirv(${deg}))/(abs(asp*dirv(${deg}).x)+abs(dirv(${deg}).y))+.5)`;
const MASKS = {
  lin: (a) => `return ${LIN(f(a[0], 0))};`,
  bar: (a) => `return abs(${LIN(f(a[0], 0))}-.5)*2.;`,
  circ: (a) => `return length(c-vec2(${f(a[0], 0)},${f(a[1], 0)}))/(D+length(vec2(${f(a[0], 0)},${f(a[1], 0)})));`,
  oval: () => `return length(c/vec2(asp,1.))*1.4142;`,
  dia: () => `return (abs(c.x)+abs(c.y))/(asp+1.)*2.;`,
  rect: () => `return max(abs(c.x)/asp,abs(c.y))*2.;`,
  cross: () => `return min(abs(c.x)/asp,abs(c.y))*2.;`,
  star: (a) => `c=rot(${f(a[2], 0)}*p)*c;float s=2.*PI/${f(a[0], 5)},g=atan(c.x,-c.y);g=abs(mod(g+s*.5,s)-s*.5);vec2 P1=${f(a[1], 0.42)}*vec2(cos(s*.5),sin(s*.5)),n=normalize(vec2(P1.y,1.-P1.x));return length(c)*dot(vec2(cos(g),sin(g)),n)/n.x*${f(a[1], 0.42)}/D;`,
  poly: (a) => `c=rot(${f(a[1], 0)}*p)*c;float s=2.*PI/${f(a[0], 6)},g=atan(c.x,-c.y);return length(c)*cos(mod(g,s)-s*.5)/D;`,
  heart: () => `c.y-=.06;float g=abs(atan(c.x,-c.y)/PI),d=(13.*g-22.*g*g+10.*g*g*g)/(6.-5.*g);return length(c)/(d+.1)*.3/D;`,
  flake: () => `float g=atan(c.y,c.x);return length(c)/(.3+.7*pow(abs(cos(g*3.)),6.)+.16*pow(abs(cos(g*9.)),4.))*.42/D;`,
  tree: () => `float y=c.y+.62,z=fract(y*3.4)*.16;return clamp(max(abs(c.x)*1.35-y*.5+z*.0+(.16-z)*1.1,abs(y-.62)*.8+.04)/(asp*.72),0.,1.);`,
  clock: (a) => `float g=fract(atan(c.x,-c.y)/(2.*PI)*${f(a[0], 1)}+1.);return ${f(a[1], 1)}>0.?g:1.-g;`,
  fan: (a) => `float g=abs(fract(atan(c.x,-c.y)/(2.*PI)*${f(a[0], 1)}+.5)-.5)*2.;return g;`,
  spiral: (a) => `float t=fract(atan(c.x,-c.y)/(2.*PI)+1.),q=floor(length(c)/D*${f(a[0], 4)}-t)+1.;return clamp((q+t)/(${f(a[0], 4)}+1.),0.,1.);`,
  blinds: (a) => `float q=${LIN(f(a[1], 0))};return fract(q*${f(a[0], 8)}-.0001)*(1.-${f(a[2], 0)})+q*${f(a[2], 0)};`,
  check: (a) => `vec2 q=vec2(u.x*asp,u.y)*${f(a[0], 6)};return mod(floor(q.x)+floor(q.y),2.)*.5+fract(q.x)*.5;`,
  grid: (a) => `vec2 q=vec2(u.x*asp,u.y)*${f(a[0], 9)},g=abs(fract(q)-.5);return h(floor(q))*.75+max(g.x,g.y)*.5;`,
  gridd: (a) => `float n=${f(a[0], 9)};vec2 i=floor(vec2(u.x*asp,u.y)*n)+.5;c=i/n-vec2(asp,1.)*.5;vec2 g=abs(fract(vec2(u.x*asp,u.y)*n)-.5);return clamp(${LIN(f(a[1], 0))}*.75+h(i)*.15+max(g.x,g.y)*.2,0.,1.);`,
  gridc: (a) => `float n=${f(a[0], 9)};vec2 i=floor(vec2(u.x*asp,u.y)*n)+.5;c=i/n-vec2(asp,1.)*.5;return clamp(length(c)/D*.8+h(i)*.2,0.,1.);`,
  noise: (a) => `return clamp((fbm(c*${f(a[0], 5)}+4.)-.22)/.56,0.,1.);`,
  ink: (a) => `vec2 o=vec2(${f(a[1], 0)},${f(a[2], 0)});return clamp(length(c-o)/(D+length(o))*.62+(fbm(c*${f(a[0], 5)}+2.)-.25)*.72,0.,1.);`,
  inkl: (a) => `return clamp(${LIN(f(a[0], 0))}*.65+(fbm(c*${f(a[1], 5)}+2.)-.2)*.6,0.,1.);`,
  drip: (a) => `return clamp((u.y+.8*n2(vec2(u.x*${f(a[0], 12)},1.)))/1.8,0.,1.);`,
  wave: (a) => `vec2 d=dirv(${f(a[0], 0)});return clamp(${LIN(f(a[0], 0))}*.8+.1+sin(dot(c,vec2(-d.y,d.x))*${f(a[1], 14)}+p*6.)*${f(a[2], 0.08)},0.,1.);`,
  vee: (a) => `vec2 d=dirv(${f(a[0], 0)});return (${LIN(f(a[0], 0))}+abs(dot(c,vec2(-d.y,d.x)))*.8)/1.8;`,
  zig: (a) => `vec2 d=dirv(${f(a[0], 0)});return (${LIN(f(a[0], 0))}+abs(fract(dot(c,vec2(-d.y,d.x))*${f(a[1], 6)})-.5)*.3)/1.15;`,
  hex: (a) => `vec2 q=hexid(c*${f(a[0], 9)});return h(q+.5)*.999;`,
  hexc: (a) => `vec2 q=hexid(c*${f(a[0], 9)});return clamp(length(q)/${f(a[0], 9)}/D*.9+length(c*${f(a[0], 9)}-q)*.18,0.,1.);`,
  voro: (a) => `return h(voro(c*${f(a[0], 6)}).xy)*.999;`,
  voroc: (a) => `vec2 q=voro(c*${f(a[0], 6)}).xy;return clamp(length(vc(q))/${f(a[0], 6)}/D*.85+h(q)*.15,0.,1.);`,
  brush: (a) => `float n=${f(a[0], 5)};c=rot(${f(a[1], 0.15)})*c;vec2 q=toU(c*.86);float r=clamp(floor(q.y*n+n2(vec2(q.x*9.,q.y*30.))*.35),0.,n-1.),x=mod(r,2.)<.5?q.x:1.-q.x;return clamp((r+x+n2(vec2(q.x*4.,q.y*90.))*.4)/(n+.4),0.,1.);`,
  tear: (a) => `return clamp(${LIN(f(a[0], 0))}*.86+.07+(fbm(c*9.)-.5)*.2,0.,1.);`,
  dots: (a) => `vec2 q=fract(vec2(u.x*asp,u.y)*${f(a[0], 14)})-.5;return clamp((length(q)*1.2+${LIN(f(a[1], 0))}*1.4)/2.25,0.,1.);`,
  dotsc: (a) => `vec2 q=fract(vec2(u.x*asp,u.y)*${f(a[0], 14)})-.5;return clamp((length(q)*1.2+length(c)/D*1.4)/2.25,0.,1.);`,
  cloud: (a) => `float g=atan(c.y,c.x);return clamp(length(c)/D*.8+(n2(vec2(cos(g),sin(g))*${f(a[0], 4)})-.3)*.3,0.,1.);`,
  burst: (a) => `float g=atan(c.y,c.x);return clamp(length(c)/(1.+.35*(abs(fract(g/(2.*PI)*${f(a[0], 14)})-.5)*2.))/D,0.,1.);`,
  cols: (a) => `float q=floor(u.x*${f(a[0], 14)});return (mix(u.y,1.-u.y,mod(q,2.)*${f(a[1], 0)})+h1(q)*.9)/1.9;`,
  rows: (a) => `float q=floor(u.y*${f(a[0], 14)});return (mix(u.x,1.-u.x,mod(q,2.)*${f(a[1], 0)})+h1(q)*.9)/1.9;`,
  quart: () => `float g=atan(c.x,-c.y)/(2.*PI)+1.;return fract(g*4.);`,
  luma: () => `return clamp(luma(texture(uB,u).rgb)*.7+fbm(c*6.)*.3,0.,1.);`,
  glyph: () => `float s=mix(.02,9.,pow(p,3.2));vec2 q=c/s+.5;return G(0.,q).a>.5?0.:1.;`,
  curve: (a) => `return (${LIN(f(a[0], 0))}+dot(c,c)*${f(a[1], 0.5)})/(1.+D*D*${f(a[1], 0.5)});`,
};

/* Movimientos: cuerpo de vec4 (vec2 u, vec2 c). E es el progreso suavizado. */
const X = 'smoothstep(.42,.58,p)';
const MOVES = {
  xf: () => 'return mix(SA(u),SB(u),E);',
  mid: () => `return mix(SA(u),SB(u),${X});`,
  cut: () => 'return p<.5?SA(u):SB(u);',
  hold: () => 'return mix(SA(u),SB(u),smoothstep(.25,.75,p));',
  // Deslizamientos
  push: (a) => `vec2 d=dirv(${f(a[0], 180)});d=vec2(sign(d.x)*step(.3,abs(d.x)),sign(d.y)*step(.3,abs(d.y)));vec2 q=u-d*E,z=u+d*(1.-E);return ins(q)>.5?SA(q):ins(z)>.5?SB(z):vec4(0.);`,
  slide: (a) => `vec2 d=dirv(${f(a[0], 180)})*1.45;vec2 z=u+d*(1.-E);vec4 b=SB(z)*ins(z);return over(b,sh(SA(u-d*.2*E),1.-.45*E));`,
  reveal: (a) => `vec2 d=dirv(${f(a[0], 180)})*1.45;vec2 z=u-d*E;return over(SA(z)*ins(z),sh(SB(.5+(u-.5)/(1.15-.15*E)),.5+.5*E));`,
  whip: (a) => `vec2 d=dirv(${f(a[0], 180)});vec2 o=-d*3.*E;vec2 q=u+o,z=u+o+d*3.;return p<.5?SA(q):SB(z);`,
  roll: (a) => `float n=5.,ax=${f(a[0], 1)},fm=${f(a[1], 0)};float x=(ax>.5?u.y:u.x)+E*n,i=floor(x);vec2 q=ax>.5?vec2(u.x,fract(x)):vec2(fract(x),u.y);float s=mix(1.,.78,smoothstep(0.,.2,p)*smoothstep(1.,.8,p)*step(.5,fm));vec2 w=.5+(q-.5)/s;if(ins(w)>.5)return mod(i,2.)<.5?SA(w):SB(w);if(i>4.5)return SB(w);vec2 k=ax>.5?q:q.yx;float hole=step(abs(abs(k.x-.5)-.46),.018)*step(abs(fract(k.y*9.)-.5),.25);return vec4(mix(vec3(.04),vec3(.85),hole),1.);`,
  strips: (a) => `float n=${f(a[0], 6)},v1=${f(a[1], 1)};float q=v1>.5?u.x:u.y,i=min(floor(q*n),n-1.),s=mod(i,2.)<.5?1.:-1.;float t=eio(clamp(p*1.5-h1(i)*.5*${f(a[2], 1)},0.,1.));vec2 d=v1>.5?vec2(0.,s):vec2(s,0.);vec2 z=u-d*t,w=u+d*(1.-t);return ins(z)>.5?SA(z):SB(w);`,
  panels: (a) => `float n=${f(a[0], 4)},g=${f(a[1], 0.35)};vec2 q=u;q.x+=(u.y-.5)*g;float i=clamp(floor(q.x*n),0.,n-1.),s=mod(i,2.)<.5?1.:-1.,t=bk(clamp(p*1.7-i/n*.7,0.,1.));vec2 w=u+vec2(0.,s*1.2*(1.-t));float ed=min(fract(q.x*n),1.-fract(q.x*n));float on=ins(w);vec4 b=SB(w);b.rgb=mix(b.rgb,${col(a[2], '#fff')},step(ed,.03)*step(.5,q.x*n)*step(q.x*n,n-.5)*(1.-smoothstep(.85,1.,p)));return over(b*on,SA(u));`,
  split: (a) => `vec2 d=dirv(${f(a[0], 90)});float s=dot(c,d);vec2 q=c-d*sign(s)*E*(abs(asp*d.x)+abs(d.y))*.55;float k=dot(q,d)*sign(s);vec2 w=toU(q);vec4 b=sh(SB(.5+(u-.5)/(1.2-.2*E)),.45+.55*E);return k>0.&&ins(w)>.5?SA(w):b;`,
  splitj: (a) => `vec2 d=dirv(${f(a[0], 90)});float s=dot(c,d);vec2 q=c-d*sign(s)*(1.-E)*(abs(asp*d.x)+abs(d.y))*.55;float k=dot(q,d)*sign(s);vec2 w=toU(q);return k>0.&&ins(w)>.5?SB(w):SA(u);`,
  quad: () => `vec2 s=sign(c),q=c-s*E*vec2(asp,1.)*.5;vec2 w=toU(q);return q.x*s.x>0.&&q.y*s.y>0.&&ins(w)>.5?SA(w):SB(.5+(u-.5)/(1.2-.2*E));`,
  drop: (a) => `vec2 d=dirv(${f(a[0], 90)});vec2 w=u+d*(1.-bnc(p));return over(SB(w)*ins(w),sh(SA(u),1.-.4*p));`,
  fall: (a) => `float t=p*p;vec2 pv=vec2(${f(a[0], -0.5)}*asp,.5);vec2 q=rot(t*${f(a[1], 1.2)})*(c-pv-vec2(0.,t*t*2.2))+pv;vec2 w=toU(q);return over(SA(w)*ins(w),sh(SB(u),.5+.5*E));`,
  swing: () => `float t=(1.-eo(p))*1.7*cos(p*9.);vec2 pv=vec2(0.,-.5-.6*(1.-eo(p*1.4)));vec2 w=toU(rot(t)*(c-pv)+vec2(0.,-.5));return over(SB(w)*ins(w),SA(u));`,
  stretch: (a) => `vec2 d=dirv(${f(a[0], 180)});vec2 o=.5+d*.5;float g=${f(a[1], 9)};vec2 ax=abs(d);vec2 sA=mix(vec2(1.),vec2(1.+g*E),ax),sB=mix(vec2(1.),vec2(1.+g*(1.-E)),ax);vec2 q=o+(u-o)/sA,w=(1.-o)+(u-1.+o)/sB;return mix(SA(q),SB(w),${X});`,
  squeeze: (a) => `vec2 ax=vec2(${f(a[0], 1)},1.-${f(a[0], 1)});float s=max(abs(1.-2.*E),.002);vec2 w=.5+(u-.5)/mix(vec2(1.),vec2(s),ax);return (E<.5?SA(w):SB(w))*ins(w);`,
  squish: (a) => `float q=${f(a[0], 0)}>.5?u.y:u.x;bool isB=q<E;float w=isB?q/max(E,.001):(q-E)/max(1.-E,.001);vec2 z=${f(a[0], 0)}>.5?vec2(u.x,w):vec2(w,u.y);return isB?SB(z):SA(z);`,
  // Cámara
  zin: (a) => `float g=${f(a[0], 2)};return mix(SA(.5+(u-.5)/(1.+g*E)),SB(.5+(u-.5)/mix(1./(1.+g),1.,E)),${X});`,
  zout: (a) => `float g=${f(a[0], 2)};return mix(SA(.5+(u-.5)*(1.+g*E)),SB(.5+(u-.5)*mix(1./(1.+g),1.,E)),${X});`,
  zback: (a) => `float g=${f(a[0], 1.2)};vec2 w=.5+(u-.5)*(1.+g*K);return mix(SA(w),SB(w),${X});`,
  thru: () => `float s=1.-E;vec2 q=.5+(u-.5)/max(s,.001);vec4 a=SA(q)*ins(q);vec2 w=.5+(u-.5)/(1.5-.5*E);return over(a,SB(w));`,
  grow: (a) => `float s=max(${f(a[0], 0)}>.5?bk(p):E,.001);vec2 q=toU(rot(${f(a[1], 0)}*(1.-E))*c/s);return over(SB(q)*ins(q),sh(SA(.5+(u-.5)/(1.+.3*E)),1.-.5*E));`,
  spin: (a) => `float g=${f(a[0], 3.1416)},z=1.+${f(a[1], 0.8)}*K;return mix(SA(toU(rot(g*E)*c/z)),SB(toU(rot(g*(E-1.))*c/z)),${X});`,
  // 3D
  cube: (a) => `vec2 d=dirv(${f(a[0], 180)});bool hz=abs(d.x)>.5;float s=hz?d.x:d.y,L=hz?asp*.5:.5,g=E*PI*.5,z=L+K*${f(a[1], 0.7)};vec4 r=vec4(0.);for(int i=0;i<2;i++){float q=(i==0?g:g-PI*.5)*s;vec3 ct=vec3(0.,0.,z)+(hz?vec3(sin(q)*L,0.,-cos(q)*L):vec3(0.,sin(q)*L,-cos(q)*L));vec3 an=hz?vec3(q,0.,0.):vec3(0.,q,0.);vec4 t=i==0?PA(c,vec2(0.),an,ct):PB(c,vec2(0.),an,ct);if(cos(q)>0.001)r=over(sh(t,.35+.65*cos(q)),r);}return r;`,
  flip: (a) => `float x=${f(a[0], 0)},g=E*PI;bool b=g>PI*.5;if(b)g-=PI;vec3 an=x<.5?vec3(g,0.,0.):x<1.5?vec3(0.,g,0.):vec3(g,g*.35,0.);vec3 tr=vec3(0.,0.,K*${f(a[1], 0.6)});vec4 r=b?PB(c,vec2(0.),an,tr):PA(c,vec2(0.),an,tr);return sh(r,.45+.55*abs(cos(g)));`,
  door: (a) => `float g=E*1.65*${f(a[0], 1)};vec4 r=sh(SB(.5+(u-.5)/(.7+.3*E)),.4+.6*E)*ins(.5+(u-.5)/(.7+.3*E));vec2 q=ray(c,vec2(-asp*.5,0.),vec3(g,0.,0.),vec3(0.));if(ins(q)>.5&&q.x<.5)r=sh(SA(q),1.-.5*E);q=ray(c,vec2(asp*.5,0.),vec3(-g,0.,0.),vec3(0.));if(ins(q)>.5&&q.x>.5)r=sh(SA(q),1.-.5*E);return p>.995?SB(u):r;`,
  book: (a) => `float g=E*PI;vec4 r=u.x<.5?SA(u):SB(u);r=sh(r,1.-.25*K);bool b=g>PI*.5;vec2 q=ray(c,vec2(0.),vec3(b?g-PI:g,0.,0.),vec3(0.));if(ins(q)>.5&&(b?q.x<.5:q.x>.5))r=sh(b?SB(q):SA(q),.5+.5*abs(cos(g)));return r;`,
  orbit: (a) => `float s=${f(a[0], 1)};vec4 x=PA(c,vec2(0.),vec3(-E*1.1*s,0.,0.),vec3(-E*1.9*asp*s,0.,E*2.2)),y=PB(c,vec2(0.),vec3((1.-E)*1.1*s,0.,0.),vec3((1.-E)*1.9*asp*s,0.,(1.-E)*2.2));return over(p<.5?x:y,over(p<.5?y:x,bgd(u)*smoothstep(0.,.2,p)*smoothstep(1.,.8,p)));`,
  tilt: (a) => `vec3 an=vec3(${f(a[0], 0.8)},${f(a[1], 0.3)},${f(a[2], 0)});vec4 r=p<.5?PA(c,vec2(0.),an*K,vec3(0.,0.,K*${f(a[3], 0.9)})):PB(c,vec2(0.),-an*K,vec3(0.,0.,K*${f(a[3], 0.9)}));return over(r,bgd(u)*smoothstep(0.,.15,p)*smoothstep(1.,.85,p));`,
  layback: (a) => `float s=${f(a[0], 1)};vec4 x=PA(c,vec2(0.,.5*s),vec3(0.,-E*1.55*s,0.),vec3(0.,0.,E*.6))*(1.-smoothstep(.8,1.,p));return over(x,sh(SB(u),.4+.6*E));`,
  curl: (a) => `vec2 d=dirv(${f(a[0], 0)});float L=abs(asp*d.x)+abs(d.y),r=.11*L,x=dot(c,d)/1.+L*.5,t=mix(L+.02,-r*PI*1.2,E),k=x-t;vec4 b=sh(SB(u),k>r?1.-.5*exp(-(k-r)*9.)*(1.-E):1.);if(k>r)return b;float th=asin(clamp(k/r,0.,1.));vec4 s=k<0.?SA(u):SA(toU(c+d*(t+r*th-x)));if(k>=0.){vec2 w=toU(c+d*(t+r*th-x));s=ins(w)>.5?sh(s,1.-.5*k/r):b;}float q=k>0.?t+r*(PI-th):t+r*PI-k;vec2 w=toU(c+d*(q-x));if(ins(w)>.5){vec4 z=SA(w);s=vec4(mix(z.rgb,vec3(.93)*z.a,.72)*(k>0.?1.-.35*k/r:.9),z.a);}return s;`,
  foldn: (a) => `float n=${f(a[0], 6)},ax=${f(a[1], 0)};float q=ax>.5?u.y:u.x,o=ax>.5?u.x:u.y;bool isB=q<E;float s=isB?E:1.-E;float w=isB?q/max(E,.001):(q-E)/max(1.-E,.001);float z=abs(fract(w*n*.5)-.5)*2.;float dp=(1.-s)*.5*z;float oo=.5+(o-.5)*(1.+dp);vec2 k=ax>.5?vec2(oo,w):vec2(w,oo);return sh(isB?SB(k):SA(k),1.-(1.-s)*.6*z)*ins(k);`,
  tiles: (a) => `float n=${f(a[0], 6)};vec2 g=vec2(floor(n*asp+.5),n),i=floor(u*g),q=fract(u*g)-.5;vec2 ic=(i+.5)/g;float od=${a[2] === 'r' ? 'h(i)' : a[2] === 'c' ? 'length(toC(ic))/D' : a[2] === 'd' ? '(ic.x+ic.y)*.5' : a[2] === 'y' ? 'ic.y' : 'ic.x'};float t=eio(clamp(p*2.-od,0.,1.)),s=cos(t*PI);float x=${f(a[1], 0)};vec2 w=x<.5?vec2(q.x/max(abs(s),.001),q.y):vec2(q.x,q.y/max(abs(s),.001));if(max(abs(w.x),abs(w.y))>.5)return vec4(0.,0.,0.,1.);w=(i+.5+w)/g;return sh(s>0.?SA(w):SB(w),.4+.6*abs(s));`,
  tilesout: (a) => `float n=${f(a[0], 6)};vec2 g=vec2(floor(n*asp+.5),n),i=floor(u*g),q=fract(u*g)-.5;vec2 ic=(i+.5)/g;float od=${a[1] === 'c' ? 'length(toC(ic))/D' : a[1] === 'y' ? 'ic.y' : a[1] === 'x' ? 'ic.x' : 'h(i)'};float t=eio(clamp(p*1.8-od*.8,0.,1.));q=rot(t*${f(a[2], 2)})*q/max(1.-t,.001);vec4 b=SB(u);if(max(abs(q.x),abs(q.y))>.5)return b;return SA((i+.5+q)/g);`,
  shatter: (a) => `float n=${f(a[0], 6)};vec2 q0=c+vec2(0.,-p*p*${f(a[1], 0.5)});vec3 q=voro(q0*n);vec2 ct=vc(q.xy);float od=h(q.xy)*.4+length(ct/n)/D*.4;float t=clamp(p*1.7-od,0.,1.);t=t*t;vec2 l=rot(t*(h(q.xy+5.)-.5)*5.)*(q0*n-ct)/max(1.-t,.001);vec3 z=voro(ct+l);vec4 b=SB(u);if(t>.995||z.xy!=q.xy)return b;vec4 s=SA(toU((ct+l)/n));s.rgb+=step(z.z,.05)*.55*smoothstep(0.,.12,p)*s.a;return s;`,
  globe: (a) => `float k=smoothstep(0.,.3,p)*smoothstep(1.,.7,p),r=mix(1.3,.42,k),l=length(c)/r;vec4 bg=bgd(u);if(l>1.)return k<.01?(p<.5?SA(u):SB(u)):bg;float z=sqrt(1.-l*l);vec2 s=vec2(atan(c.x/r,z),asin(clamp(c.y/r,-1.,1.)))/PI+.5;float o=eio((p-.2)/.6)*2.;vec2 w=s+vec2(o,0.);bool isB=w.x>=1.5;if(!isB&&w.x>=1.){isB=true;}vec2 q=mix(u,vec2(w.x*1.,w.y),k);vec4 t=isB&&p>.15?SB(mix(u,vec2(w.x-2.,w.y),k)):SA(q);if(p>=.7)t=SB(mix(u,vec2(w.x-2.,w.y),k));return sh(t,mix(1.,.25+.75*z,k));`,
  // Fotos y pantallas
  card: (a) => `vec2 d=dirv(${f(a[0], 180)});float g=${f(a[1], 0.15)},b=${f(a[2], 0.04)},bt=${f(a[3], 0.1)},s=mix(1.,.62,smoothstep(0.,.3,p)*smoothstep(1.,.7,p)),k=smoothstep(0.,.2,p)*smoothstep(1.,.8,p),m=eio((p-.2)/.6);vec2 w=d*vec2(asp,1.)*1.25;vec4 x=fr(rot(g*k-m*g*2.)*(c-w*m),s,b*k,bt*k,0.,vec3(.97)),y=fr(rot(-g*k+(1.-m)*g*2.)*(c+w*(1.-m)),s,b*k,bt*k,1.,vec3(.97));return over(y,over(x,bgd(u)*max(k,step(.001,k))));`,
  cardflip: (a) => `float k=smoothstep(0.,.25,p)*smoothstep(1.,.75,p),g=eio((p-.2)/.6)*PI*${f(a[0], 1)},s=mix(1.,.6,k);bool b=cos(g)<0.;vec2 q=rot(${f(a[1], 0.12)}*k)*c;float w=max(abs(cos(g)),.001);q.x/=w;vec4 r=fr(q,s,.05*k,.1*k,b?1.:0.,vec3(.97));return over(sh(r,.55+.45*w),bgd(u));`,
  fan: (a) => `float k=smoothstep(0.,.25,p)*smoothstep(1.,.78,p),g=eio((p-.15)/.6),z=smoothstep(.72,1.,p);vec4 r=bgd(u);if(p<.02)return SA(u);const int N=5;for(int i=0;i<N;i++){float fi=float(i),an=(fi-2.)*${f(a[0], 0.3)}*smoothstep(0.,1.,clamp(p*3.-fi*.2,0.,1.))*(1.-z);vec2 pv=vec2(0.,1.1);bool last=i==N-1;float s=mix(1.,.5,smoothstep(0.,.3,p));if(last)s=mix(s,1.,z);else s*=1.-z*.4;float isB=mod(fi,2.)<.5&&!last?0.:1.;if(p<.12)isB=0.;vec2 q=rot(an)*(c-pv)+pv;vec4 t=fr(q,s,.035*k,.07*k,isB,vec3(.97));r=over(t,r);}return r;`,
  stack: (a) => `vec4 r=SA(u);const int N=${Math.max(2, Number(a[0]) || 5)};for(int i=0;i<N;i++){float fi=float(i),n=float(N),t=eo(clamp(p*1.35*n-fi*1.,0.,1.)),on=step(fi/n/1.35,p);bool last=i==N-1;float s=last?mix(1.6,1.,t):mix(1.7,.58,t);float g=last?(1.-t)*.4:(h1(fi+2.)-.5)*.7;vec2 o=last?vec2(0.):(vec2(h1(fi+5.),h1(fi+9.))-.5)*vec2(asp,1.)*.55;float z=1.-smoothstep(.85,1.,p);vec4 c1=fr(rot(g)*(c-o),s,.04*z,.07*z,mod(fi+1.,2.)>.5||last?1.:0.,vec3(.97))*on*min(1.,t*3.);r=over(c1,r);}return r;`,
  screens: (a) => `float n=${f(a[0], 3)},k=sin(PI*E),s=mix(1.,n,k);vec2 q=(u-.5)*s+floor(n*.5)+.5+vec2(eio((p-.25)/.5)*2.*${f(a[1], 1)},0.);vec2 i=floor(q),w=fract(q);float gp=.05*k;w=.5+(w-.5)/(1.-gp);float isB=p<.3?0.:p>.7?1.:step(.5,h(i+3.));if(ins(w)<.5)return vec4(${col(a[2], '#0b0d10')},1.);return isB>.5?SB(w):SA(w);`,
  phone: (a) => `float k=smoothstep(0.,.25,p)*smoothstep(1.,.75,p),m=eio((p-.25)/.5);float s=mix(1.,.72,k);vec2 q=rot(${f(a[0], 0)}*k*(1.-2.*m))*c/s;float W=mix(asp*.5,.28,k),r=.06*k;vec2 b=abs(q)-vec2(W,.5)+r;float d=length(max(b,0.))+min(max(b.x,b.y),0.)-r;if(d>.028*k)return bgd(u);if(d>0.)return vec4(vec3(.06),1.);float y=q.y+.5+m*${f(a[1], 1)};vec2 w=vec2(q.x/asp+.5,fract(y));if(${f(a[1], 1)}<.5)return m<.5?SA(w):SB(w);vec4 t=y>=1.?SB(w):SA(w);t.rgb*=1.-step(abs(q.y+.46),.008)*step(abs(q.x),.05)*k;return p>.999?SB(u):t;`,
  nest: (a) => `vec4 r=vec4(0.);const int N=6;float z=E*5.;for(int i=0;i<N;i++){float s=pow(${f(a[0], 0.6)},float(i)-z);if(s<.02)continue;vec2 q=rot(${f(a[1], 0)}*(float(i)-z))*c;vec4 t=fr(q,s,.02*K,0.,i<3?0.:1.,${col(a[2], '#fff')});r=over(t*(i==0?1.:smoothstep(0.,.12,p)),r);}return r;`,
  trail: (a) => `vec2 d=dirv(${f(a[0], 180)});vec4 r=SA(u);for(int i=5;i>=0;i--){float t=eio(clamp(p*1.5-float(i)*.1,0.,1.));vec2 w=u+d*(1.-t)*1.45;r=over(SB(w)*ins(w)*(i==0?1.:.35),r);}return mix(r,SB(u),smoothstep(.85,1.,p));`,
  echo: (a) => `vec4 r=vec4(0.);for(int i=0;i<6;i++){float s=1.+float(i)*${f(a[0], 0.14)}*K;vec2 w=toU(rot(float(i)*${f(a[1], 0)}*K)*c/s);r+=mix(SA(w),SB(w),${X})*(i==0?.4:.12);}return r;`,
  dup: (a) => `vec2 d=dirv(${f(a[0], 0)})*${f(a[1], 0.18)}*K;vec4 a1=mix(SA(u),SB(u),E),b1=mix(SA(u+d),SB(u+d),E),c1=mix(SA(u-d),SB(u-d),E);return (a1*2.+b1+c1)/4.;`,
  crumple: () => `float t=clamp(p*1.6,0.,1.),s=mix(1.,.16,eio(t));vec2 pv=vec2(0.,ei((p-.55)/.45)*1.4);vec2 q=rot(t*3.)*(c-pv)/s;vec3 o=voro(q*7.);float r=mix(2.,.5,eio(t*1.3));vec4 b=SB(u);vec2 w=toU(q+(h2(o.xy)-.5)*.3*t);float in1=step(length(q)+(h(o.xy)-.5)*.1*t,r)*ins(mix(toU(q),w,.0));if(in1<.5)return b;return sh(SA(w),1.-t*(.15+.55*h(o.xy+2.)));`,
  iris: (a) => `float s=2.*PI/${f(a[0], 7)},g=atan(c.y,c.x)+K*1.3;float r=length(c)*cos(mod(g,s)-s*.5)/D,o=abs(1.-2.*E)*1.02;vec4 t=p<.5?SA(u):SB(u);float b=fract(g/s);return r<o?t:vec4(vec3(.05+.09*b),1.);`,
  // Telón: un panel de color tapa A y al irse descubre B
  cover: (a) => {
    const pattern = {
      plain: 'k=C1*(.9+.1*x);',
      plaid: 'vec2 q=c*7.;float s1=step(.5,fract(q.x)),s2=step(.5,fract(q.y));k=mix(C1,C2,(s1+s2)*.5);k*=1.-.12*step(.9,fract(q.x*2.));',
      candy: 'k=mix(C1,C2,step(.5,fract((c.x+c.y)*4.)));',
      velvet: 'k=C1*(.55+.45*sin(abs(c.x)*46.+sin(c.y*3.)*.8));',
      dots: 'k=mix(C1,C2,step(length(fract(c*9.)-.5),.22));',
      knit: 'vec2 q=c*vec2(26.,30.);q.y+=abs(fract(q.x)-.5)*1.2;float z=step(.5,fract(floor(q.y)/8.+.1));k=mix(C1,C2,z*step(.5,fract(floor(q.x)/6.+floor(q.y)/4.)))*(.75+.25*sin(q.y*6.28));',
      snow: 'k=mix(C1,C2,fbm(c*7.)*.8);',
      paper: 'k=C1*(.86+.2*fbm(c*14.));',
      digital: 'k=mix(C1,C2,step(.62,h(floor(c*28.)+floor(p*12.)))*.8);',
      rings: 'k=mix(C1,C2,step(.5,fract(length(c)*8.-p*3.)));',
      rays: 'k=mix(C1,C2,step(.5,fract(atan(c.y,c.x)/PI*9.+p)));',
      bricks: 'vec2 q=c*vec2(6.,12.);q.x+=step(1.,mod(q.y,2.))*.5;vec2 z=abs(fract(q)-.5);k=mix(C1,C2,step(.46,max(z.x*.98,z.y)));',
    }[a[0]] || 'k=C1;';
    const edge = { snow: '+(fbm(c*6.)-.5)*.35', paper: '+(fbm(c*11.)-.5)*.12', digital: '+(h(floor(c*14.))-.5)*.2' }[a[0]] || '';
    const both = a[3] === 'in';
    const pos = both ? 'abs(u.x-.5)*2.' : a[3] === 'c' ? 'length(c)/D' : LIN(f(a[3], 0));
    return `vec3 C1=${col(a[1], '#b3202c')},C2=${col(a[2], '#ffffff')},k;float x=${pos};float y=x${edge};float f1=eio(p/.46)*1.4-.2,f2=eio((p-.54)/.46)*1.4-.2;${both ? 'bool on=p<.5?y>1.-f1:y>f2;' : 'bool on=y<f1&&y>f2;'}if(!on||p<.001||p>.999)return p<.5?SA(u):SB(u);${pattern}vec4 r=vec4(k,1.);vec4 g=G(0.,rot(sin(p*9.)*.12)*c/.52+.5);return over(g,r);`;
  },
  jaws: (a) => `float o=abs(1.-2.*E)*.75;float t=abs(fract(c.x*${f(a[0], 5)})-.5)*.34;float s=c.y<0.?-c.y+t:c.y+.17-t;s=abs(c.y)+(c.y<0.?t:.17-t)-.085;vec4 r=p<.5?SA(u):SB(u);return s<o?r:vec4(${col(a[1], '#101010')}*(s<o+.02?3.:1.),1.);`,
  window: (a) => `float k=smoothstep(0.,.22,p)*smoothstep(1.,.78,p),m=eio((p-.25)/.5);float s=mix(1.,.7,k);vec2 d=dirv(${f(a[0], 180)}),q=c/s;vec2 w=toU(q);vec4 bg=vec4(${col(a[1], '#26323a')}*(.8+.2*u.y),1.);if(ins(w)>.5){vec2 x=w-d*m,y=w+d*(1.-m);return ins(x)>.5?SA(x):SB(y);}if(w.x>-.008&&w.x<1.008&&w.y>-.07*k&&w.y<1.012){float b=0.;for(int i=0;i<3;i++)b+=smoothstep(.012,.009,length((w-vec2(.025+float(i)*.03,-.034))*vec2(asp,1.)));return vec4(mix(vec3(.9),vec3(.95,.4,.35),min(b,1.)),1.);}return bg;`,
};

/* Luz y color: instrucciones sobre vec4 o (color ya mezclado). */
const PK = 'pow(K,1.5)';
const LIGHTS = {
  flash: (a) => `o=mix(o,vec4(${col(a[0])},1.),${f(a[1], 0.95)}*pow(K,${f(a[2], 4)}));`,
  strobe: (a) => `o=mix(o,vec4(${col(a[0])},1.),step(.5,fract(p*${f(a[1], 6)}))*step(.02,K)*smoothstep(0.,.3,K)*${f(a[2], 0.85)});`,
  dip: (a) => `o=mix(o,vec4(${col(a[0], '#000')},1.),smoothstep(.0,.9,K)*${f(a[1], 1)});`,
  leak: (a) => `{float q=fbm(c*1.6+vec2(p*3.,0.));float b=exp(-pow(length(c-vec2(mix(-asp,asp,p)*.8,(q-.5)))*1.5,2.));o.rgb+=(${col(a[0], '#ff8a3c')}*b*1.5+${col(a[1], '#ff3c6e')}*q*.7)*${PK};}`,
  flare: (a) => `{vec2 q=c-vec2(mix(-.8,.8,p)*asp,-.12);float s=exp(-abs(q.y)*42.)*exp(-abs(q.x)*1.2)+.22/(length(q)*9.+.2);o.rgb+=${col(a[0], '#bfe2ff')}*s*${PK}*1.5;for(int i=1;i<5;i++){vec2 z=c+q*float(i)*.32;o.rgb+=hue(float(i)*.2)*.12*smoothstep(.09,.07,length(z))*K;}}`,
  glow: (a) => `o.rgb+=o.rgb*o.rgb*${f(a[0], 2.2)}*${PK}+${col(a[1], '#fff0d0')}*.25*${PK}*${f(a[2], 1)};`,
  neon: (a) => `{float z=clamp(fwidth(luma(o.rgb))*R.y*.02,0.,1.);o.rgb=mix(o.rgb,o.rgb*.15+mix(${col(a[0], '#39f')},${col(a[1], '#f3c')},u.y)*pow(z,.6)*1.8,min(1.,K*1.4));}`,
  neg: () => 'o.rgb=mix(o.rgb,o.a-o.rgb,smoothstep(.2,.8,K));',
  gray: (a) => `o.rgb=mix(o.rgb,vec3(luma(o.rgb)),min(1.,K*1.6)*${f(a[0], 1)});`,
  sepia: () => 'o.rgb=mix(o.rgb,luma(o.rgb)*vec3(1.15,.92,.66),min(1.,K*1.6));',
  duo: (a) => `o.rgb=mix(o.rgb,mix(${col(a[0], '#120038')},${col(a[1], '#ff5')},luma(o.rgb))*o.a,min(1.,K*1.5)*${f(a[2], 0.9)});`,
  poster: (a) => `o.rgb=mix(o.rgb,floor(o.rgb*${f(a[0], 4)}+.5)/${f(a[0], 4)},min(1.,K*1.6));`,
  contrast: (a) => `o.rgb=clamp(mix(o.rgb,(o.rgb-.5*o.a)*${f(a[0], 3)}+.5*o.a,K),0.,1.);`,
  tint: (a) => `o.rgb=mix(o.rgb,${col(a[0])}*(luma(o.rgb)*1.1+.12),min(1.,K*1.3)*${f(a[1], 0.6)});`,
  rainbow: (a) => `o.rgb=mix(o.rgb,o.rgb*.5+hue(length(c)*${f(a[1], 1)}+u.x*.5-p*1.5)*.75,min(1.,K*1.2)*${f(a[0], 0.6)});`,
  scan: (a) => `{float q=${LIN(f(a[1], 0))}-mix(-.1,1.1,E);o.rgb+=${col(a[0], '#8ff')}*(exp(-abs(q)*${f(a[2], 60)})*1.3+exp(-abs(q)*9.)*.35)*min(1.,K*5.);}`,
  ring: (a) => `for(int i=0;i<${Math.max(1, Number(a[1]) || 1)};i++){float q=length(c)/D-(E*1.25-float(i)*.16);o.rgb+=${col(a[0], '#fff')}*exp(-abs(q)*${f(a[2], 38)})*step(0.,E*1.25-float(i)*.16)*min(1.,K*3.);}`,
  rays: (a) => `{float g=atan(c.y,c.x),q=pow(n2(vec2(g*${f(a[1], 6)},p*3.))*n2(vec2(g*${f(a[1], 6)}*2.3,4.-p*2.)),1.2);o.rgb+=${col(a[0], '#fff2c0')}*q*2.4*${PK};}`,
  laser: (a) => `for(int i=0;i<5;i++){float fi=float(i),g=(h1(fi+3.)-.5)*3.+p*(h1(fi)-.5)*5.;vec2 d=dirv(g*57.3);float q=abs(dot(c-vec2(0.,(h1(fi+8.)-.5)*.6),vec2(-d.y,d.x)));o.rgb+=${a[0] === 'multi' ? 'hue(fi*.21)' : col(a[0], '#f33')}*(.004/(q+.003))*K*.8;}`,
  lightning: (a) => `for(int i=0;i<3;i++){float fi=float(i),s=floor(p*14.)+fi*7.;float x=(h1(s)-.5)*asp+(fbm(vec2(u.y*5.,s))-.5)*.9;o.rgb+=${col(a[0], '#bcd4ff')}*(.006/(abs(c.x-x)+.003))*step(.35,h1(s+2.))*K;}`,
  fire: (a) => `{float q=fbm(vec2(c.x*4.,c.y*3.+p*6.))+fbm(vec2(c.x*9.,c.y*6.+p*11.))*.4;float y=(1.-u.y),z=smoothstep(.0,.55,q*1.15-y+K*${f(a[2], 1.3)}-.75);vec3 k=mix(${col(a[0], '#ff3a00')},${col(a[1], '#ffd34a')},z);o=mix(o,vec4(k,1.),z*min(1.,K*2.5));}`,
  fog: (a) => `{float q=fbm(c*${f(a[1], 3)}+vec2(p*2.,p*1.2));o=mix(o,vec4(${col(a[0], '#fff')}*(.82+.18*q),1.),clamp((q-.75+K*1.35)*1.6,0.,1.)*min(1.,K*3.)*${f(a[2], 1)});}`,
  grain: (a) => `o.rgb+=(h(u*R+p*91.)-.5)*${f(a[0], 0.5)}*K*o.a;`,
  static: (a) => `o=mix(o,vec4(vec3(h(floor(u*R*.4)+floor(p*40.))),1.),smoothstep(.35,.95,K)*${f(a[0], 0.85)});`,
  lines: (a) => `o.rgb*=1.-${f(a[0], 0.35)}*min(1.,K*2.)*step(.5,fract(u.y*${f(a[1], 110)}));`,
  vig: (a) => `o.rgb*=1.-smoothstep(.35,1.,length(c)/D)*min(1.,K*2.)*${f(a[0], 0.9)};`,
  film: () => '{float s=floor(p*20.),q=abs(u.x-h1(s));o.rgb*=mix(1.,.75+.4*h1(s+3.),K);o.rgb+=step(q,.0018)*.5*K;vec2 z=h2(vec2(s,2.));o.rgb*=1.-smoothstep(.02,.01,length(c-toC(z)))*K;}',
  bars: (a) => `{float s=floor(p*18.),b=floor(u.y*${f(a[0], 22)}),q=h(vec2(b,s));o.rgb=mix(o.rgb,hue(h(vec2(b,s+4.))),step(1.-K*.3,q)*.75*step(h(vec2(b,s+6.)),u.x)*step(u.x,h(vec2(b,s+6.))+.45));}`,
  cam: () => '{vec2 q=abs(c)-vec2(asp*.42,.4);float z=step(max(q.x,q.y),0.)*step(-.007,max(q.x,q.y))*step(.0,q.x+.09)*step(0.,q.y+.09);z=max(z,step(abs(c.x),.04)*step(abs(c.y),.002)+step(abs(c.y),.04)*step(abs(c.x),.002));o.rgb=mix(o.rgb,vec3(1.),min(1.,z)*min(1.,K*4.));o.rgb=mix(o.rgb,vec3(1.,.15,.1),smoothstep(.016,.012,length(c-vec2(-asp*.37,-.34)))*min(1.,K*4.)*step(.5,fract(p*4.)));}',
  frame: (a) => `{float q=min(min(u.x,1.-u.x)*asp,min(u.y,1.-u.y)),w=${f(a[1], 0.06)}*min(1.,K*2.);o=mix(o,vec4(${col(a[0], '#fff')},1.),step(q,w));}`,
  sketch: (a) => `for(int i=0;i<3;i++){float w=.07+.05*float(i)+n2(vec2((u.x+u.y)*7.,float(i)+floor(p*8.)))*.025;vec2 q=abs(c)-vec2(asp*.5,.5)+w;float s=abs(max(q.x,q.y));float g=fract(atan(c.y,c.x)/(2.*PI)+float(i)*.3);o.rgb=mix(o.rgb,${col(a[0], '#fff')},smoothstep(.006,.002,s)*step(g,K*1.3)*min(1.,K*4.));}`,
  glyph: (a) => `{float n=${f(a[0], 1)},t=p*n,i=min(floor(t),n-1.),q=fract(t);float s=${f(a[1], 0.6)}*(n>1.5?1.25-.35*eo(q*2.):mix(.6,1.15,eo(p)));vec4 g=G(i,c/s+.5);o=over(g*(n>1.5?step(.04,p)*step(p,.97):smoothstep(0.,.18,p)*smoothstep(1.,.8,p)),o);}`,
  glyphx: (a) => `{vec2 z=vec2(mix(-.75,.75,E)*asp*1.15*${f(a[1], 1)},${f(a[2], 0)}+abs(sin(p*PI*5.))*-.06);vec2 q=(c-z)/${f(a[0], 0.7)};q.x*=${f(a[3], 1)};o=over(G(0.,q+.5),o);}`,
  firework: (a) => `for(int i=0;i<${Math.max(1, Number(a[1]) || 6)};i++){float fi=float(i),t=clamp(p*1.5-h1(fi+4.)*.5,0.,1.);if(t<=0.||t>=1.)continue;vec2 q=c-(vec2(h1(fi),h1(fi+11.))-.5)*vec2(asp,1.)*.85;q.y-=t*t*.08;float g=atan(q.y,q.x),s=2.*PI/22.,r=eo(t)*(.2+.2*h1(fi+2.));float ga=(mod(g,s)-s*.5)*length(q);float d=min(length(vec2(ga,length(q)-r)),length(vec2(ga,length(q)-r*.65)));float tr=exp(-abs(ga)*260.)*step(length(q),r)*step(r*.35,length(q))*.6;vec3 k=${a[0] && a[0] !== 'multi' ? col(a[0]) : 'mix(vec3(1.),hue(h1(fi+7.)),.75)'};o.rgb+=k*(.0055/(d+.0025)*.8+tr)*(1.-t)*1.6;o.a=max(o.a,min(1.,.004/(d+.001)));}`,
};

/* Partículas. Args: movimiento, color|multi|g (dibujo), densidad, tamaño. */
const SHAPES = {
  snow: 'a=smoothstep(.5,.05,length(q));',
  flake: '{float g=atan(q.y,q.x),r=length(q);g=abs(mod(g,PI/3.)-PI/6.);vec2 z=r*vec2(cos(g),sin(g));float d=abs(z.x*.5-z.y*.866);float e=abs(abs(z.y-.0)-.0);a=smoothstep(.05,.02,d)*step(r,.48)+smoothstep(.05,.02,abs(r-.28))*step(.0,e)*.6;a=min(a,1.);}',
  confetti: 'q.y*=1.6;q.x/=max(abs(cos(p*14.+rd*30.)),.15);a=step(max(abs(q.x),abs(q.y)),.34);',
  petal: 'q.y/=max(abs(cos(p*8.+rd*20.)),.3);q.x+=q.y*q.y*1.2;a=smoothstep(.5,.4,length(q*vec2(1.,2.)));',
  spark: 'a=clamp(.016/(abs(q.x)*abs(q.y)*9.+.012)-.12,0.,1.)*smoothstep(.5,.1,length(q))*abs(sin(p*18.+rd*40.));',
  heart: 'q*=1.25;q.y=-q.y+.1;{float z=length(q)-.34,w=abs(q.x);a=smoothstep(.02,-.02,q.x*q.x*6.+pow(q.y*2.4-sqrt(w)*1.2,2.)-.62);}',
  bokeh: 'a=smoothstep(.5,.45,length(q))*(.35+.35*smoothstep(.3,.48,length(q)))*(.5+.5*rd);',
  bubble: 'a=smoothstep(.5,.46,length(q))*(.12+.88*smoothstep(.38,.48,length(q)))+smoothstep(.1,.06,length(q+.2))*.8;',
  star: '{float g=atan(q.x,-q.y),s=PI*.4;g=abs(mod(g+s*.5,s)-s*.5);a=smoothstep(.02,-.02,length(q)*(cos(g)+sin(g)*1.4)-.42);}',
  pixel: 'a=step(max(abs(q.x),abs(q.y)),.42);',
  dust: 'a=smoothstep(.3,.0,length(q))*(.4+.6*abs(sin(p*10.+rd*30.)));',
  glyph: '{vec4 g=G(0.,q+.5);a=g.a;gc=g.a>0.?g.rgb/g.a:vec3(0.);}',
  shard: 'q=abs(q);a=step(q.x*1.4+q.y,.42)*(.5+.5*rd);',
};
const particles = (shape, a) => {
  const motion = a[0] || 'fall';
  const n = f(a[2], 7);
  const size = f(a[3], 0.6);
  const additive = ['spark', 'bokeh', 'dust'].includes(shape);
  const colour = shape === 'glyph' ? 'gc' : !a[1] || a[1] === 'multi' ? 'mix(vec3(1.),hue(rd*7.),.72)' : `mix(${col(a[1])},vec3(1.),rd*.25)`;
  const paint = additive ? `o.rgb+=k*a*vis;o.a=max(o.a,a*vis);` : `a*=vis;o=vec4(mix(o.rgb,k,a),max(o.a,a));`;
  const body = `float a=0.;vec3 gc=vec3(1.);${SHAPES[shape]}vec3 k=${colour};${paint}`;
  if (motion === 'burst') {
    return `for(int i=0;i<64;i++){float fi=float(i),rd=h1(fi+.5);float g=h1(fi+20.)*2.*PI,t=eo(p)*(.25+.95*h1(fi+40.));vec2 z=vec2(cos(g),sin(g))*t*1.15*D*1.2+vec2(0.,p*p*.35);float s=${size}*(.09+.1*h1(fi+60.))*7./${n};vec2 q=rot(p*6.*(rd-.5)+rd*6.)*(c-z)/s;if(max(abs(q.x),abs(q.y))>.75)continue;float vis=smoothstep(0.,.08,p)*smoothstep(1.,.65,p);${body}}`;
  }
  const move = {
    fall: 'z.y-=(p*1.5+.3)*(1.+fl*.35);z.x+=sin(p*5.+fl*2.)*.06;',
    rise: 'z.y+=(p*1.5+.3)*(1.+fl*.35);z.x+=sin(p*5.+fl*2.)*.05;',
    left: 'z.x+=p*2.4*(1.+fl*.3);z.y-=p*.4;',
    right: 'z.x-=p*2.4*(1.+fl*.3);z.y-=p*.4;',
    vortex: 'z=rot(p*(5.-fl)-length(c)*2.)*z;z*=1.+(1.-K)*.8;',
    twinkle: '',
    zoom: 'z*=1.7-p*1.1*(1.+fl*.2);',
  }[motion] || '';
  const sweep = motion === 'left' || motion === 'right';
  const vis = sweep
    ? `smoothstep(.55,.15,abs(${motion === 'right' ? 'u.x' : '1.-u.x'}-mix(-.3,1.3,p)))*smoothstep(0.,.12,p)*smoothstep(1.,.88,p)`
    : 'smoothstep(0.,.2,p)*smoothstep(1.,.75,p)';
  return `for(int i=0;i<3;i++){float fl=float(i);vec2 z=c;${move}z=rot(fl*.7+.35)*z*${n}*(1.+fl*.4)+fl*13.7;z.y+=h1(floor(z.x)+fl*31.)*7.;vec2 id=floor(z);float rd=h(id+fl),sz=${size}*(.35+.6*h(id+9.));vec2 q=fract(z)-.5-(h2(id+3.)-.5)*max(0.,1.-sz*.9);q=rot((rd-.5)*5.*(p+.4)${shape === 'glyph' ? '*.35' : ''})*q/sz;float vis=${vis}*step(.3,h(id+21.));if(max(abs(q.x),abs(q.y))<.72){${body}}}`;
};

function parse(recipe) {
  const out = { move: null, mask: null, warps: [], blur: null, chroma: null, lights: [], glyphs: [], soft: 0.02, edge: null, inv: false, ease: null };
  for (const token of recipe.trim().split(/\s+/)) {
    const cut = token.indexOf(':');
    const key = cut < 0 ? token : token.slice(0, cut);
    const args = cut < 0 ? [] : token.slice(cut + 1).split(',');
    if (key === 'soft') out.soft = Math.max(0.001, Number(args[0]) || 0.02);
    else if (key === 'e') out.edge = args;
    else if (key === 'inv') out.inv = true;
    else if (key === 'ease') [out.ease] = args;
    else if (key === 'g') out.glyphs = args.slice(0, 4);
    else if (key.startsWith('m-') && MASKS[key.slice(2)]) out.mask = MASKS[key.slice(2)](args);
    else if (key.startsWith('w-') && WARPS[key.slice(2)]) out.warps.push(WARPS[key.slice(2)](args));
    else if (key.startsWith('s-') && BLURS[key.slice(2)]) out.blur = BLURS[key.slice(2)](args);
    else if (key.startsWith('s-') && CHROMA[key.slice(2)]) out.chroma = CHROMA[key.slice(2)](args);
    else if (key.startsWith('l-') && LIGHTS[key.slice(2)]) out.lights.push(LIGHTS[key.slice(2)](args));
    else if (key.startsWith('p-') && SHAPES[key.slice(2)]) out.lights.push(particles(key.slice(2), args));
    else if (MOVES[key]) out.move = MOVES[key](args);
    else throw new Error(`Pieza de transición desconocida: ${key}`);
  }
  return out;
}

export function buildShader(recipe) {
  const r = parse(recipe);
  const ease = { lin: 'p', out: 'eo(p)', in: 'ei(p)', back: 'bk(p)', bounce: 'bnc(p)' }[r.ease] || 'eio(p)';
  const soft = f(r.soft);
  let comp;
  if (r.mask) {
    const edge = r.edge
      ? `float gl=exp(-pow((m-t)/${f(r.edge[1], 0.03)},2.))*min(1.,K*5.);o.rgb+=${r.edge[0] === 'multi' ? 'hue(m*2.+u.y)' : col(r.edge[0])}*gl;o.a=max(o.a,gl);`
      : '';
    // Con máscara, "move" se aplica a toda la escena solo si la receta lo pide.
    comp = `vec4 CO(vec2 u,vec2 c){float m=clamp(MK(u,c),0.,1.);${r.inv ? 'm=1.-m;' : ''}float s=${soft},t=mix(-s-.002,1.+s+.002,E);float b=1.-smoothstep(t-s,t+s,m);vec4 o=mix(SA(u),SB(u),b);${edge}return o;}`;
  } else {
    comp = `vec4 CO(vec2 u,vec2 c){${r.move || MOVES.mid([])}}`;
  }
  return `${COMMON}
${r.warps.map((body, i) => `vec2 W${i}(vec2 u,float k){${body}}`).join('\n')}
vec2 WP(vec2 u,float k){${r.warps.map((_, i) => `u=W${i}(u,k);`).join('')}return u;}
vec4 S0(sampler2D t,vec2 u,float k){${r.blur || 'return txm(t,u);'}}
vec4 S1(sampler2D t,vec2 u,float k){${r.chroma || 'return S0(t,u,k);'}}
vec4 SA(vec2 u){return S1(uA,WP(u,K),K);}
vec4 SB(vec2 u){return S1(uB,WP(u,K),K);}
${SPACE}
${r.mask ? `float MK(vec2 u,vec2 c){${r.mask}}` : ''}
${comp}
void main(){
 vec2 u=v,c=toC(v);K=sin(PI*p);if(p<=0.||p>=1.)K=0.;D=length(vec2(asp,1.))*.5;E=${ease};
 vec4 o=CO(u,c);
 ${r.lights.join('\n ')}
 O=vec4(clamp(o.rgb,0.,1.),clamp(o.a,0.,1.));
}`;
}

/* ---------- Ejecución ---------- */
let engine = null;

function compile(gl, type, source) {
  const shader = gl.createShader(type);
  gl.shaderSource(shader, source);
  gl.compileShader(shader);
  if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS) && !gl.isContextLost()) {
    throw new Error(gl.getShaderInfoLog(shader) || 'shader no válido');
  }
  return shader;
}

function getEngine() {
  if (engine && !engine.gl.isContextLost()) return engine;
  const canvas = document.createElement('canvas');
  const gl = canvas.getContext('webgl2', { alpha: true, premultipliedAlpha: true, antialias: false, preserveDrawingBuffer: true });
  if (!gl) return null;
  const buffer = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0);
  gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
  const textures = [0, 1, 2].map((unit) => {
    const texture = gl.createTexture();
    gl.activeTexture(gl.TEXTURE0 + unit);
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(4));
    return texture;
  });
  gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
  engine = { canvas, gl, textures, programs: new Map(), glyphKey: null };
  return engine;
}

function getProgram(eng, recipe) {
  if (eng.programs.has(recipe)) return eng.programs.get(recipe);
  const { gl } = eng;
  let entry = null;
  try {
    const program = gl.createProgram();
    gl.attachShader(program, compile(gl, gl.VERTEX_SHADER, VERT));
    gl.attachShader(program, compile(gl, gl.FRAGMENT_SHADER, buildShader(recipe)));
    gl.bindAttribLocation(program, 0, 'a');
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) || 'no enlaza');
    const loc = (name) => gl.getUniformLocation(program, name);
    entry = { program, uA: loc('uA'), uB: loc('uB'), uG: loc('uG'), p: loc('p'), asp: loc('asp'), R: loc('R'), glyphs: parse(recipe).glyphs };
  } catch (error) {
    console.warn('[transiciones] no se pudo preparar', recipe, error.message);
  }
  eng.programs.set(recipe, entry);
  return entry;
}

function loadGlyphs(eng, glyphs) {
  const key = glyphs.join(',');
  if (eng.glyphKey === key) return;
  const sheet = document.createElement('canvas');
  sheet.width = 1024;
  sheet.height = 256;
  const ctx = sheet.getContext('2d');
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  glyphs.forEach((glyph, index) => {
    ctx.font = `900 ${glyph.length > 2 ? 96 : 190}px "Segoe UI Emoji","Apple Color Emoji","Noto Color Emoji","Arial Black",sans-serif`;
    ctx.fillStyle = '#ffffff';
    ctx.shadowColor = 'rgba(0,0,0,.45)';
    ctx.shadowBlur = 10;
    ctx.fillText(glyph, index * 256 + 128, 138, 240);
  });
  eng.gl.activeTexture(eng.gl.TEXTURE2);
  eng.gl.texImage2D(eng.gl.TEXTURE_2D, 0, eng.gl.RGBA, eng.gl.RGBA, eng.gl.UNSIGNED_BYTE, sheet);
  eng.glyphKey = key;
}

/* Devuelve un canvas con la mezcla, o null si no hay WebGL2 / la receta falla
   (quien llama hace entonces un fundido normal). El canvas se reutiliza. */
export function renderTransition(recipe, from, to, progress, width, height) {
  const eng = getEngine();
  if (!eng) return null;
  const entry = getProgram(eng, recipe);
  if (!entry) return null;
  const { gl, canvas } = eng;
  const w = Math.max(2, Math.round(width));
  const h = Math.max(2, Math.round(height));
  if (canvas.width !== w || canvas.height !== h) {
    canvas.width = w;
    canvas.height = h;
  }
  loadGlyphs(eng, entry.glyphs);
  gl.viewport(0, 0, w, h);
  gl.useProgram(entry.program);
  [from, to].forEach((source, unit) => {
    gl.activeTexture(gl.TEXTURE0 + unit);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, source);
  });
  gl.uniform1i(entry.uA, 0);
  gl.uniform1i(entry.uB, 1);
  gl.uniform1i(entry.uG, 2);
  gl.uniform1f(entry.p, Math.max(0, Math.min(1, progress)));
  gl.uniform1f(entry.asp, w / h);
  gl.uniform2f(entry.R, w, h);
  gl.clearColor(0, 0, 0, 0);
  gl.clear(gl.COLOR_BUFFER_BIT);
  gl.drawArrays(gl.TRIANGLES, 0, 3);
  return canvas;
}
