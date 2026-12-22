// Procedural concept sketches, one per world, plus the five render styles.
var Scenes = (function () {
  var W = 960, H = 540;
  function rng(seed) { return function () { seed = (seed * 16807) % 2147483647; return seed / 2147483647; }; }
  function grad(c, x0, y0, x1, y1, stops) {
    var g = c.createLinearGradient(x0, y0, x1, y1);
    stops.forEach(function (s, i) { g.addColorStop(i / (stops.length - 1), s); }); return g;
  }
  function poly(c, pts, fill) { c.beginPath(); pts.forEach(function (p, i) { i ? c.lineTo(p[0], p[1]) : c.moveTo(p[0], p[1]); }); c.closePath(); c.fillStyle = fill; c.fill(); }
  function rect(c, x, y, w, h, f) { c.fillStyle = f; c.fillRect(x, y, w, h); }
  function circ(c, x, y, r, f) { c.beginPath(); c.arc(x, y, r, 0, 7); c.fillStyle = f; c.fill(); }
  function line(c, pts, s, w) { c.beginPath(); pts.forEach(function (p, i) { i ? c.lineTo(p[0], p[1]) : c.moveTo(p[0], p[1]); }); c.strokeStyle = s; c.lineWidth = w; c.stroke(); }
  function at(c, x, y, r, s, fn) { c.save(); c.translate(x, y); c.rotate(r); c.scale(s, s); fn(); c.restore(); }

  // A leaping figure holding an oversized weapon. About 100 units tall.
  function hero(c, x, y, s, r, body, trim) {
    at(c, x, y, r, s, function () {
      c.lineCap = "round"; c.lineJoin = "round";
      line(c, [[0, 0], [-22, 24], [-52, 20]], body, 15);
      line(c, [[4, 0], [30, 18], [22, 48]], body, 15);
      line(c, [[0, 0], [8, -42]], body, 25);
      circ(c, 14, -66, 14, body); rect(c, 14, -72, 16, 7, trim);
      line(c, [[8, -40], [36, -28]], body, 11);
      at(c, 30, -30, -0.12, 1, function () { rect(c, -14, -9, 88, 13, trim); rect(c, 8, 2, 14, 20, body); rect(c, 58, -14, 26, 22, trim); });
    });
  }

  var draw = {
    strip: function (c, r) {
      rect(c, 0, 0, W, H, grad(c, 0, 0, 0, H, ["#7FA9C4", "#F3D9A0", "#FBEFD2"]));
      for (var i = 0; i < 22; i++) { var a = i / 22 * 6.283; poly(c, [[600, 200], [600 + Math.cos(a) * 900, 200 + Math.sin(a) * 900], [600 + Math.cos(a + .13) * 900, 200 + Math.sin(a + .13) * 900]], "rgba(255,246,214,.38)"); }
      circ(c, 600, 200, 92, "#FFF7DC"); c.strokeStyle = "#D9A63A"; c.lineWidth = 9; c.beginPath(); c.arc(600, 200, 112, 0, 7); c.stroke();
      function col(x, w, top, tilt, shade) {
        at(c, x, H, tilt, 1, function () {
          rect(c, -w / 2, -H + top, w, H, shade);
          for (var k = 0; k < 5; k++) rect(c, -w / 2 + w * (.1 + k * .19), -H + top, w * .07, H, "rgba(40,55,80,.17)");
          rect(c, w * .18, -H + top, w * .32, H, "rgba(40,55,80,.13)");
        });
      }
      [[70, 0], [230, 0], [760, 0], [905, 0]].forEach(function (p) { col(p[0], 46, 90, 0, "#D8DCE0"); rect(c, p[0] - 36, 74, 72, 22, "#C5CBD2"); });
      rect(c, 0, 46, 300, 32, "#CDD3D9"); rect(c, 710, 46, 260, 32, "#CDD3D9"); poly(c, [[300, 46], [345, 46], [318, 62], [334, 78], [300, 78]], "#CDD3D9");
      col(410, 74, 250, 0, "#EEF0F1"); poly(c, [[373, 252], [392, 226], [412, 246], [430, 218], [447, 252]], "#EEF0F1");
      col(560, 80, 170, .27, "#F6F6F4");
      // scaffold
      c.lineCap = "butt";
      for (var y = 120; y < H; y += 84) { line(c, [[735, y], [960, y]], "#FF6A13", 7); for (var x = 740; x < 960; x += 74) line(c, [[x, y], [x + 74, y + 84]], "#D9500A", 3); }
      for (x = 740; x <= 960; x += 74) line(c, [[x, 96], [x, H]], "#FF6A13", 7);
      rect(c, 724, 280, 240, 12, "#8A5A2B");
      // wrecking ball
      line(c, [[300, 0], [382, 188]], "#26303B", 6); circ(c, 392, 216, 44, "#26303B"); circ(c, 379, 201, 13, "#5B6A78");
      for (i = 0; i < 26; i++) { var px = 400 + r() * 190, py = 170 + r() * 170, q = 5 + r() * 15; poly(c, [[px, py], [px + q, py + q * .3], [px + q * .6, py + q], [px - q * .3, py + q * .7]], r() < .3 ? "#D9A63A" : "#E6E8E9"); }
      poly(c, [[0, 470], [130, 432], [260, 474], [420, 440], [600, 486], [760, 452], [960, 484], [960, 540], [0, 540]], "#8D98A3");
      for (i = 0; i < 24; i++) { px = r() * W; q = 14 + r() * 34; poly(c, [[px, 540], [px - q, 505 - r() * 20], [px + q * .4, 482 - r() * 24], [px + q * 1.4, 512]], r() < .5 ? "#C2CAD1" : "#A5B0BA"); }
      for (i = 0; i < 30; i++) poly(c, [[i * 40 - 20, 540], [i * 40, 540], [i * 40 + 18, 518], [i * 40 - 2, 518]], i % 2 ? "#1B2430" : "#FFB300");
      for (i = 0; i < 3; i++) { rect(c, 400 - i * 1, 330 + i * 46, 26, 34, "#B3261E"); circ(c, 413 - i, 338 + i * 46, 4, "#FFE08A"); }
      hero(c, 218, 300, 1.35, -.22, "#1B2430", "#FF6A13");
    },
    storm: function (c, r) {
      rect(c, 0, 0, W, H, grad(c, 0, 0, 0, H, ["#1F2B2A", "#5D6F4A", "#C9C36B"]));
      c.lineCap = "round";
      for (var i = 0; i < 130; i++) { var R = 70 + i * 5.2, a = r() * 6.3; c.beginPath(); c.ellipse(560, 180, R * 1.5, R * .62, -.12, a, a + .5 + r() * 1.5); c.strokeStyle = r() < .5 ? "rgba(20,32,30,.33)" : "rgba(214,216,150,.22)"; c.lineWidth = 6 + r() * 20; c.stroke(); }
      c.save(); c.scale(1, .45); circ(c, 560, 400, 92, "#F4F0C0"); c.restore();
      function house(x, y, s, a, wall, roof) { at(c, x, y, a, s, function () { rect(c, -50, -30, 100, 70, wall); rect(c, 12, -30, 38, 70, "rgba(0,0,0,.18)"); poly(c, [[-64, -30], [0, -78], [64, -30]], roof); rect(c, -34, -12, 22, 22, "#F2D544"); rect(c, 18, -2, 18, 42, "#2A211C"); poly(c, [[-50, 40], [-30, 62], [0, 48], [24, 70], [50, 40]], "#4A3527"); rect(c, 26, -82, 13, 30, "#5A4438"); }); }
      house(250, 190, .8, .4, "#A9B7A4", "#6F3B30"); house(790, 250, 1.15, -.3, "#D8D2B6", "#33505A"); house(430, 90, .45, -.6, "#8FA08C", "#4E342B"); house(690, 90, .35, .9, "#B9B79A", "#5B3A30");
      at(c, 120, 330, -.35, 1, function () { rect(c, -56, -18, 112, 26, "#B23A2A"); poly(c, [[-32, -18], [-18, -40], [24, -40], [40, -18]], "#8FD0D6"); circ(c, -32, 10, 13, "#161C1B"); circ(c, 34, 10, 13, "#161C1B"); });
      at(c, 560, 330, .2, 1, function () { rect(c, -170, -10, 340, 20, "#3B4442"); for (var k = -150; k < 160; k += 44) rect(c, k, -2, 24, 4, "#F2D544"); poly(c, [[-170, 10], [-120, 40], [-40, 22], [50, 54], [120, 26], [170, 10]], "#54402F"); });
      at(c, 860, 430, .7, 1, function () { rect(c, -4, -80, 8, 150, "#20282A"); rect(c, -18, -110, 36, 74, "#20282A"); circ(c, 0, -96, 9, "#E04A34"); circ(c, 0, -73, 9, "#F2D544"); circ(c, 0, -50, 9, "#54B06A"); });
      line(c, [[910, 0], [880, 70], [902, 82], [862, 160], [884, 170], [838, 262]], "#FFFFE2", 6);
      for (i = 0; i < 90; i++) { var x = r() * W, y = r() * H; at(c, x, y, r() * 3, 1, function () { rect(c, 0, 0, 3 + r() * 13, 2 + r() * 5, r() < .4 ? "#E9E3BC" : "#1C2624"); }); }
      hero(c, 400, 300, 1.15, .1, "#131A19", "#F2D544");
    },
    lost: function (c, r) {
      rect(c, 0, 0, W, H, grad(c, 0, 0, 0, H, ["#2D2146", "#6B568F", "#C9B8E0"]));
      var cols = ["#F2B84B", "#D8577A", "#5EC2A0", "#F1E9DA", "#5B86D6", "#8C4A2F", "#2B1C40"];
      function thing(x, y, s) {
        var k = Math.floor(r() * 7), f = cols[Math.floor(r() * 7)], g = cols[Math.floor(r() * 7)];
        at(c, x, y, 0, s, function () {
          if (k === 0) { rect(c, -20, -28, 40, 28, f); rect(c, -7, -34, 14, 7, g); rect(c, -20, -17, 40, 3, "rgba(0,0,0,.3)"); }
          else if (k === 1) { circ(c, 0, -19, 19, f); circ(c, 0, -19, 14, "#F6F1E6"); line(c, [[0, -30], [0, -19], [8, -15]], "#2B1C40", 3); }
          else if (k === 2) { c.beginPath(); c.arc(0, -26, 22, Math.PI, 0); c.fillStyle = f; c.fill(); line(c, [[0, -26], [0, -2], [7, 0]], g, 4); }
          else if (k === 3) { circ(c, 0, -13, 14, f); circ(c, 0, -34, 11, f); circ(c, -9, -43, 5, f); circ(c, 9, -43, 5, f); circ(c, -4, -36, 2, "#111"); circ(c, 4, -36, 2, "#111"); }
          else if (k === 4) { for (var j = 0; j < 4; j++) rect(c, -18 + j * 9, -30 - r() * 9, 8, 40, cols[Math.floor(r() * 7)]); rect(c, -22, 0, 44, 12, "transparent"); }
          else if (k === 5) { circ(c, -10, -20, 10, f); circ(c, -10, -20, 4, "#2B1C40"); rect(c, -2, -23, 28, 6, f); rect(c, 18, -20, 5, 11, f); }
          else { rect(c, -16, -24, 32, 24, f); poly(c, [[-16, -24], [0, -40], [16, -24]], g); }
        });
      }
      // two walls of shelving in perspective
      for (var side = 0; side < 2; side++) for (var d = 6; d >= 0; d--) {
        var t = d / 7, t2 = (d + 1) / 7, f = function (t) { return 1 / (1 + t * 4.2); }, a = f(t), b = f(t2), vx = 520, vy = 250;
        var x0 = side ? vx + 560 * a : vx - 620 * a, x1 = side ? vx + 560 * b : vx - 620 * b;
        poly(c, [[x0, vy - 420 * a], [x1, vy - 420 * b], [x1, vy + 330 * b], [x0, vy + 330 * a]], d % 2 ? "#4B3A6E" : "#54427A");
        for (var s = -5; s < 6; s++) {
          var yy = s * 62; line(c, [[x0, vy + yy * a], [x1, vy + yy * b]], "#8F7BB8", Math.max(1.5, 9 * b));
          for (var q = .2; q < 1; q += .34) thing(x0 + (x1 - x0) * q, vy + yy * (a + (b - a) * q), (a + (b - a) * q) * 1.25);
        }
      }
      poly(c, [[470, 262], [570, 262], [960, 540], [60, 540]], "#8E79B4"); poly(c, [[505, 262], [535, 262], [690, 540], [350, 540]], "#2B1C40");
      for (d = 0; d < 9; d++) { var u = Math.pow(d / 9, 2.2); line(c, [[505 - 155 * u, 262 + 278 * u], [535 + 155 * u, 262 + 278 * u]], "#6B568F", 1 + 5 * u); }
      [[520, 60, 1], [520, 128, .55], [520, 170, .32]].forEach(function (l) { rect(c, l[0] - 130 * l[2], l[1], 260 * l[2], 14 * l[2], "#E9FFF2"); poly(c, [[l[0] - 130 * l[2], l[1] + 14 * l[2]], [l[0] + 130 * l[2], l[1] + 14 * l[2]], [l[0] + 230 * l[2], l[1] + 220 * l[2]], [l[0] - 230 * l[2], l[1] + 220 * l[2]]], "rgba(214,255,232,.13)"); });
      thing(470, 470, 2.3); thing(590, 420, 1.6);
      for (var i = 0; i < 9; i++) at(c, 80 + i * 105 + r() * 30, 30 + r() * 60, r() - .5, 1, function () { rect(c, -11, 0, 22, 38, "#F4E7C6"); circ(c, 0, 8, 3, "#2B1C40"); rect(c, -6, 18, 12, 3, "#D8577A"); line(c, [[0, 8], [0, -90]], "#F4E7C6", 1.5); });
      hero(c, 330, 330, 1.3, -.12, "#1A1128", "#5EC2A0");
    },
    library: function (c, r) {
      rect(c, 0, 0, W, H, grad(c, 0, 0, 0, H, ["#1C0B14", "#5C1A1D", "#F0702A"]));
      var cols = ["#7E2430", "#A8552E", "#38424F", "#6B5A2B", "#4A2140", "#C98C3C", "#2D4A45"];
      function shelf(x, y, w, h, a) {
        at(c, x, y, a, 1, function () {
          rect(c, 0, 0, w, h, "#2A1218"); var rows = Math.floor(h / 58);
          for (var i = 0; i < rows; i++) { var xx = 8; while (xx < w - 16) { var bw = 7 + r() * 13, bh = 30 + r() * 18; rect(c, xx, i * 58 + 54 - bh, bw, bh, cols[Math.floor(r() * 7)]); if (r() < .4) rect(c, xx, i * 58 + 60 - bh, bw, 3, "#E9BE62"); xx += bw + 1.5; } rect(c, 0, i * 58 + 54, w, 7, "#5B2C22"); }
          rect(c, 0, 0, 8, h, "#5B2C22"); rect(c, w - 8, 0, 8, h, "#5B2C22");
        });
      }
      shelf(-20, -30, 200, 600, 0); shelf(195, 30, 130, 520, 0); shelf(345, 90, 90, 420, 0); shelf(640, 60, 120, 480, 0); shelf(780, -30, 210, 600, 0);
      circ(c, 535, 190, 98, "#FFB347"); circ(c, 535, 190, 78, "#FFE0A0"); for (var i = 0; i < 4; i++) { var a = i * .785; line(c, [[535 - Math.cos(a) * 98, 190 - Math.sin(a) * 98], [535 + Math.cos(a) * 98, 190 + Math.sin(a) * 98]], "#3A141A", 7); }
      shelf(470, 330, 150, 330, 1.18);
      line(c, [[250, 0], [300, 540]], "#D9A24A", 8); line(c, [[290, 0], [340, 540]], "#D9A24A", 8); for (i = 0; i < 13; i++) line(c, [[252 + i * 3.8, 20 + i * 41], [292 + i * 3.8, 20 + i * 41]], "#D9A24A", 6);
      function flames(base, amp, col, n) { var p = [[0, H]]; for (var i = 0; i <= n; i++) { var x = i / n * W; p.push([x, base - (i % 2 ? amp * (.5 + r()) : amp * .1 * r())]); } p.push([W, H]); poly(c, p, col); }
      flames(490, 170, "rgba(214,54,24,.85)", 26); flames(520, 130, "#FF8A24", 32); flames(545, 95, "#FFD65C", 40);
      for (i = 0; i < 46; i++) at(c, r() * W, r() * 430, r() * 6, .6 + r() * .9, function () { poly(c, [[-13, -17], [13, -14], [11, 17], [-14, 14]], r() < .3 ? "#FFC46B" : "#FBEBD0"); rect(c, -8, -8, 14, 2, "#8C5A4A"); rect(c, -8, -2, 16, 2, "#8C5A4A"); rect(c, -8, 4, 10, 2, "#8C5A4A"); });
      for (i = 0; i < 120; i++) circ(c, r() * W, r() * H, 1 + r() * 2.6, r() < .5 ? "#FFD65C" : "#FF7A2A");
      hero(c, 420, 280, 1.3, -.3, "#14070D", "#FFD65C");
    },
    carnival: function (c, r) {
      rect(c, 0, 0, W, H, grad(c, 0, 0, 0, H, ["#2B0F3A", "#A3165E", "#FF8A3C", "#FFD25A"]));
      circ(c, 500, 440, 150, "#FFF0B0");
      for (var i = 0; i < 16; i++) { var bx = i * 66 - 20, bh = 110 + r() * 170; rect(c, bx, 440 - bh, 60, bh + 110, ["#3B1450", "#4B1A5E", "#2F1044"][i % 3]); for (var y = 456 - bh; y < 430; y += 26) for (var x = 9; x < 52; x += 17) if (r() < .6) rect(c, bx + x, y, 9, 13, r() < .5 ? "#FFD25A" : "#FF7FA6"); }
      function puppet(x, y, s, a, skin, hat, cloth) { at(c, x, y, a, s, function () {
        poly(c, [[-62, 40], [62, 40], [104, 240], [-104, 240]], cloth); for (var k = 0; k < 6; k++) poly(c, [[-62 + k * 21, 40], [-52 + k * 21, 40], [-70 + k * 36, 240], [-92 + k * 36, 240]], "rgba(255,255,255,.22)");
        line(c, [[-60, 60], [-128, 20], [-150, -44]], cloth, 25); line(c, [[60, 60], [130, 96], [164, 60]], cloth, 25); circ(c, -152, -52, 17, skin); circ(c, 168, 54, 17, skin);
        circ(c, 0, -20, 74, skin); circ(c, -27, -32, 17, "#fff"); circ(c, 27, -32, 17, "#fff"); circ(c, -22, -30, 8, "#1D0A28"); circ(c, 32, -30, 8, "#1D0A28");
        circ(c, -42, 4, 13, "#E5476A"); circ(c, 42, 4, 13, "#E5476A"); poly(c, [[-9, -20], [9, -20], [0, 6]], "rgba(0,0,0,.25)");
        c.beginPath(); c.arc(0, 8, 34, .1, 3.04); c.closePath(); c.fillStyle = "#7A0F2C"; c.fill(); rect(c, -28, 11, 56, 8, "#fff");
        poly(c, [[-80, -72], [80, -72], [52, -104], [-52, -104]], hat); for (k = -2; k < 3; k++) { c.beginPath(); c.ellipse(k * 22, -138 + Math.abs(k) * 9, 10, 44, k * .28, 0, 7); c.fillStyle = k % 2 ? "#FFD25A" : "#13A89A"; c.fill(); }
      }); }
      puppet(180, 250, .95, -.06, "#8A4B2C", "#13A89A", "#F2B705"); puppet(780, 220, 1.2, .08, "#C9764A", "#F2B705", "#0B8A7D");
      rect(c, 330, 410, 300, 60, "#D9126B"); poly(c, [[310, 410], [650, 410], [620, 372], [340, 372]], "#F2B705"); for (i = 0; i < 12; i++) circ(c, 342 + i * 25, 424, 6, "#FFF6CF"); circ(c, 390, 474, 26, "#1D0A28"); circ(c, 570, 474, 26, "#1D0A28"); circ(c, 390, 474, 10, "#F2B705"); circ(c, 570, 474, 10, "#F2B705");
      for (var k = 0; k < 2; k++) { for (i = 0; i <= 24; i++) { x = i * 40; y = 40 + k * 40 + Math.sin(i / 24 * 3.14 * (2 + k)) * 34; poly(c, [[x, y], [x + 32, y], [x + 16, y + 34]], ["#F2B705", "#13A89A", "#FFF6CF", "#FF5C8A"][i % 4]); } }
      rect(c, 0, 496, W, 44, "#2B0F3A");
      for (i = 0; i < 260; i++) at(c, r() * W, r() * H, r() * 6, 1, function () { rect(c, 0, 0, 5 + r() * 8, 4 + r() * 4, ["#F2B705", "#13A89A", "#FFF6CF", "#FF5C8A", "#5BC0F2"][Math.floor(r() * 5)]); });
      hero(c, 478, 268, 1.25, -.15, "#1D0A28", "#13A89A");
    },
    spring: function (c, r) {
      rect(c, 0, 0, W, H, grad(c, 0, 0, 0, H, ["#7FD0C6", "#D4F0C4", "#FFF1B8"]));
      c.lineCap = "round";
      for (var i = 0; i < 9; i++) { c.beginPath(); c.arc(480, 620, 210 + i * 62, Math.PI, 0); c.strokeStyle = "rgba(255,255,255,.55)"; c.lineWidth = 5; c.stroke(); } for (i = 0; i <= 12; i++) { var a = Math.PI + i / 12 * Math.PI; line(c, [[480 + Math.cos(a) * 210, 620 + Math.sin(a) * 210], [480 + Math.cos(a) * 760, 620 + Math.sin(a) * 760]], "rgba(255,255,255,.45)", 4); }
      function stem(x0, y0, cx, cy, x1, y1, w, col) { c.beginPath(); c.moveTo(x0, y0); c.quadraticCurveTo(cx, cy, x1, y1); c.strokeStyle = col; c.lineWidth = w; c.stroke(); }
      function flower(x, y, s, n, c1, c2, core) { at(c, x, y, r(), s, function () { for (var l = 0; l < 2; l++) for (var i = 0; i < n; i++) { c.save(); c.rotate(i / n * 6.283 + l * .3); c.beginPath(); c.moveTo(0, 0); c.bezierCurveTo(-46 + l * 12, -40, -34 + l * 8, -120 + l * 34, 0, -132 + l * 36); c.bezierCurveTo(34 - l * 8, -120 + l * 34, 46 - l * 12, -40, 0, 0); c.fillStyle = l ? c2 : c1; c.fill(); c.strokeStyle = "rgba(90,10,60,.25)"; c.lineWidth = 2; c.beginPath(); c.moveTo(0, -20); c.lineTo(0, -96); c.stroke(); c.restore(); } circ(c, 0, 0, 30, core); for (i = 0; i < 16; i++) circ(c, Math.cos(i * 2.4) * i * 1.6, Math.sin(i * 2.4) * i * 1.6, 3.4, "#7A3B0E"); }); }
      stem(120, 560, 60, 300, 210, 170, 34, "#2F7D4A"); stem(840, 560, 960, 340, 760, 210, 42, "#256B40"); stem(470, 560, 430, 420, 520, 90, 20, "#3F9A5B"); stem(-20, 420, 300, 330, 640, 480, 30, "#2F7D4A"); stem(400, 540, 700, 380, 990, 420, 24, "#3F9A5B");
      flower(520, 90, .7, 8, "#F7B5D0", "#EE7DAE", "#FFD54A"); flower(205, 165, 1.35, 9, "#E23D6D", "#F57A9A", "#FFD54A"); flower(765, 205, 1.75, 11, "#7A3FB0", "#A974DC", "#FFC928");
      for (i = 0; i < 16; i++) { var x = r() * W; at(c, x, 548, (r() - .5) * 1.4, 1 + r() * .9, function () { c.beginPath(); c.moveTo(0, 0); c.bezierCurveTo(-34, -40, -18, -100, 0, -118); c.bezierCurveTo(20, -100, 34, -40, 0, 0); c.fillStyle = ["#1D5A36", "#2F7D4A", "#164A2B"][i % 3]; c.fill(); }); }
      for (i = 0; i < 5; i++) at(c, 330 + r() * 340, 70 + r() * 240, r() - .5, .8 + r() * .5, function () { c.beginPath(); c.ellipse(-7, -13, 9, 20, -.7, 0, 7); c.ellipse(9, -13, 9, 20, .7, 0, 7); c.fillStyle = "rgba(255,255,255,.8)"; c.fill(); c.beginPath(); c.ellipse(0, 0, 21, 12, 0, 0, 7); c.fillStyle = "#F2A81D"; c.fill(); rect(c, -8, -12, 6, 24, "#1C1A12"); rect(c, 5, -11, 6, 22, "#1C1A12"); });
      for (i = 0; i < 150; i++) circ(c, r() * W, r() * H, 1.5 + r() * 4, "rgba(255,214,70,.75)");
      hero(c, 450, 350, 1.3, -.2, "#10331F", "#E23D6D");
    },
    fall: function (c, r) {
      rect(c, 0, 0, W, H, grad(c, 0, 0, 0, H, ["#2E7FCB", "#8CC7F0", "#DDF0FA"]));
      // the ground, far below
      c.save(); c.beginPath(); c.ellipse(480, 640, 720, 190, 0, 0, 7); c.fillStyle = "#7FA38C"; c.fill(); c.clip();
      for (var i = -14; i < 15; i++) { line(c, [[480 + i * 26, 440], [480 + i * 110, 560]], "#DCE8DC", 2); } for (i = 0; i < 9; i++) line(c, [[-300, 456 + i * i * 2.2], [1300, 456 + i * i * 2.2]], "#DCE8DC", 1.5);
      for (i = 0; i < 80; i++) rect(c, r() * W, 462 + r() * 78, 5 + r() * 14, 4 + r() * 8, ["#5E8571", "#B9C9BE", "#8C9FA8"][i % 3]); c.restore();
      function cloud(x, y, s, a) { c.fillStyle = "rgba(255,255,255," + a + ")"; [[0, 0, 40], [44, 8, 30], [-44, 10, 28], [14, -22, 30]].forEach(function (p) { c.beginPath(); c.arc(x + p[0] * s, y + p[1] * s, p[2] * s, 0, 7); c.fill(); }); }
      cloud(120, 380, 1, .75); cloud(820, 420, 1.2, .7); cloud(700, 80, .8, .6);
      at(c, 560, 230, .5, 1, function () {
        rect(c, -110, -330, 190, 600, "#D9E4EC"); rect(c, 80, -330, 74, 600, "#5F86A8");
        for (var y = -318; y < 255; y += 30) { for (var x = -100; x < 72; x += 29) rect(c, x, y, 22, 19, r() < .16 ? "#FFE27A" : r() < .12 ? "#0D2340" : "#3F83B8"); for (x = 86; x < 146; x += 21) rect(c, x, y, 15, 19, r() < .15 ? "#FFE27A" : "#2B5478"); }
        rect(c, -110, -40, 264, 9, "#C8102E"); poly(c, [[-110, 270], [-84, 300], [-50, 276], [-14, 320], [30, 282], [80, 306], [154, 270]], "#8FA3B2"); rect(c, -40, -378, 70, 48, "#B8C8D4"); rect(c, -8, -440, 7, 62, "#C8102E");
        poly(c, [[-110, 60], [-72, 74], [-84, 110], [-58, 140], [-110, 152]], "#0D2340");
      });
      for (i = 0; i < 46; i++) { x = r() * W; var y = r() * H; line(c, [[x, y], [x, y - 24 - r() * 80]], "rgba(255,255,255,.6)", 1 + r() * 2.4); }
      for (i = 0; i < 42; i++) at(c, 200 + r() * 660, r() * 500, r() * 6, .5 + r(), function () { poly(c, [[-10, -13], [10, -11], [9, 13], [-11, 11]], "#fff"); });
      at(c, 300, 130, .3, 1, function () { rect(c, -26, -5, 52, 9, "#7A5A3C"); rect(c, -23, 4, 5, 25, "#4B3826"); rect(c, 18, 4, 5, 25, "#4B3826"); }); at(c, 850, 200, -.7, 1, function () { rect(c, -14, -34, 28, 34, "#0D2340"); rect(c, -18, 0, 36, 9, "#0D2340"); rect(c, -2, 9, 5, 18, "#0D2340"); });
      at(c, 110, 160, -.12, 1, function () { c.beginPath(); c.arc(0, 0, 66, Math.PI, 0); c.fillStyle = "#C8102E"; c.fill(); poly(c, [[-22, 0], [0, -66], [22, 0]], "#fff"); [-66, -22, 22, 66].forEach(function (x) { line(c, [[x, 0], [0, 86]], "#0D2340", 1.6); }); rect(c, -9, 84, 18, 25, "#0D2340"); });
      hero(c, 330, 330, 1.35, .32, "#0D2340", "#C8102E");
    }
  };

  var cache = {};
  function scene(key) {
    if (cache[key]) return cache[key];
    var cv = document.createElement("canvas"); cv.width = W; cv.height = H;
    draw[key](cv.getContext("2d"), rng(4242)); return cache[key] = cv;
  }
  function paint(target, key) { target.width = W; target.height = H; target.getContext("2d").drawImage(scene(key), 0, 0); }

  function style(target, key, mode) {
    var src = scene(key), w = 640, h = 360, c;
    target.width = w; target.height = h; c = target.getContext("2d", { willReadFrequently: true });
    if (mode === "RS1") { c.drawImage(src, 0, 0, w, h); return; }
    if (mode === "RS2") {
      var lw = 200, lh = 112, t = document.createElement("canvas"); t.width = lw; t.height = lh; var tc = t.getContext("2d"); tc.drawImage(src, 0, 0, lw, lh);
      var im = tc.getImageData(0, 0, lw, lh), p = im.data, B = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
      for (var i = 0; i < p.length; i += 4) { var n = i / 4, th = (B[(n % lw % 4) + (Math.floor(n / lw) % 4) * 4] / 16 - .5) * 46; for (var k = 0; k < 3; k++) p[i + k] = Math.round((p[i + k] + th) / 51) * 51; }
      tc.putImageData(im, 0, 0); c.imageSmoothingEnabled = false; c.drawImage(t, 0, 0, w, h); return;
    }
    c.drawImage(src, 0, 0, w, h);
    var img = c.getImageData(0, 0, w, h), d = img.data, L = new Float32Array(w * h);
    for (i = 0; i < L.length; i++) L[i] = d[i * 4] * .3 + d[i * 4 + 1] * .59 + d[i * 4 + 2] * .11;
    var x, y, o;
    if (mode === "RS3") {
      for (y = 1; y < h - 1; y++) for (x = 1; x < w - 1; x++) {
        o = y * w + x; var gx = L[o + 1] - L[o - 1] + (L[o + 1 + w] - L[o - 1 + w] + L[o + 1 - w] - L[o - 1 - w]) * .5, gy = L[o + w] - L[o - w] + (L[o + w + 1] - L[o - w + 1] + L[o + w - 1] - L[o - w - 1]) * .5;
        var e = Math.abs(gx) + Math.abs(gy) > 62, dark = L[o] < 58 || (L[o] < 105 && (x + y) % 5 === 0);
        for (k = 0; k < 3; k++) d[o * 4 + k] = e || dark ? 14 : Math.min(255, Math.round(d[o * 4 + k] / 64) * 64 + 16);
      }
      c.putImageData(img, 0, 0); return;
    }
    if (mode === "RS4") {
      c.fillStyle = "#F7F3EA"; c.fillRect(0, 0, w, h); c.globalCompositeOperation = "multiply";
      [["#00A0D8", 0, .26, 1.5, 0], ["#E6327F", 1, 1.31, -1.5, 1], ["#FFD400", 2, 0, 0, -1.5], ["#1A1A1A", 3, .78, 0, 0]].forEach(function (ink) {
        c.fillStyle = ink[0]; var s = 5.2, ca = Math.cos(ink[2]), sa = Math.sin(ink[2]); c.beginPath();
        for (var u = -130; u < 130; u++) for (var v = -130; v < 130; v++) {
          var X = w / 2 + (u * ca - v * sa) * s, Y = h / 2 + (u * sa + v * ca) * s; if (X < 0 || Y < 0 || X >= w || Y >= h) continue;
          var q = (Math.floor(Y) * w + Math.floor(X)) * 4, amt = ink[1] < 3 ? 1 - d[q + ink[1]] / 255 : Math.max(0, .42 - L[q / 4] / 255) * 1.9, R = Math.sqrt(amt) * s * .56;
          if (R > .5) { c.moveTo(X + ink[3] + R, Y + ink[4]); c.arc(X + ink[3], Y + ink[4], R, 0, 7); }
        }
        c.fill();
      });
      c.globalCompositeOperation = "source-over"; return;
    }
    var out = c.createImageData(w, h), z = out.data, rr = rng(99), tear = 0;
    for (y = 0; y < h; y++) {
      if (rr() < .035) tear = (rr() - .5) * 26; else tear *= .8;
      for (x = 0; x < w; x++) {
        o = (y * w + x) * 4; var g = function (off, ch) { var xx = Math.max(0, Math.min(w - 1, Math.round(x + off + tear))); return d[(y * w + xx) * 4 + ch]; };
        var nz = (rr() - .5) * 44, sl = y % 3 === 0 ? .74 : 1;
        z[o] = (g(-6, 0) * .75 + g(-10, 0) * .25 + nz) * sl; z[o + 1] = (g(0, 1) + nz) * sl; z[o + 2] = (g(6, 2) * .75 + g(11, 2) * .25 + nz + 10) * sl; z[o + 3] = 255;
      }
    }
    c.putImageData(out, 0, 0);
  }
  return { paint: paint, style: style };
})();
