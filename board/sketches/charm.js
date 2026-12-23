// Draws the drafts from charms.js. One hidden WebGL picture, copied into every place that shows a charm.
// Looks: 0 painted wood and iron, 1 cut like a print, and `dots` makes the pixels as large as in the game.
const Charm = (() => {
  const box = document.createElement("canvas"), g = box.getContext("webgl2", { alpha: true, antialias: true, premultipliedAlpha: true, preserveDrawingBuffer: true });
  if (!g) return { ok: false, draw() {} };
  const VS = `#version 300 es
  in vec3 p; in vec3 n; in vec3 sn; in vec3 d; in vec3 e; in float o; in vec3 c; in vec3 u; in float m;
  uniform mat3 R; uniform vec3 top; uniform vec4 at; uniform vec2 eye; uniform float fat;
  out vec3 P, N, D, C, U; flat out vec3 E, F; out float O; flat out float M;
  void main(){ vec3 q = R*(p-top); vec3 s = R*sn; q += s*fat; float w = eye.x/(eye.x+q.z); P=p; N=R*n; F=n; D=d; E=e; O=o; C=c; U=u; M=m;
    gl_Position = vec4((q.xy*w*at.z+at.xy)*vec2(1.,1.), q.z*.12, 1.); gl_Position.x*=eye.y; }`;
  const FS = `#version 300 es
  precision highp float; in vec3 P, N, D, C, U; flat in vec3 E, F; in float O; flat in float M; uniform float ink, look, lit; uniform vec2 mouse; out vec4 col;
  float h(vec3 p){ p=fract(p*.3183+.1); p*=17.; return fract(p.x*p.y*p.z*(p.x+p.y+p.z)); }
  float no(vec3 x){ vec3 i=floor(x), f=fract(x); f=f*f*(3.-2.*f); return mix(mix(mix(h(i),h(i+vec3(1,0,0)),f.x),mix(h(i+vec3(0,1,0)),h(i+vec3(1,1,0)),f.x),f.y),mix(mix(h(i+vec3(0,0,1)),h(i+vec3(1,0,1)),f.x),mix(h(i+vec3(0,1,1)),h(i+vec3(1,1,1)),f.x),f.y),f.z); }
  float b4(vec2 q){ ivec2 i=ivec2(q)&3; int a=i.x^i.y, k=((a&1)<<3)|((i.y&1)<<2)|((a&2))|((i.y&2)>>1); return (float(k)+.5)/16.; }
  void main(){
    if(ink>.5){ col=vec4(.085,.045,.08,1.); return; }
    float big=no(P*7.), mid=no(P*19.), fine=no(P*55.), grain=no(P*vec3(60.,7.,60.));
    vec3 dd = mix(vec3(9.), D, step(.5,E)*step(E,vec3(1.5))), di = mix(vec3(9.), D, step(1.5,E));
    float out_=min(dd.x,min(dd.y,dd.z)), in_=min(di.x,min(di.y,di.z));
    vec3 c = C*(.90+.20*grain)*(.93+.14*h(floor(F*9.)+3.));
    float worn = step(out_, .004+.030*smoothstep(.35,.85,big*.6+mid*.4)*(.4+fine));
    worn = max(worn, step(.80, mid*.55+fine*.25+big*.28)*step(M,.5));
    c = mix(c, U*(.85+.25*grain), worn*(M>.5?.75:.92));
    vec3 L=normalize(vec3(-.45+mouse.x*.5,.75-mouse.y*.3,-.75)), B=normalize(vec3(.7,-.35,-.35));
    float k=max(dot(N,L),0.), f=max(dot(N,B),0.);
    float oc=mix(.30,1.,O*O);
    float t=(b4(gl_FragCoord.xy)-.5);
    float s=k*oc; float q=floor(s*5.+t*.9+.5)/5.;
    vec3 warm=vec3(1.18,1.02,.82), shade=vec3(.30,.20,.36);
    vec3 r=c*(shade*(.65+.55*oc)+warm*q)+c*vec3(.20,.11,.26)*f*oc;
    if(M>.5){ vec3 V=vec3(0,0,-1), H=normalize(L+V); float sp=pow(max(dot(N,H),0.),14.); sp=floor(sp*3.+t*.8+.5)/3.; r+=U*sp*.55*oc*(.5+.7*mid); r*=.92+.2*mid; }
    float dirt=smoothstep(.75,.1,O)*(.35+.65*big); r=mix(r, vec3(.10,.055,.085), dirt*.62);
    r=mix(r, vec3(.10,.05,.08), (1.-smoothstep(.002,.010,in_))*.7);
    if(look>.5){ float l=clamp(q*1.05+f*.1,0.,1.); vec2 z=gl_FragCoord.xy; float a=z.y*.62+z.x*.24+big*7.; float w=abs(fract(a/5.)-.5)*2.; float line=step(w, 1.02-l*1.35); r=mix(c*1.08+.03, vec3(.10,.05,.08), max(line, 1.-smoothstep(.004,.012,in_))); }
    col=vec4(r*lit,1.);
  }`;
  const sh = (t, s) => { const x = g.createShader(t); g.shaderSource(x, s); g.compileShader(x); if (!g.getShaderParameter(x, g.COMPILE_STATUS)) throw g.getShaderInfoLog(x); return x; };
  const pr = g.createProgram(); g.attachShader(pr, sh(g.VERTEX_SHADER, VS)); g.attachShader(pr, sh(g.FRAGMENT_SHADER, FS));
  const NAMES = ["p", "n", "sn", "d", "e", "o", "c", "u", "m"], SIZE = [3, 3, 3, 3, 3, 1, 3, 3, 1]; NAMES.forEach((n, i) => g.bindAttribLocation(pr, i, n)); g.linkProgram(pr);
  const U = {}; for (const n of ["R", "top", "at", "eye", "fat", "ink", "look", "lit", "mouse"]) U[n] = g.getUniformLocation(pr, n);
  const rgb = h => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16) / 255), made = {};
  function make(name) {
    if (made[name]) return made[name];
    const q = CHARMS[name], raw = Uint8Array.from(atob(q.d), c => c.charCodeAt(0)), n = q.n, P = new Int16Array(raw.buffer, 0, n * 9), E = raw.subarray(n * 18, n * 21), M = raw.subarray(n * 21, n * 22), O = raw.subarray(n * 22);
    const all = SIZE.reduce((a, b) => a + b), out = new Float32Array(n * 3 * all), sum = new Map(), nor = [];
    const pt = (t, i) => [P[t * 9 + i * 3] * q.s, P[t * 9 + i * 3 + 1] * q.s, P[t * 9 + i * 3 + 2] * q.s], id = p => p.map(x => Math.round(x * 2000)).join();
    for (let t = 0; t < n; t++) { const [a, b, c] = [0, 1, 2].map(i => pt(t, i)), x = b.map((v, i) => v - a[i]), y = c.map((v, i) => v - a[i]), z = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]], l = Math.hypot(...z) || 1; nor.push([...z.map(v => v / l), l]); for (const p of [a, b, c]) { const k = id(p), s = sum.get(k) || [0, 0, 0]; sum.set(k, s.map((v, i) => v + z[i] / l)); } }
    let w = 0;
    for (let t = 0; t < n; t++) { const p = [0, 1, 2].map(i => pt(t, i)), N = nor[t], [c, u, m] = PAINT[M[t]], C = rgb(c), D = rgb(u); for (let i = 0; i < 3; i++) { const s = sum.get(id(p[i])), l = Math.hypot(...s) || 1, d = [0, 1, 2].map(e => (e + 2) % 3 === i ? N[3] / Math.hypot(...p[(e + 1) % 3].map((v, j) => v - p[e][j])) : 0); out.set([...p[i], N[0], N[1], N[2], ...s.map(v => v / l), ...d, E[t * 3], E[t * 3 + 1], E[t * 3 + 2], O[t * 3 + i] / 255, ...C, ...D, m], w); w += all; } }
    const a = g.createVertexArray(); g.bindVertexArray(a); g.bindBuffer(g.ARRAY_BUFFER, g.createBuffer()); g.bufferData(g.ARRAY_BUFFER, out, g.STATIC_DRAW);
    let at = 0; SIZE.forEach((s, i) => { g.enableVertexAttribArray(i); g.vertexAttribPointer(i, s, g.FLOAT, false, all * 4, at * 4); at += s; });
    return made[name] = { a, n: n * 3, top: q.top, low: q.low };
  }
  // y: turned, x: nodding, z: swinging, in radians. The charm hangs from (px, py), 0 to 1, and one of its metres is `size` of the height.
  function draw(cv, name, o = {}) {
    const { y = 0, x = 0, z = 0, px = .5, py = .05, size = .62, look = 0, dots = 1, lit = 1, mx = 0, my = 0 } = o, W = Math.max(8, Math.round(cv.width / dots)), H = Math.max(8, Math.round(cv.height / dots)), q = make(name);
    if (box.width < W || box.height < H) { box.width = Math.max(box.width, W); box.height = Math.max(box.height, H); }
    g.viewport(0, box.height - H, W, H); g.enable(g.SCISSOR_TEST); g.scissor(0, box.height - H, W, H); g.clearColor(0, 0, 0, 0); g.clear(g.COLOR_BUFFER_BIT | g.DEPTH_BUFFER_BIT); g.enable(g.DEPTH_TEST); g.enable(g.CULL_FACE); g.useProgram(pr); g.bindVertexArray(q.a);
    const [a, b, c, d, e, f] = [Math.cos(y), Math.sin(y), Math.cos(x), Math.sin(x), Math.cos(z), Math.sin(z)];
    const Y = [[a, 0, b], [0, 1, 0], [-b, 0, a]], X = [[1, 0, 0], [0, c, -d], [0, d, c]], Z = [[e, -f, 0], [f, e, 0], [0, 0, 1]], mul = (A, B) => A.map(r => [0, 1, 2].map(j => r[0] * B[0][j] + r[1] * B[1][j] + r[2] * B[2][j])), R = mul(Z, mul(X, Y));
    g.uniformMatrix3fv(U.R, true, R.flat()); g.uniform3fv(U.top, q.top); g.uniform4f(U.at, (px * 2 - 1) * W / H, 1 - py * 2, size * 2, 0); g.uniform2f(U.eye, 5, H / W); g.uniform1f(U.look, look); g.uniform1f(U.lit, lit); g.uniform2f(U.mouse, mx, my);
    g.uniform1f(U.ink, 1); g.uniform1f(U.fat, .0125); g.cullFace(g.BACK); g.drawArrays(g.TRIANGLES, 0, q.n);
    g.uniform1f(U.ink, 0); g.uniform1f(U.fat, 0); g.cullFace(g.FRONT); g.drawArrays(g.TRIANGLES, 0, q.n);
    const k = cv.getContext("2d"); k.clearRect(0, 0, cv.width, cv.height); k.imageSmoothingEnabled = dots === 1; k.drawImage(box, 0, 0, W, H, 0, 0, cv.width, cv.height);
  }
  return { ok: true, draw };
})();
