// Round 4: a first-person mock of the game. Candle level and minute drive everything on it.
var Scenes = (function () {
  var W = 960, H = 540;
  function rng(seed) { return function () { seed = (seed * 16807) % 2147483647; return seed / 2147483647; }; }
  function grad(c, x0, y0, x1, y1, st) { var g = c.createLinearGradient(x0, y0, x1, y1); st.forEach(function (s, i) { g.addColorStop(i / (st.length - 1), s); }); return g; }
  function glow(c, x, y, r, col) { var g = c.createRadialGradient(x, y, 0, x, y, r); g.addColorStop(0, col); g.addColorStop(1, "rgba(0,0,0,0)"); c.fillStyle = g; c.fillRect(x - r, y - r, r * 2, r * 2); }
  function poly(c, p, f) { c.beginPath(); p.forEach(function (q, i) { i ? c.lineTo(q[0], q[1]) : c.moveTo(q[0], q[1]); }); c.closePath(); c.fillStyle = f; c.fill(); }
  function line(c, p, s, w) { c.beginPath(); p.forEach(function (q, i) { i ? c.lineTo(q[0], q[1]) : c.moveTo(q[0], q[1]); }); c.strokeStyle = s; c.lineWidth = w; c.stroke(); }
  function rect(c, x, y, w, h, f) { c.fillStyle = f; c.fillRect(x, y, w, h); }
  function circ(c, x, y, r, f) { c.beginPath(); c.arc(x, y, r, 0, 7); c.fillStyle = f; c.fill(); }
  function oval(c, x, y, a, b, r, f) { c.beginPath(); c.ellipse(x, y, a, b, r, 0, 7); c.fillStyle = f; c.fill(); }
  function at(c, x, y, r, s, fn) { c.save(); c.translate(x, y); c.rotate(r); c.scale(s, s); fn(); c.restore(); }
  function drips(c, r, x, y, w, n, len, col) { for (var i = 0; i < n; i++) { var X = x + r() * w, l = len * (.3 + r() * .9), k = 3 + r() * 6; rect(c, X, y, k, l, col); circ(c, X + k / 2, y + l, k * .75, col); } }
  function splat(c, r, x, y, s, col) { circ(c, x, y, s, col); for (var i = 0; i < 13; i++) { var a = r() * 6.3, d = s * (.8 + r() * 1.5); circ(c, x + Math.cos(a) * d, y + Math.sin(a) * d * .6, s * (.1 + r() * .3), col); } }
  function teeth(c, x, y, w, h, n, col) { for (var i = 0; i < n; i++) poly(c, [[x + i * w / n, y], [x + (i + .86) * w / n, y], [x + (i + .7) * w / n, y + h], [x + (i + .2) * w / n, y + h]], col); }

  // The crowd: hunched silhouettes with lit eyes.
  function crowd(c, r, y, n, h, body, eye) {
    for (var i = 0; i < n; i++) {
      var x = (i + r()) / n * W, k = h * (.75 + r() * .6), lean = (r() - .5) * .5;
      at(c, x, y, lean, k / 100, function () {
        poly(c, [[-26, 60], [-22, -20], [-8, -44], [14, -40], [26, -14], [30, 60]], body); rect(c, -14, -78, 32, 36, body);
        if (r() < .45) poly(c, [[-14, -78], [-22, -112], [0, -84], [8, -118], [18, -78]], body);
        line(c, [[20, -20], [48 + r() * 14, -52 - r() * 50]], body, 11); if (r() < .5) line(c, [[-18, -20], [-46, -60 - r() * 30]], body, 11);
        rect(c, -8, -66, 7, 7, eye); rect(c, 6, -66, 7, 7, eye);
      });
    }
  }
  // Giant rotten carnival puppet.
  function puppet(c, r, x, y, s, a, skin, cloth, hat) {
    at(c, x, y, a, s, function () {
      poly(c, [[-66, 46], [66, 46], [118, 300], [-118, 300]], cloth);
      for (var k = 0; k < 7; k++) poly(c, [[-66 + k * 20, 46], [-56 + k * 20, 46], [-84 + k * 34, 300], [-100 + k * 34, 300]], "rgba(0,0,0,.32)");
      line(c, [[-62, 66], [-136, 36], [-164, -46]], cloth, 30); line(c, [[62, 66], [140, 110], [184, 70]], cloth, 30);
      circ(c, -166, -56, 20, skin); circ(c, 190, 62, 20, skin);
      oval(c, 0, -22, 82, 90, 0, skin); poly(c, [[20, -110], [82, -70], [82, 0], [44, 20], [30, -30], [50, -62]], "#5E0F1C"); poly(c, [[44, -86], [76, -58], [74, -20], [56, -22], [60, -58]], "#93202B");
      oval(c, -32, -38, 22, 24, 0, "#0B0710"); oval(c, 32, -38, 22, 24, 0, "#0B0710"); circ(c, -29, -36, 7, "#FFD98A"); circ(c, 35, -36, 7, "#FFD98A");
      c.beginPath(); c.arc(0, 6, 50, .05, 3.09); c.closePath(); c.fillStyle = "#1A050B"; c.fill(); teeth(c, -45, 8, 90, 18, 9, "#E3D6B4"); drips(c, r, -44, 34, 84, 7, 60, "#7A1226");
      line(c, [[-60, -86], [-36, -66], [-48, -48], [-22, -18]], "#2A1A14", 4); line(c, [[-8, 14], [-14, -8], [2, -24]], "#2A1A14", 4);
      poly(c, [[-86, -88], [86, -88], [58, -122], [-58, -122]], hat); for (k = -2; k < 3; k++) oval(c, k * 25, -154 + Math.abs(k) * 11, 9, 44 - (k === 1 ? 20 : 0), k * .3, k % 2 ? "#8A5A14" : hat);
    });
  }

  // The avenue, drawn once. Vanishing point at (480, 226).
  function avenue(c) {
    var r = rng(4242), vx = 480, vy = 226;
    rect(c, 0, 0, W, H, grad(c, 0, 0, 0, 330, ["#140A22", "#3E1A4C", "#94342F", "#F08B2C"]));
    rect(c, 0, vy + 6, W, H, "#1A0E22");
    for (var s = 0; s < 2; s++) for (var d = 0; d < 7; d++) {
      var a = 1 / (1 + d * .75), b = 1 / (1 + (d + 1) * .75), k = s ? 1 : -1, x0 = vx + k * 620 * a, x1 = vx + k * 620 * b, top = 1.0 + r() * .5;
      poly(c, [[x0, vy - 330 * a * top], [x1, vy - 330 * b * top], [x1, vy + 200 * b], [x0, vy + 200 * a]], d % 2 ? "#1D0F28" : "#2A1536");
      for (var i = 0; i < 4; i++) for (var j = 0; j < 3; j++) if (r() < .42) { var q = .16 + j * .3, p = a + (b - a) * q, x = x0 + (x1 - x0) * q, y = vy - (300 - i * 74) * p; rect(c, x - 13 * p, y, 26 * p, 40 * p, "#E89A2B"); }
      // grandstand full of people
      for (i = 0; i < 3; i++) poly(c, [[x0 - k * 60 * a * i, vy + (150 - i * 34) * a], [x1 - k * 60 * b * i, vy + (150 - i * 34) * b], [x1 - k * 60 * b * i, vy + (190 - i * 34) * b], [x0 - k * 60 * a * i, vy + (190 - i * 34) * a]], ["#4B1A2A", "#5E2432", "#3A1424"][i]);
      for (i = 0; i < 9; i++) { q = r(); p = a + (b - a) * q; x = x0 + (x1 - x0) * q - k * r() * 90 * p; y = vy + (120 - r() * 50) * p; rect(c, x - 9 * p, y - 24 * p, 18 * p, 34 * p, "#0D0614"); rect(c, x - 5 * p, y - 18 * p, 4 * p, 4 * p, "#F2A516"); rect(c, x + 2 * p, y - 18 * p, 4 * p, 4 * p, "#F2A516"); }
    }
    poly(c, [[vx - 40, vy + 14], [vx + 40, vy + 14], [1060, H], [-100, H]], "#2B1A33");
    for (i = 0; i < 9; i++) { var u = Math.pow((i + 1) / 9, 2); line(c, [[vx - 40 - u * 540, vy + 16 + u * 300], [vx + 40 + u * 540, vy + 16 + u * 300]], "#3C2546", 1 + u * 7); }
    for (i = 0; i < 8; i++) { u = r(); oval(c, vx + (r() - .5) * 900 * u, vy + 40 + u * 270, 100 * u + 10, 15 * u + 2, 0, i % 3 ? "#7A1226" : "#B5611F"); }
    for (var f = 0; f < 4; f++) { p = 1 / (1 + f * .9); for (i = 0; i <= 14; i++) { x = vx + (i - 7) * 100 * p; y = vy - 214 * p + Math.pow((i - 7) / 7, 2) * -40 * p + Math.sin(i * 2) * 5; if (r() < .85) poly(c, [[x, y], [x + 62 * p, y + 4], [x + 28 * p, y + (54 + r() * 30) * p]], ["#A2283B", "#B87A1D", "#53406B", "#B5A684"][i % 4]); } }
  }

  // The King on his float. scale 0.12 is the horizon, 1 fills the street.
  function king(c, s) {
    var r = rng(77);
    glow(c, 480, 236 - 60 * s, 90 + 330 * s, "rgba(255,170,60,.65)");
    at(c, 480, 236 + 40 * s, 0, s, function () {
      poly(c, [[-230, 60], [230, 60], [196, 190], [-196, 190]], "#4A1424"); teeth(c, -200, 64, 400, 46, 13, "#E3D6B4"); poly(c, [[-250, 60], [250, 60], [214, 18], [-214, 18]], "#B87A1D");
      poly(c, [[-150, 30], [-176, -110], [-92, -196], [92, -196], [176, -110], [150, 30]], "#7A1226"); for (var i = 0; i < 6; i++) poly(c, [[-130 + i * 46, 30], [-112 + i * 46, 30], [-64 + i * 24, -190], [-72 + i * 24, -190]], "rgba(0,0,0,.28)");
      c.lineCap = "round"; line(c, [[-140, -120], [-236, -60], [-262, -178]], "#7A1226", 52); line(c, [[140, -120], [236, -70], [268, -168]], "#7A1226", 52); circ(c, -264, -192, 32, "#C9B892"); circ(c, 270, -182, 32, "#C9B892"); line(c, [[272, -60], [272, -330]], "#B87A1D", 13); circ(c, 272, -340, 25, "#E3D6B4");
      oval(c, 0, -262, 98, 108, 0, "#C9B892"); poly(c, [[26, -364], [98, -300], [94, -226], [52, -206], [36, -270], [58, -306]], "#5E0F1C");
      oval(c, -38, -282, 27, 30, 0, "#0B0710"); oval(c, 38, -282, 27, 30, 0, "#0B0710"); circ(c, -38, -278, 10, "#FFD98A"); circ(c, 38, -278, 10, "#FFD98A");
      c.beginPath(); c.arc(0, -236, 62, .04, 3.1); c.closePath(); c.fillStyle = "#1A050B"; c.fill(); teeth(c, -56, -235, 112, 25, 10, "#F1EAD2"); drips(c, r, -50, -200, 100, 8, 80, "#8E1526");
      rect(c, -98, -384, 196, 32, "#D9A02B"); for (i = 0; i < 7; i++) poly(c, [[-98 + i * 28, -382], [-70 + i * 28, -382], [-84 + i * 28, -440 - (i === 3 ? 34 : 0)]], i % 2 ? "#F1EAD2" : "#D9A02B");
    });
  }

  // The player's hands, shotgun and, for CB1, the candle.
  function gun(c, bob, candle) {
    at(c, bob * 5, Math.abs(bob) * 7, 0, 1, function () {
      poly(c, [[600, 560], [520, 372], [562, 356], [700, 560]], "#4A5560"); poly(c, [[528, 372], [562, 356], [576, 380], [544, 398]], "#8A95A1");
      poly(c, [[646, 560], [544, 366], [586, 350], [770, 560]], "#7C8894"); poly(c, [[660, 560], [556, 366], [566, 362], [690, 560]], "#B4BEC8");
      oval(c, 541, 366, 21, 17, -.4, "#120D14"); oval(c, 566, 355, 21, 17, -.4, "#120D14");
      poly(c, [[600, 470], [688, 432], [744, 510], [640, 560]], "#8B5330"); for (var i = 0; i < 5; i++) line(c, [[612 + i * 9, 482 + i * 15], [696 + i * 10, 446 + i * 14]], "#5E351D", 5);
      poly(c, [[560, 560], [584, 494], [628, 470], [668, 486], [650, 560]], "#3B1C2C"); [[596, 488], [618, 476], [642, 474]].forEach(function (p) { oval(c, p[0], p[1], 15, 24, .5, "#54293C"); });
      if (candle !== null) {
        var h = 18 + candle * 128, x = 716, y = 446; poly(c, [[x - 40, y + 18], [x + 44, y - 6], [x + 52, y + 18], [x - 28, y + 46]], "#B87A1D");
        rect(c, x - 21, y - h, 46, h + 10, "#F0DDA8"); rect(c, x + 9, y - h, 16, h + 10, "#CBB47A"); for (i = 0; i < 4; i++) { rect(c, x - 21 + i * 12, y - h, 9, Math.min(h, 14 + (i * 17) % 34), "#FFF1C8"); } oval(c, x + 2, y - h, 23, 7, 0, "#FFF1C8");
        glow(c, x + 2, y - h - 28, 80 + candle * 90, "rgba(255,190,80,.8)"); oval(c, x + 2 + bob * 5, y - h - 26, 10, 24 + candle * 5, bob * .3, "#FFC04A"); oval(c, x + 2 + bob * 3, y - h - 19, 5, 13, 0, "#FFFBE8");
      }
    });
  }

  var base = null, work = null, tmp = null, lw = 240, lh = 135;
  var BAYER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

  // o: { id: CB1..CB4, level: 0..1, minute: 0..20, seed }
  function screen(target, o) {
    var i;
    if (!base) { base = document.createElement("canvas"); base.width = W; base.height = H; avenue(base.getContext("2d")); work = document.createElement("canvas"); work.width = lw; work.height = lh; tmp = document.createElement("canvas"); tmp.width = lw; tmp.height = lh; }
    var c = work.getContext("2d", { willReadFrequently: true }), k = o.seed || 1, bob = Math.sin(k * .55);
    c.setTransform(lw / W, 0, 0, lh / H, 0, 0); c.imageSmoothingQuality = "high"; c.drawImage(base, 0, 0);
    king(c, .1 + Math.pow(o.minute / 20, 1.5) * .72);
    crowd(c, rng(31), 338, 11, 62, "#120819", "#F2A516"); if (o.minute > 1) crowd(c, rng(58), 392, 5, 92, "#26112F", "#FF6A3C");
    gun(c, bob, o.id === "CB1" ? o.level : null);
    line(c, [[466, 270], [494, 270]], "#FFF6DC", 5); line(c, [[480, 256], [480, 284]], "#FFF6DC", 5);
    // health, bottom left, unless it is the same bar as the candle
    if (o.id !== "CB3") { rect(c, 34, 474, 236, 34, "#0B0710"); rect(c, 40, 480, 172, 22, "#C4263C"); }
    if (o.id === "CB2") { rect(c, 300, 500, 360, 22, "#0B0710"); rect(c, 306, 505, 348 * o.level, 12, "#E8D7A6"); if (o.level > .01) { glow(c, 306 + 348 * o.level, 511, 52, "rgba(255,180,60,.95)"); circ(c, 306 + 348 * o.level, 511, 11, "#FFF3C4"); } }
    if (o.id === "CB3") { rect(c, 34, 462, 440, 48, "#0B0710"); rect(c, 42, 470, 424 * o.level, 32, "#F2A516"); if (o.level > .01) { glow(c, 42 + 424 * o.level, 486, 60, "rgba(255,180,60,.9)"); circ(c, 42 + 424 * o.level, 486, 15, "#FFF3C4"); } }

    var d = c.getImageData(0, 0, lw, lh).data, r = rng(k * 7919 + 13), low = Math.pow(1 - o.level, 1.35) * (o.id === "CB4" ? 1.15 : .85);
    var tc = tmp.getContext("2d"), im = tc.createImageData(lw, lh), z = im.data, tear = 0, band = lh * (.72 + .2 * Math.sin(k * .37)), roll = (k * 5) % lh;
    for (var y = 0; y < lh; y++) {
      if (r() < .05) tear = (r() - .5) * 26; else tear *= .74;
      var inBand = Math.abs(y - band) < 5 ? 1 : 0, wob = Math.sin(y * .16 + k) * 1.6, fy = (y / lh - .5) * 2;
      for (var x = 0; x < lw; x++) {
        // The middle of the screen, where you aim, rots last.
        var fx = (x / lw - .5) * 2, edge = Math.min(1, fx * fx * .8 + fy * fy * .7), a = Math.min(1, .05 + low * (.32 + edge * .95));
        var sh = (tear + wob + inBand * 15) * a, off = a * 5, n = (r() - .5) * 96 * a, hot = r() < a * (.012 + inBand * .3) ? 150 : 0;
        var dim = 1 - a * (y % 2 ? .2 : 0) - (Math.abs(y - roll) < 8 ? a * .22 : 0), th = (BAYER[(x % 4) + (y % 4) * 4] / 16 - .47) * 34, q = (y * lw + x) * 4;
        var g = function (v) { v = Math.round(x + v); return (y * lw + (v < 0 ? 0 : v >= lw ? lw - 1 : v)) * 4; };
        var v = [d[g(sh - off)] * .7 + d[g(sh - off * 2)] * .3, d[g(sh) + 1], d[g(sh + off) + 2] * .7 + d[g(sh + off * 2) + 2] * .3 + a * 14];
        for (i = 0; i < 3; i++) z[q + i] = Math.round((v[i] * dim * 1.14 + 4 + n + hot + th) / 28) * 28; z[q + 3] = 255;
      }
    }
    tc.putImageData(im, 0, 0);
    if (target.width !== W) { target.width = W; target.height = H; }
    var out = target.getContext("2d"); out.imageSmoothingEnabled = false; out.drawImage(tmp, 0, 0, W, H);
  }
  return { screen: screen };
})();
