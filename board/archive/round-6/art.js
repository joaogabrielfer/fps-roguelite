// A tiny software 3D renderer, so the art directions and cover sketches are real low poly models, not descriptions.
// Art.retro(canvas, settings) draws the street in the retro look. Art.boss(canvas, id) puts a boss in that street.
var Art = (function () {
  var S = Math.sin, C = Math.cos, PI = Math.PI;
  function rng(s) { return function () { s = (s * 16807) % 2147483647; return s / 2147483647; }; }
  function hex(h) { return [parseInt(h.slice(1, 3), 16), parseInt(h.slice(3, 5), 16), parseInt(h.slice(5, 7), 16)]; }
  function sub(a, b) { return [a[0] - b[0], a[1] - b[1], a[2] - b[2]]; }
  function dot(a, b) { return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]; }
  function norm(a) { var l = Math.sqrt(dot(a, a)) || 1; return [a[0] / l, a[1] / l, a[2] / l]; }
  function cross(a, b) { return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]; }

  /* ---------- models: a mesh is a list of { p: [3 or 4 points], c: colour, e: glows } ---------- */
  function face(m, p, c, e) { m.push({ p: p, c: typeof c === "string" ? hex(c) : c, e: e || 0 }); }
  function box(m, x, y, z, w, h, d, c, e) {
    var a = x - w / 2, b = x + w / 2, f = z - d / 2, k = z + d / 2, t = y + h;
    face(m, [[a, y, f], [a, t, f], [b, t, f], [b, y, f]], c, e); face(m, [[b, y, k], [b, t, k], [a, t, k], [a, y, k]], c, e);
    face(m, [[a, y, k], [a, t, k], [a, t, f], [a, y, f]], c, e); face(m, [[b, y, f], [b, t, f], [b, t, k], [b, y, k]], c, e);
    face(m, [[a, t, f], [a, t, k], [b, t, k], [b, t, f]], c, e);
  }
  // Rings of points joined into facets. rings: [x, y, z, radiusX, radiusZ]
  function lathe(m, rings, n, cols, wob, r) {
    var P = rings.map(function (g) { var o = []; for (var i = 0; i < n; i++) { var a = i / n * 2 * PI + .2, k = 1 + (r() - .5) * wob; o.push([g[0] + C(a) * g[3] * k, g[1], g[2] + S(a) * g[4] * k]); } return o; });
    for (var j = 0; j < P.length - 1; j++) for (var i = 0; i < n; i++) { var q = (i + 1) % n, c = cols[(i + j * 3) % cols.length]; face(m, [P[j][i], P[j + 1][i], P[j + 1][q]], c); face(m, [P[j][i], P[j + 1][q], P[j][q]], c); }
  }
  function limb(m, a, b, ra, rb, c) {
    var d = norm(sub(b, a)), u = norm(cross(d, Math.abs(d[1]) > .9 ? [1, 0, 0] : [0, 1, 0])), v = cross(d, u), n = 5, A = [], B = [];
    for (var i = 0; i < n; i++) { var t = i / n * 2 * PI, k = [u[0] * C(t) + v[0] * S(t), u[1] * C(t) + v[1] * S(t), u[2] * C(t) + v[2] * S(t)]; A.push([a[0] + k[0] * ra, a[1] + k[1] * ra, a[2] + k[2] * ra]); B.push([b[0] + k[0] * rb, b[1] + k[1] * rb, b[2] + k[2] * rb]); }
    for (i = 0; i < n; i++) { var q = (i + 1) % n; face(m, [A[i], B[i], B[q], A[q]], c); }
    face(m, B.slice(0, 4), c); face(m, [B[0], B[3], B[4]], c);
  }
  function gauss(u, v, a, b, s, t) { return Math.exp(-Math.pow((u - a) / s, 2) - Math.pow((v - b) / t, 2)); }
  // A papier-mache face. It looks towards -z. kind: 0 long nose, 1 wide grin, 2 horned, 3 plain human face
  function mask(m, x, y, z, s, kind, pal, seed) {
    var r = rng(seed * 7919 + 11), nu = 12, nv = 14, P = [], i, j;
    for (j = 0; j <= nv; j++) { P.push([]); for (i = 0; i <= nu; i++) {
      var u = i / nu * 2 - 1, v = j / nv * 2 - 1, w = Math.sqrt(Math.max(0, 1 - v * v * .86)) * (v < 0 ? 1 + v * .22 : 1), h = Math.max(0, 1 - u * u * .92) * .55 * w;
      var au = Math.abs(u), nose = kind === 0 ? .85 : kind === 3 ? .24 : .38;
      h += nose * gauss(u, v, 0, -.02 - (kind === 0 ? .04 : 0), .17, .24) + .2 * gauss(au, v, .45, .47, .3, .11) + .2 * gauss(au, v, .55, -.18, .24, .22) - .22 * gauss(au, v, .42, .24, .2, .14) + .16 * gauss(u, v, 0, -.86, .3, .16) - (kind === 3 ? .02 : .16) * gauss(u, v, 0, -.5, kind === 1 ? .6 : .36, .11);
      var jit = kind === 3 ? .008 : .035; P[j].push([x + (u * w * .8 + (r() - .5) * jit) * s, y + (v * 1.08 + (r() - .5) * jit) * s, z - (h + (r() - .5) * jit) * s]);
    } }
    var ink = hex("#130a14"), grinY = function (u) { return kind === 1 ? -.56 + u * u * .42 : -.52 + u * u * .1; };
    for (j = 0; j < nv; j++) for (i = 0; i < nu; i++) for (var h2 = 0; h2 < 2; h2++) {
      var U = ((i + (h2 ? .67 : .33)) / nu) * 2 - 1, V = ((j + (h2 ? .33 : .67)) / nv) * 2 - 1, A = Math.abs(U), c = pal.skin, wide = kind === 1 ? .62 : .36;
      if (kind === 3) { c = V > .72 ? "#2a1a16" : A > .3 && A < .56 && V > .18 && V < .32 ? "#f3ead8" : A < .3 && V < -.45 && V > -.58 ? "#8a4236" : pal.skin; if (A > .38 && A < .5 && V > .18 && V < .32) c = "#1a1014"; }
      else {
        if (A > .5 && V < -.02 && V > -.38) c = pal.cheek;
        if (V > .4 && V < .55 && A > .18 && A < .75) c = pal.brow;
        if (V > .72 && ((i + j) % 2)) c = pal.brow;
        if (A < .16 && V < .1 && V > -.26) c = pal.nose;
        if (A > .24 && A < .62 && V > .13 && V < .36) c = ink;
        var g = V - grinY(U); if (A < wide && Math.abs(g) < .15) c = pal.lip; if (A < wide - .1 && Math.abs(g) < .075) c = kind === 1 && (i % 2) ? "#f4e7c4" : ink;
      }
      face(m, h2 ? [P[j][i], P[j + 1][i + 1], P[j][i + 1]] : [P[j][i], P[j + 1][i], P[j + 1][i + 1]], c); m[m.length - 1].mk = 1;
    }
    if (kind === 2) [-1, 1].forEach(function (d) { limb(m, [x + d * .42 * s, y + .82 * s, z - .1 * s], [x + d * .85 * s, y + 1.3 * s, z - .15 * s], .16 * s, .1 * s, pal.brow); limb(m, [x + d * .85 * s, y + 1.3 * s, z - .15 * s], [x + d * .72 * s, y + 1.75 * s, z - .2 * s], .1 * s, .015 * s, pal.skin); });
  }
  var PAL = [
    { skin: "#f0dcae", cheek: "#d8402f", brow: "#25507c", nose: "#d8402f", lip: "#b3202c", cloth: ["#b8322e", "#a32a2d", "#c94a34"], trim: "#f2b632" },
    { skin: "#e9a62b", cheek: "#c2352d", brow: "#1e6b5a", nose: "#e9a62b", lip: "#7c1b3b", cloth: ["#1f7a68", "#1a6a5c", "#2b8a70"], trim: "#f0d9a0" },
    { skin: "#4aa08f", cheek: "#e8b33a", brow: "#7a2348", nose: "#d8563a", lip: "#d8402f", cloth: ["#5b2b6b", "#6b3379", "#4e2560"], trim: "#ef8a3c" },
    { skin: "#d9694a", cheek: "#f1c94e", brow: "#2b2050", nose: "#f0dcae", lip: "#2b2050", cloth: ["#d9a03a", "#c78d2f", "#e3b04c"], trim: "#c2352d" }
  ];
  function papangu(m, x, z, s, kind, pi, seed, pose) {
    var r = rng(seed * 104729 + 7), p = PAL[pi], y = function (h) { return h * s; }, L = function (a) { return [x + a[0] * s, a[1] * s, z + a[2] * s]; };
    lathe(m, [[x, 0, z, .52 * s, .46 * s], [x, y(.5), z, .43 * s, .36 * s], [x, y(1.02), z, .33 * s, .27 * s], [x, y(1.4), z, .4 * s, .27 * s], [x, y(1.56), z, .2 * s, .17 * s]], 9, p.cloth, .16, r);
    // Ragged collar, then a hood behind the mask
    for (var i = 0; i < 11; i++) { var a = i / 11 * 2 * PI, b = (i + .5) / 11 * 2 * PI, c = (i + 1) / 11 * 2 * PI; face(m, [L([C(a) * .22, 1.52, S(a) * .2]), L([C(c) * .22, 1.52, S(c) * .2]), L([C(b) * .58, 1.32 + r() * .1, S(b) * .46])], i % 2 ? p.trim : p.brow); }
    lathe(m, [[x, y(1.45), z + .06 * s, .24 * s, .2 * s], [x, y(1.75), z + .08 * s, .33 * s, .26 * s], [x, y(2.05), z + .1 * s, .25 * s, .22 * s], [x, y(2.2), z + .12 * s, .04 * s, .04 * s]], 8, [p.cloth[1]], .08, r);
    mask(m, x, y(1.82), z - .06 * s, .37 * s, kind, p, seed);
    var arms = pose === "whip" ? [[[-.36, 1.38, 0], [-.68, 1.1, -.2], [-.6, .84, -.5]], [[.36, 1.38, 0], [.8, 1.52, -.1], [.98, 1.95, -.15]]] : pose === "up" ? [[[-.36, 1.38, 0], [-.75, 1.62, 0], [-.7, 2.05, -.05]], [[.36, 1.38, 0], [.78, 1.55, 0], [.85, 2, -.05]]] : [[[-.36, 1.38, 0], [-.62, 1.02, -.05], [-.52, .7, -.2]], [[.36, 1.38, 0], [.62, 1.02, -.05], [.52, .7, -.2]]];
    arms.forEach(function (q) { limb(m, L(q[0]), L(q[1]), .13 * s, .13 * s, p.cloth[0]); limb(m, L(q[1]), L(q[2]), .14 * s, .1 * s, p.cloth[2]); var h = q[2]; limb(m, L(h), L([h[0], h[1] + (pose === "idle" ? -.13 : .12), h[2] - .04]), .085 * s, .06 * s, "#efe6d2"); });
    if (pose === "whip") {
      limb(m, L([.98, 1.95, -.15]), L([1.12, 2.35, -.2]), .035 * s, .03 * s, "#5a3420"); var o = [1.12, 2.35, -.2];
      for (i = 1; i <= 16; i++) { var t = i / 16, n = [1.12 + t * 1.1 - Math.pow(t, 3) * .3, 2.35 + S(t * 3.6) * .5 - t * t * 2.55, -.2 - t * .75]; limb(m, L(o), L(n), .03 * s * (1 - t * .6), .03 * s * (1 - t * .7), "#5a3420"); o = n; }
    }
    if (pose !== "up") return; limb(m, L([.85, 2.1, -.05]), L([.85, 2.34, -.05]), .04 * s, .035 * s, "#f0e6cc"); limb(m, L([.85, 2.36, -.05]), L([.85, 2.5, -.05]), .035 * s, .005, [255, 205, 90]); m[m.length - 1].e = m[m.length - 2].e = 1;
  }
  function king(m, x, z, s) {
    var r = rng(77), g = ["#a3222c", "#8c1b2a"], gold = "#e8a93a";
    [[8, 1.6], [6.2, 1.5], [4.6, 1.3]].forEach(function (t, i) { var y = [0, 1.6, 3.1][i]; box(m, x, y * s, z, t[0] * s, t[1] * s, 3.4 * s, i % 2 ? "#5b2b6b" : g[0]); box(m, x, (y + t[1] - .22) * s, z - 1.75 * s, (t[0] + .2) * s, .24 * s, .2 * s, gold); for (var k = 0; k < 9 - i * 2; k++) box(m, x + (k - (8 - i * 2) / 2) * .85 * s, (y + t[1]) * s, z - 1.6 * s, .13 * s, .4 * s, .13 * s, [255, 200, 90], 1); });
    lathe(m, [[x, 4.4 * s, z, 2 * s, 1.4 * s], [x, 6 * s, z, 2.2 * s, 1.5 * s], [x, 7.6 * s, z, 1.7 * s, 1.1 * s], [x, 8 * s, z, .7 * s, .6 * s]], 9, g, .1, r);
    limb(m, [x - 1.6 * s, 7.3 * s, z], [x - 3.4 * s, 6 * s, z - .6 * s], .6 * s, .5 * s, g[0]); limb(m, [x + 1.6 * s, 7.3 * s, z], [x + 3.3 * s, 8.4 * s, z - .6 * s], .6 * s, .5 * s, g[0]);
    limb(m, [x + 3.3 * s, 7.2 * s, z - .7 * s], [x + 3.5 * s, 10.4 * s, z - .7 * s], .12 * s, .12 * s, gold); box(m, x + 3.75 * s, 7.2 * s, z - .7 * s, .7 * s, .3 * s, .14 * s, gold); box(m, x + 3.75 * s, 7.8 * s, z - .7 * s, .5 * s, .24 * s, .14 * s, gold);
    mask(m, x, 9.3 * s, z - .7 * s, 1.55 * s, 1, { skin: "#f1c7a0", cheek: "#d8402f", brow: "#3a1420", nose: "#d8402f", lip: "#8c1b2a" }, 5);
    for (var i = 0; i < 7; i++) { var a = x + (i - 3) * .46 * s; face(m, [[a - .25 * s, 10.7 * s, z - .8 * s], [a, (11.7 + (i % 2 ? 0 : .7)) * s, z - .8 * s], [a + .25 * s, 10.7 * s, z - .8 * s]], gold); }
  }
  function street(m, glow) {
    var r = rng(41), cols = ["#e0a13c", "#3f8f86", "#d3624a", "#c98aa0", "#6b8fc0", "#e3cf98"], i, k;
    for (i = 0; i < 15; i++) for (k = -3; k < 3; k++) { var g = 58 + r() * 16; face(m, [[k * 2, 0, i * 3 + 1], [k * 2, 0, i * 3 + 4], [k * 2 + 2, 0, i * 3 + 4], [k * 2 + 2, 0, i * 3 + 1]], [g * 1.25, g, g * 1.12]); }
    [-1, 1].forEach(function (d) { var z = 2; for (i = 0; i < 9; i++) {
      var w = 3.4 + r() * 1.6, h = 3.1 + r() * 1.3, c = cols[(i * 2 + (d > 0 ? 3 : 0)) % 6], X = d * 7, f = d * 5.02, zc = z + w / 2, wall = function (za, zb, ya, yb, col, e, o) { var q = f - d * (o || .06), p = [[q, ya, za], [q, yb, za], [q, yb, zb], [q, ya, zb]]; face(m, d < 0 ? p : p.reverse(), col, e); };
      box(m, X, 0, zc, 4, h, w, c); box(m, X, h, zc, 4.1, .22, w * .98, "#f0e2bd"); box(m, X, h + .2, zc, 3.9, .5 + (i % 3) * .3, w * .55, c); box(m, X, h + .7 + (i % 3) * .3, zc, 4, .15, w * .62, "#f0e2bd");
      wall(zc - .5, zc + .5, 0, 2.2, "#4b2430"); wall(zc - .7, zc + .7, 2.2, 2.38, "#f0e2bd", 0, .12); var lit = r() > .45; wall(z + .35, z + .35 + w * .18, 1, 2.1, lit ? [255, 196, 96] : "#2a2036", lit ? 1 : 0, .09); wall(z, z + w, 0, .5, "#7d3b46", 0, .04); z += w;
    } });
    for (i = 0; i < 6; i++) for (k = 0; k <= 12; k++) { var t = k / 12, x = -4.9 + t * 9.8, y = 4.3 - S(t * PI) * .8, z2 = 5 + i * 5.5; box(m, x, y, z2, .11, .13, .11, k % 3 === 0 ? [255, 120, 90] : [255, 214, 120], 1); if (glow) glow.push([x, y, z2, k % 3 === 0 ? "255,110,80" : "255,200,100", .55]); }
  }
  function shadow(m, from, to, lx, lz, dark) { for (var i = from; i < to; i++) { var f = m[i]; if (f.e) continue; m.push({ p: f.p.map(function (q) { return [q[0] + lx * q[1], .012, q[2] + lz * q[1]]; }), c: dark, e: 0, sh: 1 }); } }

  /* ---------- drawing ---------- */
  function raster(m, W, H, cam, snap) {
    var F = H / 2 / Math.tan(cam.fov / 2), D = new Float32Array(W * H).fill(1e6), I = new Int32Array(W * H).fill(-1), sy = S(cam.yaw || 0), cy = C(cam.yaw || 0), sp = S(cam.pitch || 0), cp = C(cam.pitch || 0), hor = H * (cam.shift || .5);
    function proj(q) { var a = q[0] - cam.x, b = q[1] - cam.y, c = q[2] - cam.z, x = a * cy - c * sy, z = a * sy + c * cy, y = b * cp - z * sp; z = b * sp + z * cp; var o = [W / 2 + x / z * F, hor - y / z * F, z]; if (snap) { o[0] = Math.round(o[0] / snap) * snap; o[1] = Math.round(o[1] / snap) * snap; } return o; }
    function tri(a, b, c, id) {
      if (a[2] < .15 || b[2] < .15 || c[2] < .15) return; var ar = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]); if (!ar) return;
      var x0 = Math.max(0, Math.floor(Math.min(a[0], b[0], c[0]))), x1 = Math.min(W - 1, Math.ceil(Math.max(a[0], b[0], c[0]))), y0 = Math.max(0, Math.floor(Math.min(a[1], b[1], c[1]))), y1 = Math.min(H - 1, Math.ceil(Math.max(a[1], b[1], c[1])));
      var ia = 1 / a[2], ib = 1 / b[2], ic = 1 / c[2];
      for (var y = y0; y <= y1; y++) for (var x = x0; x <= x1; x++) { var X = x + .5, Y = y + .5, w0 = ((b[0] - X) * (c[1] - Y) - (c[0] - X) * (b[1] - Y)) / ar, w1 = ((c[0] - X) * (a[1] - Y) - (a[0] - X) * (c[1] - Y)) / ar, w2 = 1 - w0 - w1; if (w0 < 0 || w1 < 0 || w2 < 0) continue; var z = 1 / (w0 * ia + w1 * ib + w2 * ic), k = y * W + x; if (z < D[k]) { D[k] = z; I[k] = id; } }
    }
    m.forEach(function (f, i) {
      var p = f.p, n = norm(cross(sub(p[1], p[0]), sub(p[2], p[0]))), v = sub([cam.x, cam.y, cam.z], p[0]); if (dot(n, v) < 0) n = [-n[0], -n[1], -n[2]]; f.n = f.sh ? [0, 1, 0] : n;
      var q = p.map(proj); tri(q[0], q[1], q[2], i); if (q.length === 4) tri(q[0], q[2], q[3], i);
    });
    // World position of a pixel, for spotlights and textures
    function world(k) { var z = D[k], x = ((k % W) + .5 - W / 2) / F * z, y = (hor - Math.floor(k / W) - .5) / F * z, zz = z * cp - y * sp, yy = z * sp + y * cp; return [cam.x + x * cy + zz * sy, cam.y + yy, cam.z - x * sy + zz * cy]; }
    return { D: D, I: I, W: W, H: H, proj: proj, world: world, m: m };
  }
  var BAYER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
  function paint(g, B, st) {
    var im = g.createImageData(B.W, B.H), d = im.data, W = B.W, H = B.H, m = B.m, cache = [], KEY = norm(st.key || [-.55, .75, -.6]), RIM = norm(st.rim || [.3, .35, 1]), N = W * H;
    for (var k = 0; k < N; k++) {
      var i = B.I[k], x = k % W, y = (k / W) | 0, o, z = B.D[k];
      if (i < 0) { var t = y / H; o = st.sky(t, x, y); }
      else {
        var f = m[i], c = f.c, s = cache[i];
        if (!s) { var a = Math.max(0, dot(f.n, KEY)), b = Math.max(0, dot(f.n, RIM)); s = cache[i] = { a: a, b: b, r: st.lit ? [0, 1, 2].map(function (q) { return c[q] * (f.e ? 1.05 : st.amb[q] + a * st.kc[q] + b * st.rc[q]); }) : null }; }
        o = st.px(f, s, z, x, y, k, i);
      }
      d[k * 4] = o[0]; d[k * 4 + 1] = o[1]; d[k * 4 + 2] = o[2]; d[k * 4 + 3] = 255;
    }
    g.putImageData(im, 0, 0);
  }
  function mix(a, b, t) { return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]; }
  function glows(g, B, list, k) { g.save(); g.globalCompositeOperation = "lighter"; list.forEach(function (q) { var p = B.proj(q); if (p[2] < .3) return; var R = q[4] * B.H * k / p[2]; if (R < 1) return; R = Math.min(R, B.H * .11); var px = Math.round(p[0]), py = Math.round(p[1]); if (px >= 0 && py >= 0 && px < B.W && py < B.H && B.D[py * B.W + px] < p[2] - .6) return; var r = g.createRadialGradient(p[0], p[1], 0, p[0], p[1], R); r.addColorStop(0, "rgba(" + q[3] + ",.5)"); r.addColorStop(1, "rgba(" + q[3] + ",0)"); g.fillStyle = r; g.fillRect(p[0] - R, p[1] - R, R * 2, R * 2); }); g.restore(); }

  var STYLE = {
    paper: function (o) { o = o || {}; var fog = o.fog || [104, 42, 78], far = o.far || 34; return { lit: 1, key: o.key, rim: o.rim, amb: o.amb || [.34, .28, .46], kc: o.kc || [.95, .82, .6], rc: o.rc || [.55, .22, .12], sky: o.sky || function (t) { return mix([38, 18, 58], fog, Math.min(1, t * 1.9)); }, px: function (f, s, z) { return mix(s.r, fog, f.e ? Math.min(.3, z / 120) : 1 - Math.exp(-Math.pow(z / far, 1.6))); } }; },
    wood: function (B, o) {
      o = o || {}; var ink = o.ink || [28, 16, 18], paper = o.paper || [238, 222, 190], red = o.red || [196, 48, 36], W = B.W, I = B.I, D = B.D, w = Math.max(1, Math.round(B.H / 360));
      return { key: o.key, sky: function (t, x, y) { return o.plain ? paper : ((y + S(x / 50) * 6) / (B.H / 54) % 1 < .1 + t * .75) ? ink : paper; }, px: function (f, s, z, x, y, k, i) {
        for (var e = 1; e <= w; e++) { var a = k + e, b = k + e * W; if (a < I.length && b < I.length) { if (I[a] !== i && (I[a] < 0 || Math.abs(D[a] - z) > z * .05 || (!f.mk && dot(B.m[I[a]].n, f.n) < .5))) return ink; if (I[b] !== i && (I[b] < 0 || Math.abs(D[b] - z) > z * .05 || (!f.mk && dot(B.m[I[b]].n, f.n) < .5))) return ink; } }
        if (f.e) return paper; if (f.sh) return ink; var c = f.c, lum = (c[0] * .3 + c[1] * .59 + c[2] * .11) / 255, isRed = c[0] > 150 && c[1] < 105, base = isRed ? red : paper; if (lum < .13) return ink;
        var v = .25 + s.a * .95 + lum * .3 - Math.min(.3, z / 90) + (f.n[1] > .8 ? .22 : 0) + (f.mk ? .25 : 0), an = f.n[0] * 1.6 + (f.n[1] > .8 ? 0 : 1.1), p = (x * C(an) + y * S(an) + S((x - y) / 23) * 1.6) / (B.H / 90); p -= Math.floor(p); return p < Math.max(0, Math.min(.92, 1.08 - v)) ? ink : base;
      } };
    },
    // o: step (colour levels), grain (texture strength), fog (distance), tint, bulb (only the candle gives light), drain (grey except red)
    retro: function (B, o) {
      var fog = o.tint || [58, 30, 66], st = o.step, far = o.fog, k0 = B.H / 180, cell = 9;
      return { lit: 1, amb: [.3, .26, .4], kc: [.8, .66, .5], rc: [.35, .15, .1], sky: function (t, x, y) { return q3(mix(o.bulb ? [3, 2, 6] : mix([20, 10, 34], fog, o.thick || 0), fog, Math.min(1, t * 1.8)), x, y); }, px: function (f, s, z, x, y, k) {
        var h = .5, c; if (o.grain) { var p = B.world(k); h = S(Math.floor(p[0] * cell) * 12.9 + Math.floor(p[1] * cell) * 78.2 + Math.floor(p[2] * cell) * 37.7) * 43758.5; h -= Math.floor(h); }
        if (f.v) return q3(f.e ? f.c : [s.r[0] * 1.25, s.r[1] * 1.2, s.r[2] * 1.05], x, y);
        var g = 1 + (h - .5) * o.grain, w = 1 - Math.exp(-Math.pow(z / far, 2)); c = f.e ? f.c : [s.r[0] * g * .93, s.r[1] * g * .93, s.r[2] * g * .93];
        if (o.bulb) { var l = 1.5 * Math.exp(-Math.pow(z / 6, 2)); if (!f.e) c = [f.c[0] * g * l, f.c[1] * g * l * .78, f.c[2] * g * l * .55]; else c = mix(c, fog, Math.min(.9, z / 14)); }
        if (o.drain) { var m = c[0] * .3 + c[1] * .55 + c[2] * .15, red = c[0] > c[1] * 1.9 && c[0] > c[2] * 1.4 && f.c[1] < 90; c = red ? [c[0] * 1.25, c[1] * .5, c[2] * .5] : [m, m, m * 1.04]; }
        return q3(mix(c, fog, w), x, y);
      } };
      function q3(c, x, y) { var b = (BAYER[(y & 3) * 4 + (x & 3)] / 16 - .47) * st * 1.06; return [0, 1, 2].map(function (i) { return Math.round(Math.max(0, Math.min(255, c[i] + b)) / st) * st; }); }
    }
  };

  function scene(glow, far) {
    var m = []; street(m, glow); king(m, .5, far || 34, 1.05); var a = m.length;
    papangu(m, -1.15, 6.2, 1.12, 0, 0, 3, "whip"); papangu(m, -3.6, 11, 1, 1, 1, 8, "up"); papangu(m, 3.1, 13, 1.08, 2, 2, 12, "idle"); papangu(m, -1.3, 16, .95, 0, 3, 21, "up"); papangu(m, 1.4, 18.5, 1, 1, 0, 25, "idle"); papangu(m, -3.4, 20, 1, 2, 1, 31, "idle"); papangu(m, 3.4, 22, 1, 0, 3, 33, "up"); papangu(m, 0, 24, 1, 1, 2, 37, "up");
    shadow(m, a, m.length, .42, .38, [34, 24, 44]);
    if (glow) for (var i = 0; i < 9; i++) glow.push([.5 + (i - 4) * .9, 1.9, 31.8, "255,170,70", 1.1]); return m;
  }
  var CAM = { x: .55, y: 1.55, z: 1.7, fov: 1.05, yaw: -.03, pitch: .05, shift: .55 };
  // The candle on your weapon, drawn close to the camera. level: 0 to 1
  function candle(m, level) {
    var x = CAM.x + .62, y = CAM.y - .52, z = CAM.z + 1.35, h = .06 + level * .34, a = m.length;
    limb(m, [x, y - .3, z], [x, y - .02, z], .13, .13, "#7a4a2a"); limb(m, [x, y - .03, z], [x, y, z], .2, .2, "#b9803c"); limb(m, [x, y, z], [x, y + h, z], .085, .08, "#f3e6c4");
    if (level > .02) { limb(m, [x, y + h + .03, z], [x, y + h + .09, z], .015, .042, [255, 170, 60]); limb(m, [x, y + h + .09, z], [x, y + h + .24, z], .042, .004, [255, 236, 150]); }
    for (var i = a; i < m.length; i++) { m[i].v = 1; if (i >= a + 21) m[i].e = 1; }
  }
  var RES = [180, 270, 360, 540], STEP = [48, 32, 12], WOB = [0, 1, 2.5], GRAIN = [0, .5, 1];
  function retro(cv, o) {
    var H = cv.height = RES[o.res], W = cv.width = Math.round(H * 16 / 9), g = cv.getContext("2d"), m = scene(null, o.king); if (o.candle !== undefined) candle(m, o.candle);
    var B = raster(m, W, H, CAM, WOB[o.wob] * H / 180); o.step = STEP[o.col]; o.grain = GRAIN[o.tex]; o.fog = o.fog || 21; paint(g, B, STYLE.retro(B, o));
  }
  /* ---------- the bosses ---------- */
  function lift(m, from, dy) { for (var i = from; i < m.length; i++) m[i].p = m[i].p.map(function (q) { return [q[0], q[1] + dy, q[2]]; }); }
  function ball(m, x, y, z, r, c) { lathe(m, [[x, y - r, z, .01, .01], [x, y - r * .6, z, r * .8, r * .8], [x, y, z, r, r], [x, y + r * .6, z, r * .8, r * .8], [x, y + r, z, .01, .01]], 7, [c], 0, rng(3)); }
  function drum(m, x, z, s) { lathe(m, [[x, .5 * s, z, .9 * s, .9 * s], [x, 1.7 * s, z, .9 * s, .9 * s], [x, 1.72 * s, z, .02, .02]], 10, ["#a3222c", "#e8c13a"], 0, rng(5)); box(m, x, .1 * s, z, 2 * s, .4 * s, 1.5 * s, "#4a2c22"); }
  var BOSS = {
    BB1: { cam: { y: 1.6, pitch: .27 }, make: function (m) {
      [-3.5, -1.2, 1.2, 3.5].forEach(function (x) { box(m, x, 0, 9.5, .3, 4.6, .3, "#6b3f24"); box(m, x, 0, 11.6, .3, 4.6, .3, "#54301c"); }); limb(m, [-3.5, .4, 9.5], [-1.2, 3.2, 9.5], .1, .1, "#6b3f24"); limb(m, [3.5, .4, 9.5], [1.2, 3.2, 9.5], .1, .1, "#6b3f24");
      box(m, 0, 4.5, 10.5, 7.8, .4, 2.6, "#5b2b6b"); box(m, 0, 4.85, 9.2, 8, .3, .4, "#e8a93a"); for (var i = 0; i < 9; i++) box(m, -3.4 + i * .85, 3.3 + (i % 2) * .35, 9.12, .8, 1.6 - (i % 2) * .35, .06, i % 2 ? "#a3222c" : "#f0dcae"); box(m, 0, 4.9, 12.2, 8, 3.6, .3, "#7c1b3b"); box(m, 0, 8.5, 11.8, 8.6, .3, 1.4, "#e8a93a");
      [-2.4, 0, 2.4].forEach(function (x, k) { var a = m.length; papangu(m, x, 10.6, 1.12, k, [0, 2, 1][k], 40 + k, "up"); lift(m, a, 4.4); var X = x + .95, Y = 7.5, Z = 10.35; limb(m, [X, 6.5, Z], [X, 7.3, Z], .05, .05, "#4a2c22"); lathe(m, [[X, Y - .52, Z, .01, .05], [X, Y - .36, Z, .38, .07], [X, Y, Z, .54, .08], [X, Y + .36, Z, .38, .07], [X, Y + .52, Z, .01, .05]], 8, ["#f4e7c4"], 0, rng(2)); limb(m, [X - .3, Y - .3, Z - .12], [X + .3, Y + .3, Z - .12], .07, .07, "#b3202c"); limb(m, [X + .3, Y - .3, Z - .12], [X - .3, Y + .3, Z - .12], .07, .07, "#b3202c"); });
    } },
    BB2: { cam: { y: 1.7, pitch: .06 }, fog: 24, make: function (m) {
      var r = rng(14); for (var i = -5; i < 5; i++) for (var k = 0; k < 14; k++) { var q = .28 + S(i * 1.3 + k) * .05, w = 60 + ((i + k) & 1) * 14; face(m, [[i, q, k * 1.6 + 2], [i, q, k * 1.6 + 3.6], [i + 1, q, k * 1.6 + 3.6], [i + 1, q, k * 1.6 + 2]], [w * .7, w * 1.7, w * 1.75]); }
      lathe(m, [[0, .2, 9.6, 1.75, 1.75], [0, 1.5, 9.6, 2.2, 2.2], [0, 3, 9.6, 2.2, 2.2], [0, 4.3, 9.6, 1.75, 1.75], [0, 4.32, 9.6, 1.5, 1.5], [0, 4, 9.6, .02, .02]], 13, ["#7a4a2a", "#8d5832", "#6b3f24"], .02, r); [.75, 3.75].forEach(function (y) { lathe(m, [[0, y - .14, 9.6, 2.16, 2.16], [0, y + .14, 9.6, 2.2, 2.2]], 13, ["#e8a93a"], 0, r); });
      mask(m, 0, 2.35, 7.55, 1.3, 1, { skin: "#4aa08f", cheek: "#f1c94e", brow: "#25507c", nose: "#d8563a", lip: "#d8402f" }, 9);
      limb(m, [-2, 2.8, 9.4], [-3.4, 3.6, 8.6], .34, .3, "#8d5832"); limb(m, [-3.4, 3.6, 8.6], [-3.2, 5.1, 8], .3, .24, "#8d5832"); limb(m, [2, 2.6, 9.4], [3.2, 1.7, 8.4], .34, .3, "#8d5832"); limb(m, [3.2, 1.7, 8.4], [2.6, 1.1, 7], .3, .22, "#8d5832");
      ball(m, -3.2, 5.7, 7.9, .55, "#f2b0c0"); [[-1.6, 6.6, 6.5, .3, "#f1c94e"], [1.4, 5.8, 6, .34, "#d8563a"], [2.9, 4.2, 6.6, .3, "#86d9c4"], [-2.3, 1.2, 5.4, .3, "#d8563a"]].forEach(function (b) { ball(m, b[0], b[1], b[2], b[3], b[4]); });
    } },
    BB3: { cam: { y: 1.5, pitch: .06 }, make: function (m) {
      var r = rng(21), fur = ["#6b4026", "#54301c", "#7d4d2c", "#8f3b30", "#5c3520"], x = -.7, z = 7.2;
      [-1, 1].forEach(function (d) { limb(m, [x + d * .75, 0, z - .1], [x + d * .7, 1.3, z], .55, .62, fur[1]); });
      lathe(m, [[x, .8, z, 1, .9], [x, 1.5, z, 1.45, 1.15], [x, 2.5, z, 1.5, 1.1], [x, 3.3, z, 1.05, .8], [x, 3.7, z, .6, .55]], 12, fur, .34, r);
      lathe(m, [[x, 3.4, z - .3, .6, .55], [x, 3.9, z - .35, .85, .75], [x, 4.4, z - .3, .75, .65], [x, 4.75, z - .25, .2, .2]], 9, ["#8a5532", "#7a4a2a"], .1, r); limb(m, [x, 3.82, z - .9], [x, 3.72, z - 1.55], .42, .28, "#d9b98a"); limb(m, [x, 3.86, z - 1.5], [x, 3.84, z - 1.66], .14, .1, "#130a14"); box(m, x, 3.42, z - 1.35, .5, .1, .3, "#b3202c");
      [-1, 1].forEach(function (d) { limb(m, [x + d * .55, 4.45, z - .3], [x + d * .8, 4.98, z - .3], .26, .2, "#6b4026"); box(m, x + d * .36, 4.08, z - 1.06, .2, .2, .1, "#f4e7c4"); box(m, x + d * .36, 4.12, z - 1.13, .1, .11, .06, "#130a14"); });
      limb(m, [x - 1.2, 3, z], [x - 2.2, 3.3, z - .7], .5, .42, fur[0]); limb(m, [x - 2.2, 3.3, z - .7], [x - 2.1, 4.4, z - 1.2], .42, .36, fur[2]); limb(m, [x + 1.2, 2.9, z], [x + 1.7, 1.9, z - .8], .5, .42, fur[0]); limb(m, [x + 1.7, 1.9, z - .8], [x + 1.2, 1.6, z - 1.7], .4, .34, fur[2]);
      for (var k = -1; k < 3; k++) limb(m, [x - 2.1 + k * .16 - .1, 4.4, z - 1.4], [x - 2.1 + k * .2 - .1, 4.8, z - 1.65], .07, .01, "#f4e7c4");
      papangu(m, 2.75, 7.6, 1.12, 0, 3, 13, "up"); var o = [3.6, 2.1, 7.4]; for (k = 1; k <= 9; k++) { var t = k / 9, n = [3.6 + (x + .5 - 3.6) * t, 2.1 + 1.3 * t - S(t * PI) * .8, 7.4 + (z - .6 - 7.4) * t]; limb(m, o, n, .055, .055, "#e8d5a0"); o = n; } lathe(m, [[x, 3.25, z - .1, .95, .8], [x, 3.5, z - .15, .85, .75]], 10, ["#e8a93a"], 0, r);
    } },
    BB4: { cam: { y: 1.5, pitch: .13 }, make: function (m) { papangu(m, -.9, 10.4, 2.75, 0, 0, 3, "whip"); papangu(m, 1.05, 4.5, .92, 0, 0, 3, "whip"); } },
    BB5: { cam: { y: 3, pitch: -.08 }, make: function (m) {
      var r = rng(8), n = 0; for (var k = 0; k < 6; k++) for (var i = -3; i <= 3; i++) { var x = i * 1.12 + (k % 2 ? .5 : 0) + (r() - .5) * .3, z = 7 + k * 1.35 + Math.abs(i) * .25; if (k === 2 && i === 0) continue; papangu(m, x, z, .86 + r() * .16, Math.floor(r() * 3), Math.floor(r() * 4), 60 + n++, r() > .45 ? "up" : "idle"); }
      limb(m, [.4, 0, 9.4], [.4, 6.1, 9.4], .07, .06, "#4a2c22"); face(m, [[.45, 6, 9.4], [.45, 4, 9.4], [3.1, 4.3, 9.2], [3.3, 6.2, 9.2]], "#1f7a68"); face(m, [[.45, 5.35, 9.36], [.45, 4.7, 9.36], [3.15, 4.95, 9.16], [3.2, 5.55, 9.16]], "#e8a93a");
      var o = null; for (i = 0; i <= 26; i++) { var a = PI + i / 26 * PI, q = [C(a) * 4.6, 1 + S(i * 1.9) * .1, 10.4 + S(a) * 4.3]; if (o) limb(m, o, q, .11, .11, i % 2 ? "#f4e7c4" : "#d8402f"); o = q; }
    } },
    BB6: { cam: { y: 1.5, pitch: .2, z: -1 }, make: function (m) {
      var z = 10.5, c = "#e3cf98"; [[-1.9, -1], [1.9, -1], [-1.9, 1], [1.9, 1]].forEach(function (d, i) { var f = i === 1 ? -1.1 : 0, up = i === 1 ? .7 : 0; limb(m, [d[0], 2.3, z + d[1]], [d[0] * 1.35, 1.25 + up, z + d[1] + f * .6], .3, .24, "#6b3f24"); limb(m, [d[0] * 1.35, 1.25 + up, z + d[1] + f * .6], [d[0] * 1.25, up, z + d[1] + f], .24, .34, "#6b3f24"); });
      box(m, 0, 2.2, z, 5.6, 3.3, 3, c); box(m, 0, 2.05, z, 6, .3, 3.3, "#7d3b46"); box(m, 0, 5.5, z, 6.1, .3, 3.5, "#f0e2bd");
      var f = z - 1.75; face(m, [[-3.1, 5.8, f], [0, 7.3, f], [3.1, 5.8, f]], "#b8322e"); face(m, [[-3.1, 5.8, f], [0, 7.3, f], [0, 7.3, z + 1.7], [-3.1, 5.8, z + 1.7]], "#8c1b2a"); face(m, [[3.1, 5.8, f], [0, 7.3, f], [0, 7.3, z + 1.7], [3.1, 5.8, z + 1.7]], "#8c1b2a");
      [-1.9, 1.9].forEach(function (x) { box(m, x, 3.5, z - 1.53, 1.1, 1.35, .08, "#f0e2bd"); box(m, x, 3.6, z - 1.58, .84, 1.12, .08, [255, 196, 96], 1); box(m, x, 3.6, z - 1.64, .08, 1.12, .06, "#7d3b46"); });
      box(m, 0, 2.3, z - 1.56, 1.9, 2.75, .1, "#4b2430"); mask(m, 0, 3.75, z - 1.6, 1.08, 1, { skin: "#f1c7a0", cheek: "#d8402f", brow: "#3a1420", nose: "#d8402f", lip: "#3a1420" }, 17); [-1, 1].forEach(function (d) { limb(m, [0, 3.5, z - 2.35], [d * .95, 3.75, z - 2.1], .17, .03, "#3a1420"); });
      lathe(m, [[0, 7, z - .6, 2.1, 1.7], [0, 7.14, z - .6, 2.1, 1.7], [0, 7.16, z - .6, 1.15, 1], [0, 8.3, z - .6, 1, .85], [0, 8.32, z - .6, .02, .02]], 11, ["#efe6d2"], 0, rng(4)); lathe(m, [[0, 7.2, z - .6, 1.2, 1.05], [0, 7.5, z - .6, 1.17, 1.02]], 11, ["#3a1420"], 0, rng(4));
      box(m, 3.9, 0, 8.6, 1.7, 1.4, .5, "#d3624a"); box(m, -4, 0, 7.6, 1.5, 2.8, .5, "#6b8fc0"); box(m, -4, 2.8, 7.6, 1.6, .16, .6, "#f0e2bd"); box(m, 3.9, 1.4, 8.6, 1.8, .14, .6, "#f0e2bd");
    } },
    BB7: { cam: { y: 1.5, pitch: .2 }, fog: 34, make: function (m) { king(m, 0, 16.5, .92); drum(m, -3.3, 8.2, 1); drum(m, 3.3, 8.6, 1); drum(m, -4, 12.6, 1); drum(m, 4, 12.9, 1); papangu(m, -2.3, 7.2, .95, 2, 2, 71, "up"); papangu(m, 2.2, 7.6, .95, 1, 1, 72, "up"); } }
  };
  function boss(cv, id) {
    var H = cv.height = 540, W = cv.width = 720, g = cv.getContext("2d"), b = BOSS[id], m = [], k; street(m, null); var a = m.length; b.make(m); shadow(m, a, m.length, .3, .28, [34, 24, 44]);
    var cam = { x: 0, y: 1.5, z: 0, fov: .98, yaw: 0, pitch: .1, shift: .5 }; for (k in b.cam) cam[k] = b.cam[k];
    var B = raster(m, W, H, cam, 1); paint(g, B, STYLE.retro(B, { step: STEP[1], grain: GRAIN[1], fog: b.fog || 27 }));
  }
  return { retro: retro, boss: boss };
})();
