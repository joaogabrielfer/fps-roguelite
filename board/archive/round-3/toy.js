// Side-view toy of movement idea M1. Units: metres and seconds, y points up.
// sim() is pure so it can be tested in Node; startToy() draws it.
var Toy = (function () {
  var RUN = 10, G = 26, PERFECT = 0.12, SOFT = 42;

  function ground(x) {
    return 3.2 * Math.sin(x / 19) + 1.7 * Math.sin(x / 8.3 + 1) + 2.2 * Math.sin(x / 47 + 2);
  }
  function slope(x) { return (ground(x + 0.05) - ground(x - 0.05)) / 0.1; }

  function create() {
    var s = { x: 0, y: ground(0), vx: RUN, vy: 0, on: true, slide: false, slam: false,
      t: 0, jumpAt: -9, slideAt: -9, landAt: -9, fall: 0, landPaid: true, best: RUN, msg: "", msgAt: -9, good: false,
      foes: [], nextFoe: 26, bounces: 0, seed: 7,
      gear: {}, dashAt: -9, airJump: true, pogo: 0 };
    return s;
  }
  function rnd(s) { s.seed = (s.seed * 16807) % 2147483647; return s.seed / 2147483647; }
  function say(s, m, good) { s.msg = m; s.msgAt = s.t; s.good = !!good; }
  // Every gain shrinks as you approach the soft cap.
  function gain(s, dv) { s.vx += dv * Math.max(0, 1 - s.vx / SOFT); }

  // input: {jump, slide} are held keys; jumpHit, slideHit are true on the frame they are pressed
  function sim(s, dt, input) {
    s.t += dt;
    if (input.jumpHit) s.jumpAt = s.t;
    if (input.slideHit) s.slideAt = s.t;

    // Dash: a burst forward. During a slam, the whole fall turns sideways.
    if (s.gear.dash && input.dashHit && s.t - s.dashAt > 1.1) {
      s.dashAt = s.t;
      if (!s.on && s.slam) { gain(s, -s.vy * 0.4); say(s, "Dash: the slam went sideways", true); } else { gain(s, 9); say(s, "Dash"); }
      if (!s.on) { s.vy = 2; s.slam = false; }
    }

    if (s.on) {
      s.airJump = true;
      var m = slope(s.x), c = 1 / Math.sqrt(1 + m * m);
      var sinceLand = s.t - s.landAt;

      // Pressing slide just after touching down still counts as perfect.
      if (!s.landPaid && input.slideHit && sinceLand <= PERFECT) {
        gain(s, s.fall * 0.34); s.landPaid = true; s.slide = true; say(s, "Perfect: all of the fall became speed", true);
      }
      if (input.slideHit && !s.slide) {
        s.slide = true;
        if (s.vx < 14 && s.landPaid) { s.vx += 3; say(s, "Slide boost"); }
      }
      if (!input.slide) s.slide = false;

      s.vx -= G * m * c * c * (s.slide ? 0.75 : 0.25) * dt;
      if (s.gear.skates) s.vx -= Math.max(0, s.vx - RUN) * 0.16 * dt;
      else if (s.slide) s.vx -= Math.max(1.1, (s.vx - RUN) * 0.62) * dt;
      else if (s.vx > RUN) s.vx = Math.max(RUN, s.vx - 9 * dt);
      if (s.vx < RUN && !s.slide) s.vx = Math.min(RUN, s.vx + 16 * dt);
      s.vx = Math.max(3, s.vx);

      if (s.t - s.jumpAt <= 0.1) {
        s.jumpAt = -9;
        var up = s.slide ? 12.5 : 9;
        if (sinceLand <= PERFECT && s.fall > 14) { up += s.fall * 0.32; say(s, "Perfect: the fall became height", true); }
        else if (s.slide) say(s, "Slide jump: higher");
        s.vy = up + Math.max(0, m) * s.vx * 0.6;
        s.on = false; s.slide = false; s.slam = false; s.landPaid = true;
      } else {
        s.x += s.vx * dt;
        var g = ground(s.x);
        // Leave the ground when a crest drops away faster than gravity can follow.
        var follow = (g - s.y) / dt;
        if (s.vx > 17 && s.lastFollow !== undefined && follow < s.lastFollow - G * dt * 1.6 && s.lastFollow > 1) {
          s.vy = s.lastFollow; s.on = false; s.slide = false; s.slam = false; s.y += s.vy * dt;
        } else s.y = g;
        s.lastFollow = follow;
      }
    } else {
      if (s.gear.double && s.airJump && input.jumpHit) { s.airJump = false; s.jumpAt = -9; s.vy = Math.max(s.vy, 0) + 9.5; s.slam = false; say(s, "Double jump"); }
      if (input.slideHit && !s.slam) { s.slam = true; s.vy = Math.min(s.vy, -20); say(s, "Slam"); }
      s.vy -= G * (s.slam ? 1.7 : 1) * dt;
      s.x += s.vx * dt; s.y += s.vy * dt;

      if (s.vy < 0) for (var i = 0; i < s.foes.length; i++) {
        var f = s.foes[i];
        if (!f.dead && Math.abs(f.x - s.x) < 1.7 && Math.abs(f.y + 1 - s.y) < 1.6) {
          f.dead = s.t; s.vy = Math.max(13, -s.vy * 0.62); s.slam = false; s.bounces++; s.airJump = true;
          if (s.gear.pogo && input.jump) { s.pogo = Math.min(3, s.pogo + 1); s.vy += s.pogo * 3; }
          gain(s, 2); say(s, "Bounced off an enemy", true); break;
        }
      }
      var gy = ground(s.x);
      if (s.y <= gy) {
        s.fall = Math.min(48, Math.max(0, -s.vy + slope(s.x) * s.vx * 0.5));
        s.y = gy; s.vy = 0; s.on = true; s.landAt = s.t; s.lastFollow = undefined; s.landPaid = false;
        if (s.slam || input.slide) {
          var justPressed = s.t - s.slideAt <= PERFECT;
          if (justPressed) { gain(s, s.fall * 0.34); s.slide = true; s.landPaid = true; say(s, "Perfect: all of the fall became speed", true); }
          else if (input.slide) { gain(s, s.fall * 0.17); s.slide = true; s.landPaid = true; say(s, "Half of the fall became speed"); }
        }
        s.slam = false;
        if (s.gear.pogo && input.jump && !input.slide) { s.on = false; s.landPaid = true; s.vy = 8 + s.fall * 0.3; s.pogo = 0; say(s, "Pogo"); }
      }
    }
    s.best = Math.max(s.best, s.vx);

    while (s.nextFoe < s.x + 90) {
      var fly = rnd(s) < 0.5;
      s.foes.push({ x: s.nextFoe, y: ground(s.nextFoe) + (fly ? 4 + rnd(s) * 5 : 0), fly: fly, dead: 0 });
      s.nextFoe += 11 + rnd(s) * 20;
    }
    if (s.foes.length && s.foes[0].x < s.x - 40) s.foes.shift();
    return s;
  }

  // Plays the toy while nobody is holding the controls.
  function bot(s, b) {
    var inp = { jump: false, slide: false, jumpHit: false, slideHit: false };
    if (s.on) {
      // Every other landing: straight back up for height, otherwise slide for speed.
      if (b.high && s.t - s.landAt < 0.05) { inp.jumpHit = true; b.high = false; b.slammed = false; }
      else {
        inp.slide = true;
        if (!s.slide) inp.slideHit = !b.held;
        if (s.t - s.landAt > 0.22 && slope(s.x) > -0.12) { inp.jumpHit = true; b.high = true; b.slammed = false; }
      }
    } else {
      var h = s.y - ground(s.x);
      if (!b.slammed && s.vy < -1) { inp.slideHit = true; b.slammed = true; }
      else if (!b.high && b.slammed && s.slam && h < -s.vy * 0.07 && !b.held) { inp.slideHit = true; inp.slide = true; }
    }
    b.held = inp.slide;
    return inp;
  }

  function startToy(canvas, hooks) {
    var ctx = canvas.getContext("2d"), s = create(), b = {}, trail = [];
    var held = { jump: false, slide: false, dash: false }, hit = { jump: false, slide: false, dash: false };
    var auto = true, acc = 0, last = 0, visible = true, cam = { y: 0, z: 1 };
    var still = matchMedia("(prefers-reduced-motion: reduce)").matches;
    var JUMP = { Space: 1, KeyW: 1, ArrowUp: 1 }, SLIDE = { KeyS: 1, ArrowDown: 1 }, DASH = { KeyD: 1, ArrowRight: 1 };
    function keyOf(c) { return JUMP[c] ? "jump" : SLIDE[c] ? "slide" : DASH[c] ? "dash" : null; }

    function take() { if (auto) { auto = false; hooks.onControl(true); } }
    function press(k) { take(); if (!held[k]) hit[k] = true; held[k] = true; }
    function release(k) { held[k] = false; }
    canvas.addEventListener("keydown", function (e) {
      var k = keyOf(e.code);
      if (!k || e.metaKey || e.altKey || e.ctrlKey) return;
      e.preventDefault(); if (!e.repeat) press(k);
    });
    canvas.addEventListener("keyup", function (e) {
      var k = keyOf(e.code); if (k) release(k);
    });
    canvas.addEventListener("blur", function () { held.jump = held.slide = held.dash = false; });
    canvas.addEventListener("pointerdown", function () { canvas.focus(); take(); });

    function step(dt) {
      var inp = auto ? bot(s, b) : { jump: held.jump, slide: held.slide, jumpHit: hit.jump, slideHit: hit.slide, dashHit: hit.dash };
      hit.jump = hit.slide = hit.dash = false;
      sim(s, dt, inp);
    }

    function draw() {
      var w = canvas.clientWidth, h = canvas.clientHeight, d = Math.min(2, devicePixelRatio || 1);
      if (canvas.width !== Math.round(w * d)) { canvas.width = Math.round(w * d); canvas.height = Math.round(h * d); }
      var st = getComputedStyle(document.documentElement), col = function (n) { return st.getPropertyValue(n).trim(); };
      ctx.setTransform(d, 0, 0, d, 0, 0);
      ctx.fillStyle = col("--panel"); ctx.fillRect(0, 0, w, h);
      var px = Math.max(9, Math.min(17, w / 62)) * cam.z, ox = w * 0.3;
      var X = function (x) { return ox + (x - s.x) * px; }, Y = function (y) { return h * 0.62 - (y - cam.y) * px; };

      // Distance posts, every 10 m
      ctx.fillStyle = col("--muted"); ctx.strokeStyle = col("--line"); ctx.lineWidth = 1; ctx.font = "12px Atkinson Hyperlegible, sans-serif";
      for (var p = Math.floor((s.x - 40) / 10) * 10; X(p) < w + 40; p += 10) {
        if (X(p) < -40) continue;
        ctx.beginPath(); ctx.moveTo(X(p), 0); ctx.lineTo(X(p), Y(ground(p))); ctx.stroke();
        if (p >= 0 && p % 50 === 0) ctx.fillText(p + " m", X(p) + 6, h - 14 > Y(ground(p)) ? 22 : 22);
      }
      // Ground
      ctx.beginPath(); ctx.moveTo(-5, h + 5);
      for (var sx = -5; sx <= w + 6; sx += 6) ctx.lineTo(sx, Y(ground(s.x + (sx - ox) / px)));
      ctx.lineTo(w + 5, h + 5); ctx.closePath(); ctx.fillStyle = col("--ink"); ctx.fill();

      // Trail: thicker when faster
      for (var i = 1; i < trail.length; i++) {
        var a = trail[i - 1], c = trail[i];
        ctx.globalAlpha = i / trail.length; ctx.strokeStyle = col("--accent"); ctx.lineCap = "round";
        ctx.lineWidth = Math.max(1.5, (c.v - 7) * 0.45);
        ctx.beginPath(); ctx.moveTo(X(a.x), Y(a.y + 0.9)); ctx.lineTo(X(c.x), Y(c.y + 0.9)); ctx.stroke();
      }
      ctx.globalAlpha = 1;

      s.foes.forEach(function (f) {
        var fx = X(f.x), fy = Y(f.y), r = px * 0.95;
        if (f.dead) {
          var k = (s.t - f.dead) * 3; if (k > 1) return;
          ctx.globalAlpha = 1 - k; ctx.strokeStyle = col("--second"); ctx.lineWidth = 4;
          ctx.beginPath(); ctx.arc(fx, fy - r, r * (1 + k * 2.4), 0, 7); ctx.stroke(); ctx.globalAlpha = 1; return;
        }
        ctx.fillStyle = col("--second");
        ctx.beginPath(); ctx.arc(fx, fy - r, r, Math.PI, 0); ctx.lineTo(fx + r, fy); ctx.lineTo(fx - r, fy); ctx.closePath(); ctx.fill();
        if (f.fly) { ctx.fillRect(fx - r * 2, fy - r * 1.15, r * 4, r * 0.3); }
        ctx.fillStyle = col("--panel"); ctx.fillRect(fx - r * 0.55, fy - r * 1.1, r * 0.35, r * 0.4); ctx.fillRect(fx + r * 0.1, fy - r * 1.1, r * 0.35, r * 0.4);
      });

      // Player
      ctx.save(); ctx.translate(X(s.x), Y(s.y));
      var ang = s.on ? -Math.atan(slope(s.x)) : Math.max(-0.5, Math.min(1.1, -s.vy / 40));
      ctx.rotate(ang);
      var low = s.on && s.slide, ph = px * (low ? 1.05 : 1.9), pw = px * (low ? 1.9 : 0.95);
      ctx.fillStyle = col("--accent"); ctx.strokeStyle = col("--ink"); ctx.lineWidth = 2;
      ctx.beginPath(); ctx.rect(-pw / 2, -ph, pw, ph); ctx.fill(); ctx.stroke();
      ctx.fillStyle = col("--ink"); ctx.fillRect(pw * 0.1, -ph * 0.72, pw * 0.55 + px * 0.5, px * 0.28);
      ctx.restore();
      hooks.onFrame(s, auto);
    }

    function frame(now) {
      if (visible) {
        var dt = Math.min(0.05, (now - last) / 1000 || 0); last = now; acc += dt;
        while (acc >= 1 / 120) { step(1 / 120); acc -= 1 / 120; }
        trail.push({ x: s.x, y: s.y, v: s.vx }); if (trail.length > 46) trail.shift();
        cam.y += (s.y * 0.75 + ground(s.x) * 0.25 - cam.y) * 0.09;
        var hAbove = Math.max(0, s.y - ground(s.x)); cam.z += (Math.max(0.55, 1 - hAbove / 45 - Math.max(0, s.vx - 15) / 90) - cam.z) * 0.05;
        draw();
      } else last = now;
      if (!still || !auto) requestAnimationFrame(frame); else idle = true;
    }
    var idle = false;
    new IntersectionObserver(function (e) { visible = e[0].isIntersecting; }).observe(canvas);

    // Warm up so the first frame already shows something happening.
    for (var i = 0; i < 1010; i++) { step(1 / 120); if (i % 2) { trail.push({ x: s.x, y: s.y, v: s.vx }); if (trail.length > 46) trail.shift(); } }
    cam.y = s.y;
    function wake() { if (idle) { idle = false; last = performance.now(); requestAnimationFrame(frame); } }
    canvas.addEventListener("pointerdown", wake); canvas.addEventListener("keydown", wake);
    requestAnimationFrame(function (t) { last = t; frame(t); });
    return {
      press: function (k) { press(k); wake(); }, release: release,
      restart: function () { var g = s.gear; s = create(); s.gear = g; trail = []; take(); wake(); canvas.focus(); },
      gear: function (g) { s.gear = g; },
      redraw: function () { draw(); }
    };
  }
  return { create: create, sim: sim, bot: bot, ground: ground, start: startToy };
})();
if (typeof module !== "undefined") module.exports = Toy;
