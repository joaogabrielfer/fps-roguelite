// Round 3: seven dark carnivals drawn in code, then pushed through one "retro + tape" filter.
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

  // Chunky player figure with a heavy gun and a small flame on it.
  function hero(c, x, y, s, r, body, trim, flame) {
    at(c, x, y, r, s, function () {
      c.lineCap = "round"; c.lineJoin = "round";
      line(c, [[0, 0], [-24, 26], [-56, 20]], body, 19); line(c, [[4, 0], [32, 20], [24, 52]], body, 19);
      line(c, [[0, 0], [8, -42]], body, 34); rect(c, 0, -86, 32, 32, body); rect(c, 16, -76, 17, 8, trim);
      line(c, [[8, -40], [36, -28]], body, 15);
      at(c, 30, -30, -.12, 1, function () { rect(c, -18, -12, 104, 18, trim); rect(c, 8, 4, 18, 24, body); rect(c, 64, -20, 32, 34, trim); rect(c, 22, -30, 9, 18, "#F0DDA8"); });
      if (flame) { glow(c, 56, -78, 62, flame); oval(c, 54, -72, 6, 13, .1, "#FFF3C4"); }
    });
  }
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
  function moon(c, x, y, r, col) { glow(c, x, y, r * 3.4, col.replace("rgb(", "rgba(").replace(")", ",.42)")); circ(c, x, y, r, col); }

  var draw = {
    parade: function (c, r) {
      rect(c, 0, 0, W, H, grad(c, 0, 0, 0, H, ["#1A0E2C", "#4A1F58", "#A83C34", "#EE8428"]));
      moon(c, 500, 190, 62, "rgb(232,190,120)");
      for (var i = 0; i < 13; i++) { var x = i * 78 - 20, h = 150 + r() * 190; poly(c, [[x, 430], [x, 430 - h], [x + 30, 412 - h - r() * 26], [x + 72, 430 - h], [x + 72, 430]], i % 2 ? "#140A1D" : "#1B0E26"); for (var y = 455 - h; y < 410; y += 34) for (var k = 10; k < 60; k += 24) if (r() < .3) rect(c, x + k, y, 12, 18, "#D98A1B"); }
      for (k = 0; k < 2; k++) for (i = 0; i <= 20; i++) { x = i * 48; y = 26 + k * 46 + Math.sin(i / 20 * 3.14 * (2 + k)) * 40; if (r() < .8) poly(c, [[x, y], [x + 36, y + 4], [x + 14 + r() * 12, y + 28 + r() * 30]], ["#6B1B2C", "#8A5A14", "#3C2A4C", "#8F8064"][i % 4]); }
      puppet(c, r, 800, 230, 1.22, .07, "#A8977C", "#3E1430", "#7A1226"); puppet(c, r, 130, 280, .86, -.1, "#8C7A66", "#4B3410", "#2E3A2E");
      rect(c, 330, 402, 280, 66, "#3E1020"); poly(c, [[306, 402], [634, 402], [600, 362], [344, 362]], "#8A5A14"); teeth(c, 330, 404, 280, 24, 14, "#D8C9A2"); circ(c, 392, 474, 30, "#0B0710"); circ(c, 552, 474, 30, "#0B0710"); circ(c, 392, 474, 11, "#8A5A14"); circ(c, 552, 474, 11, "#8A5A14");
      rect(c, 0, 470, W, 70, "#120A1A"); for (i = 0; i < 9; i++) oval(c, r() * W, 492 + r() * 40, 50 + r() * 80, 6 + r() * 6, 0, i % 3 ? "#5E0F1C" : "#A85A1C");
      crowd(c, r, 486, 15, 88, "#0A0510", "#F2A516"); hero(c, 420, 296, 1.45, -.14, "#07040B", "#F2A516", "rgba(255,200,90,.45)"); splat(c, r, 610, 330, 26, "#8E1526");
    },
    tape: function (c, r) {
      rect(c, 0, 0, W, H, grad(c, 0, 0, 0, H, ["#0A0F33", "#1B2682", "#4A2A66", "#B0522B"]));
      for (var i = 0; i < 9; i++) { rect(c, i * 120 - 30, 150 + r() * 120, 92, 330, "#0B0D26"); glow(c, 60 + i * 118, 300 + r() * 30, 74, "rgba(255,166,66,.55)"); }
      // one smile, recorded over the street three times
      [[330, 250, 1.35, .2], [500, 226, 1.75, .42], [662, 262, 2.0, 1]].forEach(function (m) { c.globalAlpha = m[3]; at(c, m[0], m[1], -.04, m[2], function () {
        oval(c, 0, 0, 84, 104, 0, "#D8D3CB"); oval(c, -31, -26, 20, 26, .1, "#08091C"); oval(c, 31, -26, 20, 26, -.1, "#08091C"); circ(c, -29, -20, 5, "#fff"); circ(c, 33, -20, 5, "#fff");
        c.beginPath(); c.arc(0, 14, 56, .08, 3.06); c.closePath(); c.fillStyle = "#1B0410"; c.fill(); teeth(c, -50, 16, 100, 17, 11, "#F1EAD2"); teeth(c, -36, 58, 72, -15, 9, "#F1EAD2"); poly(c, [[-50, 4], [-70, -14], [-58, 18]], "#C42038"); poly(c, [[50, 4], [70, -14], [58, 18]], "#C42038"); drips(c, r, -31, -4, 10, 2, 60, "#C42038"); drips(c, r, 25, -4, 10, 2, 60, "#C42038"); }); });
      c.globalAlpha = 1; rect(c, 0, 458, W, 82, "#0A0A1C"); crowd(c, r, 476, 13, 94, "#07081A", "#E8344A");
      // recorded over: colour bars and the dead channel
      ["#C9CDDD", "#C9B23A", "#35B3B8", "#3BAA4C", "#B53AA8", "#C7313B", "#2436C9"].forEach(function (f, i) { rect(c, 700 + i * 38, 0, 38, 96 + (i * 37 % 60), f); });
      poly(c, [[0, 300], [380, 292], [360, 336], [0, 346]], "#2436C9"); rect(c, 20, 312, 160, 9, "#C9CDDD");
      c.fillStyle = "#F0F2FF"; c.font = "900 46px Arial, sans-serif"; c.fillText("PLAY", 44, 74); poly(c, [[178, 38], [178, 76], [212, 57]], "#F0F2FF"); c.fillText("SP  -0:19:46", 44, 512);
      hero(c, 250, 322, 1.4, -.1, "#05061A", "#E8344A", "rgba(120,160,255,.6)");
    },
    meat: function (c, r) {
      rect(c, 0, 0, W, H, grad(c, 0, 0, 0, H, ["#1E0508", "#5A1014", "#8A2A20"]));
      for (var y = 60; y < 440; y += 46) for (var x = -10 + (y / 46 % 2 > 1 ? 0 : 30); x < W; x += 62) { rect(c, x, y, 58, 42, r() < .12 ? "#5A2A24" : ["#8B8272", "#7D7465", "#968C7A"][Math.floor(r() * 3)]); }
      rect(c, 0, 60, W, 400, "rgba(60,4,8,.5)"); glow(c, 480, 120, 420, "rgba(255,90,50,.5)");
      rect(c, 0, 40, W, 14, "#23262A");
      function side(x, y, s) { at(c, x, y, (r() - .5) * .12, s, function () { line(c, [[0, -150], [0, -96]], "#6C7278", 7); c.beginPath(); c.arc(8, -92, 13, 0, 3.6); c.strokeStyle = "#6C7278"; c.lineWidth = 7; c.stroke(); poly(c, [[-26, -90], [28, -86], [62, 30], [50, 160], [6, 196], [-44, 150], [-56, 20]], "#7E1519"); poly(c, [[-16, -76], [16, -70], [36, 40], [22, 130], [-22, 126], [-36, 24]], "#C2453B"); for (var k = 0; k < 7; k++) line(c, [[-30, -30 + k * 24], [0, -20 + k * 24], [32, -32 + k * 24]], "#EFC7AE", 8); line(c, [[0, -60], [0, 140]], "#EFC7AE", 9); drips(c, r, -30, 160, 60, 5, 70, "#7E1519"); }); }
      side(90, 190, 1.02); side(268, 160, .72); side(690, 158, .74); side(872, 200, 1.1);
      // the float: a mouth with ribs
      oval(c, 480, 376, 190, 116, 0, "#7E1519"); oval(c, 480, 392, 150, 84, 0, "#1C0306"); teeth(c, 340, 330, 280, 46, 11, "#EADBB9"); teeth(c, 356, 464, 248, -38, 10, "#EADBB9"); for (var i = 0; i < 6; i++) { c.beginPath(); c.arc(480, 380, 214 + i * 2, 3.5 + i * .42, 3.62 + i * .42); c.strokeStyle = "#EFC7AE"; c.lineWidth = 78; c.stroke(); }
      circ(c, 380, 288, 21, "#EADBB9"); circ(c, 384, 290, 9, "#1C0306"); circ(c, 584, 284, 26, "#EADBB9"); circ(c, 580, 288, 11, "#1C0306");
      rect(c, 0, 462, W, 78, "#2A0709"); for (i = 0; i < 9; i++) oval(c, r() * W, 486 + r() * 40, 60 + r() * 70, 9, 0, "#7E1519");
      crowd(c, r, 494, 11, 84, "#140304", "#EFC7AE");
      at(c, 770, 392, .05, 1.35, function () { rect(c, -34, -70, 68, 150, "#C9C4B4"); splat(c, r, 0, 0, 21, "#8E1526"); rect(c, -20, -112, 42, 44, "#160405"); rect(c, -29, -126, 60, 18, "#C9C4B4"); line(c, [[-34, -50], [-74, -90]], "#160405", 21); rect(c, -112, -148, 56, 66, "#AEB4B8"); rect(c, -112, -92, 56, 10, "#8E1526"); });
      hero(c, 222, 380, 1.35, -.16, "#0E0203", "#D8B8A0", null); splat(c, r, 356, 348, 23, "#C2453B");
    },
    drowned: function (c, r) {
      rect(c, 0, 0, W, H, grad(c, 0, 0, 0, H, ["#1F6A66", "#0C3A40", "#041A1F"]));
      for (var i = 0; i < 7; i++) { var x = 60 + i * 140; poly(c, [[x, 0], [x + 44, 0], [x - 70 + r() * 40, H], [x - 190, H]], "rgba(160,240,210,.09)"); }
      // broken wheel
      var cx = 640, cy = 236, R = 196; c.lineCap = "round";
      for (i = 0; i < 14; i++) { var a = i / 14 * 6.283 + .2; if (i === 3 || i === 4) continue; line(c, [[cx, cy], [cx + Math.cos(a) * R, cy + Math.sin(a) * R]], "#2C1A14", 7); var b = a + 6.283 / 14; line(c, [[cx + Math.cos(a) * R, cy + Math.sin(a) * R], [cx + Math.cos(b) * R, cy + Math.sin(b) * R]], "#5A3420", 13); }
      for (i = 0; i < 14; i++) { a = i / 14 * 6.283 + .2; x = cx + Math.cos(a) * R; var y = cy + Math.sin(a) * R; if (i === 3) continue; poly(c, [[x - 24, y + 12], [x + 24, y + 12], [x + 18, y + 46], [x - 18, y + 46]], i % 2 ? "#7A2A22" : "#2F5E50"); rect(c, x - 6, y - 4, 13, 17, "#071B1E"); if (r() < .8) { glow(c, x, y, 42, "rgba(255,206,90,.75)"); circ(c, x, y, 7, "#FFE9A0"); } }
      line(c, [[cx, cy], [cx - 110, 500]], "#3A2219", 19); line(c, [[cx, cy], [cx + 110, 500]], "#3A2219", 19); circ(c, cx, cy, 25, "#7A2A22");
      // carousel horse, impaled and sinking
      at(c, 875, 392, .35, 1.15, function () { line(c, [[0, -160], [0, 120]], "#B08A2E", 9); oval(c, 0, 0, 62, 31, 0, "#A9B8A6"); poly(c, [[36, -12], [70, -74], [100, -56], [92, -36], [62, 14]], "#A9B8A6"); [-42, -20, 26, 44].forEach(function (x, i) { line(c, [[x, 18], [x + (i % 2 ? 14 : -12), 66]], "#A9B8A6", 13); }); circ(c, 78, -54, 5, "#7A1226"); drips(c, r, -30, 24, 60, 4, 44, "#7A1226"); });
      poly(c, [[0, 470], [200, 448], [460, 476], [740, 450], [960, 474], [960, 540], [0, 540]], "#03110F"); for (i = 0; i < 26; i++) { x = r() * W; c.beginPath(); c.moveTo(x, 486); c.quadraticCurveTo(x + 24, 446, x - 4 + r() * 20, 396 + r() * 30); c.strokeStyle = "#174A3C"; c.lineWidth = 7; c.stroke(); }
      // drifting families
      for (i = 0; i < 9; i++) at(c, 60 + r() * 880, 90 + r() * 290, (r() - .5) * 1.8, .55 + r() * .55, function () { line(c, [[0, 0], [4, 50]], "#8DA293", 26); circ(c, -2, -28, 17, "#A9B8A6"); line(c, [[0, 0], [-34, -28]], "#8DA293", 10); line(c, [[4, 0], [38, -34]], "#8DA293", 10); line(c, [[0, 48], [-12, 96]], "#62786C", 12); line(c, [[6, 48], [20, 92]], "#62786C", 12); rect(c, -9, -33, 5, 5, "#04191C"); rect(c, 2, -33, 5, 5, "#04191C"); });
      // the bubble of air
      glow(c, 262, 336, 210, "rgba(255,214,120,.4)"); c.beginPath(); c.arc(262, 336, 152, 0, 7); c.fillStyle = "rgba(255,226,150,.16)"; c.fill(); c.strokeStyle = "#CFF5E2"; c.lineWidth = 7; c.stroke(); c.beginPath(); c.arc(262, 336, 130, 3.5, 4.4); c.strokeStyle = "#FFFFFF"; c.lineWidth = 9; c.stroke();
      hero(c, 246, 356, 1.3, -.08, "#02100F", "#F2C14B", null); for (i = 0; i < 34; i++) circ(c, r() * W, r() * 460, 2 + r() * 7, "rgba(200,245,225,.5)");
    },
    strings: function (c, r) {
      rect(c, 0, 0, W, H, "#0D0806"); poly(c, [[300, 0], [660, 0], [900, 470], [60, 470]], "rgba(240,200,110,.2)"); glow(c, 480, 380, 380, "rgba(255,196,96,.62)");
      rect(c, 0, 452, W, 88, "#4A2C16"); for (var i = 0; i < 17; i++) line(c, [[480 + (i - 8) * 46, 452], [480 + (i - 8) * 110, 540]], "#24140A", 4);
      for (var s = 0; s < 2; s++) for (i = 0; i < 6; i++) { var x = s ? W - i * 38 : i * 38, d = s ? -1 : 1; poly(c, [[x, 0], [x + 42 * d, 0], [x + (34 + r() * 10) * d, 490 - i * 14], [x, 500 - i * 14]], i % 2 ? "#5A0F16" : "#8E1B22"); }
      for (i = 0; i < 9; i++) { c.beginPath(); c.arc(54 + i * 108, 0, 64, 0, 3.15); c.fillStyle = i % 2 ? "#6C131A" : "#8E1B22"; c.fill(); }
      // the hand
      at(c, 480, 36, 0, 1.3, function () { poly(c, [[-70, -40], [70, -40], [58, 44], [-58, 44]], "#8C7A66"); [[-56, -.16, 92], [-24, -.05, 116], [10, .04, 122], [42, .15, 100]].forEach(function (f) { at(c, f[0], 32, -f[1], 1, function () { rect(c, -1, 0, 26, f[2], "#8C7A66"); rect(c, 3, f[2] - 24, 18, 24, "#CDBE9C"); rect(c, -1, f[2] * .48, 26, 5, "#4C3E32"); }); }); at(c, 62, 12, -.8, 1, function () { rect(c, 0, 0, 26, 86, "#8C7A66"); rect(c, 4, 64, 18, 22, "#CDBE9C"); }); });
      function mario(x, y, s, a, hx) {
        [[-38, -40], [38, -46], [0, -86]].forEach(function (p) { line(c, [[hx, 170], [x + p[0] * s, y + p[1] * s]], "#E5DAC0", 2.5); });
        at(c, x, y, a, s, function () { var w = "#7A4A22", w2 = "#A56C36"; c.lineCap = "round"; line(c, [[-24, -26], [-50, -8], [-38, -42]], w, 13); line(c, [[24, -26], [54, -18], [38, -48]], w, 13); line(c, [[-10, 36], [-22, 72], [-10, 108]], w, 14); line(c, [[10, 36], [26, 68], [18, 108]], w, 14); poly(c, [[-27, -32], [27, -32], [17, 40], [-17, 40]], "#6A1820"); [[-50, -8], [54, -18], [-22, 72], [26, 68]].forEach(function (p) { circ(c, p[0], p[1], 9, w2); }); oval(c, 0, -64, 27, 29, 0, w2); rect(c, -21, -50, 42, 19, "#1A0806"); teeth(c, -19, -50, 38, 8, 8, "#F1EAD2"); teeth(c, -19, -31, 38, -8, 8, "#F1EAD2"); circ(c, -10, -70, 7, "#F1EAD2"); circ(c, 11, -70, 7, "#F1EAD2"); circ(c, -9, -69, 3, "#000"); circ(c, 12, -69, 3, "#000"); drips(c, r, -16, -30, 32, 4, 34, "#8E1526"); });
      }
      mario(650, 330, 1.25, .12, 505); mario(800, 392, .9, -.2, 545); mario(196, 380, .92, .16, 420); mario(500, 300, .7, -.06, 472);
      hero(c, 362, 368, 1.35, -.12, "#080403", "#D9B45B", null); splat(c, r, 540, 470, 26, "#6E1019"); splat(c, r, 250, 492, 20, "#6E1019"); c.fillStyle = "rgba(0,0,0,.35)"; for (i = 0; i < 9; i++) circ(c, 110 + i * 94, 548, 34, "#050302");
    },
    wax: function (c, r) {
      rect(c, 0, 0, W, H, grad(c, 0, 0, 0, H, ["#0F1218", "#262C38", "#54422F"])); moon(c, 170, 96, 34, "rgb(190,196,200)");
      poly(c, [[0, 330], [150, 220], [330, 300], [520, 190], [760, 290], [960, 210], [960, 540], [0, 540]], "#161A21");
      for (var i = 0; i < 24; i++) { var x = r() * 960, y = 310 + r() * 110, w = 44 + r() * 40, h = 60 + r() * 60; rect(c, x, y, w, h, i % 2 ? "#2C313B" : "#22262F"); poly(c, [[x - 6, y], [x + w / 2, y - 28], [x + w + 6, y]], "#0F1218"); if (r() < .5) rect(c, x + w * .3, y + 18, 11, 17, "#FFB13D"); }
      rect(c, 120, 166, 74, 260, "#2C313B"); poly(c, [[112, 166], [157, 76], [202, 166]], "#0F1218"); rect(c, 142, 190, 30, 44, "#0A0C10"); circ(c, 157, 216, 12, "#8F969C");
      // the saint, melting
      glow(c, 640, 180, 330, "rgba(255,177,61,.55)");
      at(c, 640, 246, .05, 1.35, function () {
        c.lineCap = "round"; for (var k = 0; k < 18; k++) { var a = k / 18 * 6.283; line(c, [[Math.cos(a) * 62, -96 + Math.sin(a) * 62], [Math.cos(a) * 86, -96 + Math.sin(a) * 86]], "#C9A24A", 6); } c.beginPath(); c.arc(0, -96, 58, 0, 7); c.strokeStyle = "#C9A24A"; c.lineWidth = 8; c.stroke();
        poly(c, [[-36, -58], [36, -58], [78, 156], [-86, 156]], "#D9C48F"); poly(c, [[10, -58], [36, -58], [78, 156], [26, 156]], "#A88F5C"); line(c, [[-32, -40], [-88, 0], [-104, -58]], "#D9C48F", 25); line(c, [[32, -40], [86, 4], [112, 74]], "#C2AA72", 25);
        oval(c, 0, -94, 35, 43, 0, "#E8D7A6"); poly(c, [[4, -136], [35, -110], [34, -66], [12, -54], [18, -90]], "#7E1519"); oval(c, -12, -100, 9, 13, 0, "#1A0F0A"); oval(c, 17, -98, 9, 13, 0, "#1A0F0A"); oval(c, 0, -68, 11, 15, 0, "#1A0F0A"); teeth(c, 2, -80, 18, 8, 4, "#F1EAD2");
        for (k = 0; k < 15; k++) { var X = -84 + k * 11.4, l = 20 + r() * 74; rect(c, X, 130, 12, l, "#D9C48F"); circ(c, X + 6, 130 + l, 7, "#D9C48F"); } drips(c, r, -30, -52, 40, 5, 70, "#8E1526"); drips(c, r, -110, -46, 14, 2, 60, "#D9C48F"); drips(c, r, 104, 78, 16, 2, 60, "#C2AA72");
      });
      rect(c, 0, 466, W, 74, "#0D0F14"); crowd(c, r, 486, 13, 88, "#0B0D11", "#FFB13D");
      for (i = 0; i < 17; i++) { x = 20 + i * 58 + r() * 20; y = 408 + r() * 46; rect(c, x, y, 9, 42, "#E8D7A6"); glow(c, x + 4, y - 8, 46, "rgba(255,177,61,.8)"); oval(c, x + 4, y - 9, 5, 11, 0, "#FFF1C0"); }
      hero(c, 330, 316, 1.4, -.2, "#07080B", "#A9AFB4", "rgba(255,177,61,.8)");
    },
    ride: function (c, r) {
      rect(c, 0, 0, W, H, "#0B0719"); var cx = 520, cy = 236;
      for (var d = 8; d >= 0; d--) { var s = Math.pow(1 - d / 9.2, 2.1), w = 760 * s + 40, h = 460 * s + 26; poly(c, [[cx - w, cy + h * .9], [cx - w, cy - h * .5], [cx - w * .5, cy - h], [cx + w * .5, cy - h], [cx + w, cy - h * .5], [cx + w, cy + h * .9]], ["#17102E", "#231845"][d % 2]); if (d % 2) { line(c, [[cx - w, cy + h * .9], [cx - w, cy - h * .5], [cx - w * .5, cy - h], [cx + w * .5, cy - h], [cx + w, cy - h * .5], [cx + w, cy + h * .9]], d % 4 === 1 ? "#FF4FA3" : "#6FE39A", 2 + s * 13); } }
      // the mouth at the end
      glow(c, cx, cy, 250, "rgba(255,79,163,.5)"); oval(c, cx, cy - 10, 146, 136, 0, "#C42B6E"); oval(c, cx, cy + 34, 98, 78, 0, "#05030D"); teeth(c, cx - 86, cy - 16, 172, 34, 9, "#E9FFD8"); teeth(c, cx - 72, cy + 104, 144, -30, 8, "#E9FFD8");
      [[-58, -78], [58, -78]].forEach(function (e) { circ(c, cx + e[0], cy + e[1], 34, "#6FE39A"); circ(c, cx + e[0] + 5, cy + e[1] + 5, 14, "#05030D"); }); drips(c, r, cx - 80, cy + 106, 160, 9, 60, "#A3182F");
      // track
      poly(c, [[cx - 40, cy + 98], [cx + 40, cy + 98], [830, 540], [170, 540]], "#0A0614"); for (var i = 0; i < 9; i++) { var u = Math.pow(i / 9, 2), y = cy + 100 + u * 214; line(c, [[cx - 40 - u * 280, y], [cx + 40 + u * 280, y]], "#4A2F24", 3 + u * 17); } line(c, [[cx - 24, cy + 98], [270, 540]], "#8F8AA0", 9); line(c, [[cx + 24, cy + 98], [730, 540]], "#8F8AA0", 9);
      // props that aren't props
      function staff(x, y, s, a) { at(c, x, y, a, s, function () { rect(c, -30, -30, 60, 130, "#2A1D52"); c.lineCap = "round"; line(c, [[-26, -16], [-62, -48], [-50, -96]], "#B0715B", 16); line(c, [[26, -16], [66, -40], [66, -90]], "#B0715B", 16); oval(c, 0, -62, 33, 37, 0, "#B0715B"); oval(c, -12, -68, 9, 10, 0, "#05030D"); oval(c, 13, -68, 9, 10, 0, "#05030D"); circ(c, -12, -67, 4, "#6FE39A"); circ(c, 13, -67, 4, "#6FE39A"); rect(c, -20, -48, 40, 13, "#05030D"); teeth(c, -19, -48, 38, 8, 7, "#E9FFD8"); poly(c, [[-33, -76], [-46, -116], [-12, -96]], "#FF4FA3"); poly(c, [[33, -76], [46, -116], [12, -96]], "#FF4FA3"); splat(c, r, 4, 30, 13, "#A3182F"); }); }
      staff(846, 330, 1.5, .12); staff(112, 316, 1.15, -.16); staff(706, 292, .7, .06);
      at(c, 300, 60, .25, 1, function () { poly(c, [[0, 0], [-90, -34], [-62, 8], [-94, 34], [-40, 28], [0, 58], [40, 28], [94, 34], [62, 8], [90, -34]], "#6FE39A"); circ(c, -11, 20, 6, "#A3182F"); circ(c, 11, 20, 6, "#A3182F"); line(c, [[0, 0], [0, -120]], "#8F8AA0", 3); });
      at(c, 430, 448, 0, 1.2, function () { poly(c, [[-86, -20], [80, -20], [64, 40], [-70, 40]], "#8E1F5A"); rect(c, -86, -30, 166, 13, "#6FE39A"); circ(c, -46, 46, 17, "#8F8AA0"); circ(c, 42, 46, 17, "#8F8AA0"); });
      hero(c, 420, 372, 1.3, -.06, "#05030D", "#6FE39A", null); splat(c, r, 640, 440, 27, "#A3182F");
    }
  };

  var cache = {}, small = {}, lw = 240, lh = 135, tmp;
  function scene(key) { if (!cache[key]) { var v = document.createElement("canvas"); v.width = W; v.height = H; draw[key](v.getContext("2d"), rng(4242)); cache[key] = v; } return cache[key]; }
  function low(key) { if (!small[key]) { var v = document.createElement("canvas"); v.width = lw; v.height = lh; var c = v.getContext("2d", { willReadFrequently: true }); c.imageSmoothingQuality = "high"; c.drawImage(scene(key), 0, 0, lw, lh); small[key] = c.getImageData(0, 0, lw, lh).data; } return small[key]; }

  // How strong the tape is at a point (0..1 across and down), for each mix.
  var MIX = {
    RS6: function (x) { return Math.max(0, (x - .22) * 1.3); },
    RS7: function (x, y) { var a = (x - .5) * 2, b = (y - .5) * 2; return Math.max(0, Math.min(1, (a * a + b * b - .28) * 1.05)); },
    RS8: function () { return .42; },
    RS9: function () { return 0; },
    full: function () { return .95; }, light: function () { return .1; }
  };
  var BAYER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
  function look(target, key, mix, seed) {
    var d = low(key), f = MIX[mix] || MIX.RS8, r = rng((seed || 1) * 7919 + 13), x, y, k;
    if (!tmp) { tmp = document.createElement("canvas"); tmp.width = lw; tmp.height = lh; }
    var tc = tmp.getContext("2d"), im = tc.createImageData(lw, lh), z = im.data, tear = 0, band = lh * (.78 + .14 * Math.sin((seed || 1) * .9)), roll = ((seed || 1) * 5) % lh;
    for (y = 0; y < lh; y++) {
      if (r() < .05) tear = (r() - .5) * 26; else tear *= .74;
      var inBand = Math.abs(y - band) < 5 ? 1 : 0, wob = Math.sin(y * .16 + (seed || 1)) * 1.6;
      for (x = 0; x < lw; x++) {
        var a = f(x / lw, y / lh), sh = (tear + wob + inBand * 15) * a, off = a * 5, o = (y * lw + x) * 4;
        var gx = function (q) { q = Math.round(x + q); q = q < 0 ? 0 : q >= lw ? lw - 1 : q; return (y * lw + q) * 4; };
        var R = d[gx(sh - off)] * .7 + d[gx(sh - off * 2)] * .3, G = d[gx(sh) + 1], B = d[gx(sh + off) + 2] * .7 + d[gx(sh + off * 2) + 2] * .3;
        var n = (r() - .5) * 96 * a, hot = r() < a * (.012 + inBand * .3) ? 150 : 0, dim = 1 - a * (y % 2 ? .2 : 0) - (Math.abs(y - roll) < 8 ? a * .22 : 0), th = (BAYER[(x % 4) + (y % 4) * 4] / 16 - .47) * 34;
        var v = [R * dim + n + hot, G * dim + n + hot, B * dim + n + hot + a * 14];
        for (k = 0; k < 3; k++) z[o + k] = Math.round((v[k] * 1.16 + 5 + th) / 28) * 28; z[o + 3] = 255;
      }
    }
    tc.putImageData(im, 0, 0);
    if (target.width !== W) { target.width = W; target.height = H; }
    var c = target.getContext("2d"); c.imageSmoothingEnabled = false; c.drawImage(tmp, 0, 0, W, H);
  }
  return { look: look };
})();
