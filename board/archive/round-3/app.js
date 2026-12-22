(function () {
  var KEY = "fps-board-r3", root = document.documentElement;
  var $ = function (id) { return document.getElementById(id); };
  var esc = function (s) { return String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/"/g, "&quot;"); };
  var blank = function () { return { v: {}, c: {}, n: {}, s: {}, skin: "tape", bench: { parts: { Muzzle: "SG1", Underside: "SG10", Action: "SG5" }, shape: "Drum", load: "Rot" }, guns: [], clock: { per: 2, cap: 60, drain: 2.5, help: true }, clockTouched: false, gear: {} }; };
  var state = blank(), toy;
  var worlds = BOARD.sections[0].blocks[0].items;
  var PARTS = {}; BOARD.sections.forEach(function (s) { s.blocks.forEach(function (b) { if (/^p-/.test(b.id)) b.items.forEach(function (i) { PARTS[i.id] = i; }); }); });
  function on(hex) { var n = parseInt(hex.slice(1), 16); return ((n >> 16) * .3 + (n >> 8 & 255) * .59 + (n & 255) * .11) > 125 ? "#14181E" : "#FFFFFF"; }

  /* ---------- building the page ---------- */
  function verdict(i) {
    return '<div class="verdict" role="group" aria-label="Verdict on ' + esc(i.name) + '">' + ["keep", "maybe", "cut"].map(function (v) {
      return '<button type="button" data-id="' + i.id + '" data-set="' + v + '" aria-pressed="false">' + v[0].toUpperCase() + v.slice(1) + "</button>"; }).join("") + "</div>";
  }
  function nameCell(i, extra) {
    var meta = [i.id]; if (i.cost) meta.push(i.cost + (i.cost > 1 ? " points" : " point")); if (extra) meta.push(extra); if (i.tag) meta.push(i.tag); if (i.star) meta.push("my pick");
    return '<div class="name"><span class="nm">' + esc(i.name) + '</span><span class="id">' + esc(meta.join(", ")) + "</span>" + (i.tier ? '<span class="tier" data-t="' + i.tier + '">' + i.tier + "</span>" : "") + "</div>";
  }
  function listBlock(b) {
    var cols = b.cols || (b.layout === "weapons" ? ["Unique parts"] : b.layout === "tomes" ? ["Levels up by, and base effect", "Possible inscriptions"] : null);
    var cls = cols && cols.length === 3 ? " c3" : cols && cols.length === 2 ? " c2" : "";
    var h = '<div class="block"><div class="bh"><h3>' + esc(b.title) + "</h3>" + (b.limit ? '<span class="count" id="count-' + b.id + '"></span>' : "") + "</div>" + (b.intro ? "<p>" + esc(b.intro) + "</p>" : "") + '<div class="rows">';
    if (cols && b.layout !== "weapons") h += '<div class="row colhead' + cls + '"><span>Name</span>' + cols.map(function (c) { return "<span>" + esc(c) + "</span>"; }).join("") + '<span class="vspace">Your call</span></div>';
    b.items.forEach(function (i) {
      var cells;
      if (b.layout === "table") cells = i.f.map(function (t, k) { return '<div><span class="lab">' + esc(cols[k]) + ": </span>" + esc(t) + "</div>"; }).join("");
      else if (b.layout === "tomes") cells = "<div><b>" + esc(i.by) + ".</b> " + esc(i.base) + "</div><ul>" + i.ins.map(function (t) { return "<li>" + esc(t) + "</li>"; }).join("") + "</ul>";
      else if (b.layout === "weapons") cells = "<div><b>" + esc(i.link) + ".</b> " + esc(i.parts) + "</div>";
      else cells = "<div>" + esc(i.text) + "</div>";
      h += '<div class="row' + cls + '" data-row="' + i.id + '">' + nameCell(i) + cells + verdict(i) + "</div>";
    });
    return h + "</div></div>";
  }
  function choiceBlock(b) {
    return '<div class="block"><h3>' + esc(b.title) + "</h3>" + (b.q ? "<p>" + esc(b.q) + "</p>" : "") + '<div class="opts' + (b.visual ? ' visual' : '') + '">' + b.options.map(function (o) {
      return '<button type="button" class="opt" data-group="' + b.id + '" data-opt="' + o.id + '" aria-pressed="false">' + (b.visual ? '<canvas data-style="' + o.id + '" width="640" height="360"></canvas>' : "") +
        "<b>" + esc(o.name) + "</b><span>" + esc(o.text) + '</span><span class="mine">' + o.id + (o.star ? ", my pick" : "") + "</span></button>"; }).join("") + "</div></div>";
  }
  var build = {
    list: listBlock, choice: choiceBlock,
    worlds: function (b) {
      return "<div>" + b.items.map(function (w) {
        return '<article class="world" data-row="' + w.id + '" data-world="' + w.key + '"><canvas width="960" height="540" data-scene="' + w.key + '" role="img" aria-label="Concept sketch of ' + esc(w.name) + '"></canvas><div class="txt"><div><h3 class="nm">' + esc(w.name) + '</h3><span class="muted">' + w.id + (w.star ? ", my pick" : "") + '</span></div><p class="pitch">' + esc(w.pitch) + "</p><dl>" +
          w.facts.map(function (f) { return "<dt>" + esc(f[0]) + "</dt><dd>" + esc(f[1]) + "</dd>"; }).join("") + '</dl><div class="act">' + verdict(w) + '<button type="button" class="btn" data-wear="' + w.key + '">Wear this world</button></div></div></article>'; }).join("") + "</div>";
    },
    mood: function () { return '<div class="block"><h3 id="moodtitle"></h3><p>Colours, materials, references and sound for the world you\'re wearing. Switch worlds above to compare.</p><div class="moodgrid" id="moodgrid"></div></div>'; },
    sliders: function (b) {
      return '<div class="block"><h3>' + esc(b.title) + '</h3><p>These apply to the game whichever world wins. Untouched ones stay out of the report.</p><div class="sliders">' + b.items.map(function (s) {
        return '<div class="sl"><label for="' + s.id + '">' + esc(s.name) + '</label><input type="range" min="1" max="5" step="1" value="3" id="' + s.id + '" data-slider="' + s.id + '"><div><span>' + esc(s.left) + "</span><span>" + esc(s.right) + "</span></div></div>"; }).join("") + "</div></div>";
    },
    table: function (b) {
      return '<div class="block"><h3>' + esc(b.title) + "</h3>" + (b.intro ? "<p>" + esc(b.intro) + "</p>" : "") + '<div class="scroll"><table><thead><tr>' + b.cols.map(function (c) { return "<th>" + esc(c) + "</th>"; }).join("") + "</tr></thead><tbody>" +
        b.rows.map(function (r) { return "<tr>" + r.map(function (c) { return "<td>" + esc(c) + "</td>"; }).join("") + "</tr>"; }).join("") + "</tbody></table></div></div>";
    },
    clock: function (b) {
      var s = function (id, name, lo, hi, st) { return '<div><label for="ck-' + id + '">' + name + ': <span id="cv-' + id + '"></span></label><input type="range" id="ck-' + id + '" data-clock="' + id + '" min="' + lo + '" max="' + hi + '" step="' + st + '"></div>'; };
      return '<div class="block"><h3>' + esc(b.title) + '</h3><p>Seconds left on the clock through a run, for three kinds of player. It\'s a rough model with guessed kill rates, so trust the shapes more than the numbers. Turn off the last-gasp bonus to see the problem.</p><div class="clk"><canvas id="clk" role="img" aria-label="Time left during a run for three players"></canvas><div class="clkctl">' +
        s("per", "Time per kill", .5, 5, .25) + s("cap", "Fullest clock", 20, 120, 5) + s("drain", "Drain speed at the end", 1, 4, .25) + '<div><label for="ck-help"><input type="checkbox" id="ck-help" data-clock="help"> Double time under 15 s</label></div></div><div class="clkout" id="clkout"></div></div></div>';
    },
    toy: function () {
      return '<div class="block"><h3>Feel the gear</h3><p id="toyhelp"><b id="who">Playing itself.</b> Click it to take over. <kbd>Space</kbd> jumps and <kbd>S</kbd> slides, or slams in the air. As you land, tap <kbd>S</kbd> again for speed or <kbd>Space</kbd> for height. Turn gear on below.</p>' +
        '<div class="toy"><canvas id="toy" tabindex="0" role="application" aria-label="Movement toy. Space jumps, S slides or slams, D dashes when Dash is on."></canvas><div class="hud"><div class="speed"><span id="spd">10</span> <small>m/s</small></div><div class="event" id="evt"><span></span></div></div></div>' +
        '<div class="toybar"><div class="chips" id="toygear">' + [["dash", "Dash (D key)"], ["double", "Double jump"], ["skates", "Skates"], ["pogo", "Pogo (hold jump)"]].map(function (g) { return '<button type="button" class="chip" data-toygear="' + g[0] + '" aria-pressed="false">' + g[1] + "</button>"; }).join("") + '</div><div class="pads"><button class="btn" id="pjump" type="button">Jump</button><button class="btn" id="pslide" type="button">Slide / slam</button><button class="btn" id="pdash" type="button" hidden>Dash</button><button class="btn" id="pre" type="button">Restart</button></div></div></div>';
    },
    bench: function () {
      var B = BOARD.bench, chip = function (t, v, n, tier) { return '<button type="button" class="chip" data-bench="' + t + '" data-val="' + v + '" aria-pressed="false">' + n + (tier && tier !== "Common" ? ' <span class="tier" data-t="' + tier + '">' + tier + "</span>" : "") + "</button>"; };
      return '<div class="bench"><svg id="gun" viewBox="0 0 900 340" role="img" aria-label="The shotgun you are building"></svg><div class="bctl"><div class="stack"><div><h3>Parts <span id="slots" class="muted"></span></h3>' +
        B.places.map(function (p) { return '<div class="place"><span>' + p[0] + '</span><div class="chips">' + p[1].map(function (id) { return chip(p[0], id, PARTS[id].name, PARTS[id].tier); }).join("") + "</div></div>"; }).join("") + '</div><div><h3>Magazine shape</h3><div class="chips">' + B.shapes.map(function (s) { return chip("shape", s, s); }).join("") +
        '</div></div><div><h3>Magazine load</h3><div class="chips">' + B.loads.map(function (s) { return chip("load", s, s); }).join("") + '</div></div></div><div class="gun"><h3 id="gname"></h3><p id="greact"></p><ul id="gparts"></ul><div class="act"><button type="button" class="btn main" id="roll">Roll a late-run gun</button><button type="button" class="btn" id="savegun">Add this gun to my report</button></div><div class="done" id="gsaved" role="status"></div></div></div></div>';
    },
    loadouts: function (b) {
      return '<div class="block"><h3>' + esc(b.title) + "</h3><p>" + esc(b.intro) + '</p><div class="loads">' + b.items.map(function (k) {
        return '<div class="kit"><h3>' + esc(k.name) + '</h3><span class="muted">' + esc(k.note) + "</span><ul>" + k.rows.map(function (r) { return "<li><span>" + esc(r[0]) + '</span><span class="pips" role="img" aria-label="' + r[1] + ' points">' + "<i></i>".repeat(r[1]) + "</span></li>"; }).join("") + "</ul></div>"; }).join("") + "</div></div>";
    }
  };

  $("agreed").innerHTML = BOARD.agreed.map(function (a) { return "<div><dt>" + esc(a[0]) + "</dt><dd>" + esc(a[1]) + "</dd></div>"; }).join("");
  $("dropped").innerHTML = "<b>Dropped:</b> " + esc(BOARD.dropped.join("; ")) + ".";
  BOARD.sections.forEach(function (s) {
    var el = document.createElement("section"); el.id = s.id;
    el.innerHTML = '<div class="wrap"><div class="head"><h2>' + esc(s.title) + "</h2><p>" + esc(s.intro) + "</p></div>" + s.blocks.map(function (b) { return build[b.type](b); }).join("") +
      '<div class="note"><label for="note-' + s.id + '">Notes on ' + esc(s.nav.toLowerCase()) + '</label><textarea id="note-' + s.id + '"></textarea></div></div>';
    $("main").appendChild(el);
  });
  $("navlist").innerHTML = [{ id: "set", nav: "Agreed" }].concat(BOARD.sections, [{ id: "report", nav: "Report" }]).map(function (s) { return '<li><a href="#' + s.id + '">' + esc(s.nav) + "</a></li>"; }).join("");

  /* ---------- the gun ---------- */
  var LOADC = { Ember: "#F0562A", Spark: "#2F97EE", Magnet: "#8C5BD6", Quake: "#B9812A", Leech: "#2F9850", Rot: "#93A63A", Confetti: "#E84C8B" };
  function drawGun(b) {
    var ID = { kick: "SG1", choke: "SG2", long: "SG3", rubber: "SG4", both: "SG5", screw: "SG6", bruiser: "SG7", widow: "SG8", spur: "SG9", grind: "SG10" }, on = Object.keys(b.parts).map(function (k) { return b.parts[k]; });
    var has = function (p) { return on.indexOf(ID[p]) >= 0; }, L = LOADC[b.load], end = has("long") ? 742 : 640, o = [];
    var R = function (x, y, w, h, f, rx) { o.push('<rect x="' + x + '" y="' + y + '" width="' + w + '" height="' + h + '" rx="' + (rx || 0) + '" fill="' + f + '"/>'); };
    var P = function (d, f, s, w) { o.push('<path d="' + d + '" fill="' + (f || "none") + '"' + (s ? ' stroke="' + s + '" stroke-width="' + w + '" stroke-linecap="round" stroke-linejoin="round"' : "") + "/>"); };
    var C = function (x, y, r, f) { o.push('<circle cx="' + x + '" cy="' + y + '" r="' + r + '" fill="' + f + '"/>'); };
    var steel = "#59636F", dark = "#2A313A", light = "#8A95A1", wood = "#8B5330", wood2 = "#6B3D21";
    // magazine sits behind the body
    if (b.shape === "Drum") { R(318, 186, 44, 30, dark); C(340, 246, 58, dark); C(340, 246, 47, L); for (var i = 0; i < 6; i++) C(340 + Math.cos(i * 1.047) * 29, 246 + Math.sin(i * 1.047) * 29, 9, dark); C(340, 246, 9, "#fff"); }
    if (b.shape === "Stub") { R(312, 186, 56, 40, dark, 4); R(319, 200, 42, 20, L, 3); }
    if (b.shape === "Belt") { R(318, 186, 44, 24, dark); for (i = 0; i < 9; i++) { var t = i / 8, x = 336 - t * 150, y = 214 + Math.sin(t * 3.1) * 66 + t * 34; o.push('<g transform="translate(' + x + " " + y + ") rotate(" + (70 - t * 95) + ')"><rect x="-8" y="-21" width="16" height="42" rx="3" fill="' + L + '"/><rect x="-8" y="9" width="16" height="12" fill="#D8B24A"/></g>'); } }
    if (b.shape === "Twin") { [292, 350].forEach(function (x) { P("M" + x + " 186 l46 0 l-16 92 l-46 0 Z", dark); P("M" + (x + 4) + " 200 l30 0 l-11 64 l-30 0 Z", L); }); }
    if (b.shape === "Tube") { R(396, 152, 230, 28, dark, 12); for (i = 0; i < 7; i++) { R(408 + i * 30, 157, 22, 18, L, 3); R(424 + i * 30, 157, 6, 18, "#D8B24A"); } R(310, 184, 66, 12, dark); P("M322 210 l34 -10 l4 14 l-34 10 Z", L); }
    if (b.load === "Confetti") for (i = 0; i < 26; i++) { var cc = ["#E84C8B", "#F2C14B", "#58C7A2", "#F1F2FF"][i % 4]; o.push('<rect x="' + (end + 40 + (i * 53) % 170) + '" y="' + (40 + (i * 37) % 190) + '" width="11" height="6" fill="' + cc + '" transform="rotate(' + i * 41 + " " + (end + 40 + (i * 53) % 170) + " " + (40 + (i * 37) % 190) + ')"/>'); }
    if (b.load === "Rot") for (i = 0; i < 6; i++) { R(270 + i * 22, 184, 6, 14 + (i * 29) % 34, L, 3); }
    // stock and grip
    P("M36 172 L186 128 L262 128 L262 184 L190 192 L58 252 Z", wood); P("M36 172 L50 168 L72 246 L58 252 Z", wood2); P("M212 184 L262 184 L246 250 L206 250 Z", wood2);
    P("M262 190 q8 34 40 30 q14 -4 12 -30", null, dark, 7);
    if (has("bruiser")) { P("M22 168 L58 156 L88 246 L50 264 Z", "#8A95A1"); for (i = 0; i < 4; i++) P("M" + (24 + i * 8) + " " + (176 + i * 23) + " l-24 " + 2 + " l28 14 Z", "#DCE3E8"); }
    if (has("widow")) { P("M66 176 L176 136 L206 146 L206 176 L104 218 Z", "#120D14"); P("M136 162 l0 32 M122 174 l30 -9", null, "#E5DAC0", 6); P("M40 180 L58 246", null, "#E5DAC0", 7); }
    // barrels
    if (has("both")) { R(400, 88, end - 400, 24, steel); R(400, 93, end - 400, 6, light); R(end - 14, 85, 14, 30, dark); }
    R(400, 124, end - 400, 26, steel); R(400, 129, end - 400, 6, light); R(400, 156, 196, 18, dark, 6);
    if (has("long")) { R(end - 22, has("both") ? 74 : 110, 7, 16, "#E2B23A"); R(640, 118, 12, 38, dark); }
    if (has("rubber")) for (x = 436; x < end - 30; x += 31) R(x, has("both") ? 82 : 118, 15, has("both") ? 74 : 38, "#D8577A", 7);
    // receiver
    P("M250 " + (has("both") ? 84 : 108) + " L406 " + (has("both") ? 84 : 108) + " L420 126 L420 188 L250 188 Z", dark); R(290, 122, 84, 22, light, 3); R(262, 160, 146, 9, L);
    // pump
    R(458, 146, 104, 36, wood, 7); for (i = 0; i < 6; i++) R(468 + i * 15, 151, 5, 26, wood2);
    if (has("spur")) { P("M566 176 L" + (end + 24) + " 192 L566 206 Z", "#DCE3E8"); P("M566 191 L" + (end + 24) + " 192 L566 206 Z", "#A9B4BD"); R(548, 170, 22, 40, dark, 3); }
    if (has("screw")) { P("M392 108 l22 -34 l26 10 l-8 -26", null, "#C98BFF", 9); C(434, 56, 11, "#C98BFF"); C(274, 116, 7, "#C98BFF"); P("M300 118 l24 34 l-10 18", null, "#C98BFF", 3); }
    if (has("grind")) { R(486, 176, 60, 26, dark, 4); var saw = ""; for (i = 0; i < 16; i++) { var q = i / 16 * 6.283, q2 = q + .24; saw += (i ? "L" : "M") + (520 + Math.cos(q) * 62).toFixed(1) + " " + (232 + Math.sin(q) * 62).toFixed(1) + " L" + (520 + Math.cos(q2) * 46).toFixed(1) + " " + (232 + Math.sin(q2) * 46).toFixed(1) + " "; } P(saw + "Z", "#AEB4B8"); C(520, 232, 30, "#8E1526"); C(520, 232, 10, dark); P("M480 262 q-6 22 2 40 M548 268 q4 16 -2 30", null, "#8E1526", 9); }
    var my = has("both") ? 80 : 116, mh = has("both") ? 78 : 42;
    if (has("kick")) { R(end, my - 6, 56, mh + 12, "#E2B23A", 4); for (i = 0; i < 3; i++) P("M" + (end + 10 + i * 16) + " " + (my + mh) + " l8 " + (-mh) + " l5 0 l-8 " + mh + " Z", dark); P("M" + (end + 14) + " " + (my - 14) + " l-14 -20 M" + (end + 34) + " " + (my - 14) + " l-14 -20", null, "#E2B23A", 5); }
    if (has("choke")) { var mx = end + (has("kick") ? 60 : 4), cy = my + mh / 2; P("M" + (mx + 62) + " " + (cy - 40) + " L" + (mx + 34) + " " + (cy - 40) + " A40 40 0 0 0 " + (mx + 34) + " " + (cy + 40) + " L" + (mx + 62) + " " + (cy + 40), null, "#C8322E", 22); o.push('<rect x="' + (mx + 56) + '" y="' + (cy - 51) + '" width="20" height="22" fill="#E6EBEF"/><rect x="' + (mx + 56) + '" y="' + (cy + 29) + '" width="20" height="22" fill="#E6EBEF"/>'); }
    $("gun").innerHTML = o.join("");
  }
  function gunName(b) { return "The " + BOARD.bench.react[b.shape + "+" + b.load][0]; }
  function partList(g) { return BOARD.bench.places.map(function (p) { return g.parts[p[0]]; }).filter(Boolean).map(function (id) { return PARTS[id]; }); }

  /* ---------- state to screen ---------- */
  function wear() {
    var w = worlds.filter(function (w) { return w.key === state.skin; })[0] || worlds[0];
    root.setAttribute("data-skin", w.key);
    document.querySelectorAll("[data-world]").forEach(function (e) { e.dataset.worn = e.dataset.world === w.key; });
    document.querySelectorAll("[data-wear]").forEach(function (e) { e.textContent = e.dataset.wear === w.key ? "Wearing it" : "Wear this world"; });
    $("moodtitle").textContent = "Moodboard: " + w.name;
    $("moodgrid").innerHTML = '<div class="shot"><canvas id="moodshot" width="960" height="540" role="img" aria-label="' + esc(w.name) + '"></canvas></div>' + w.materials.map(function (m) { return '<div class="mat" style="background:' + m[1] + ";color:" + on(m[1]) + '">' + esc(m[0]) + "</div>"; }).join("") +
      '<div class="refs"><h3>Look at</h3><ul>' + w.refs.map(function (r) { return "<li>" + esc(r) + "</li>"; }).join("") + '</ul></div><div class="sound"><span>Sounds like</span><b>' + esc(w.sound) + "</b></div>";
    Scenes.look($("moodshot"), w.key, state.c.LK || "RS6", 3); Scenes.look($("hero"), w.key, "RS7", 5);
    document.querySelectorAll("[data-style]").forEach(function (cv) { if (cv.dataset.done !== w.key) { Scenes.look(cv, w.key, cv.dataset.style, 3); cv.dataset.done = w.key; } });
    drawClock();
    if (toy) toy.redraw();
  }
  function mmss(t) { return Math.floor(t / 60) + ":" + String(t % 60).padStart(2, "0"); }
  function drawClock() {
    var cv = $("clk"), w = cv.clientWidth, h = cv.clientHeight, d = Math.min(2, devicePixelRatio || 1), c = cv.getContext("2d"), o = state.clock; if (!w) return;
    cv.width = w * d; cv.height = h * d; c.setTransform(d, 0, 0, d, 0, 0);
    var st = getComputedStyle(root), col = function (n) { return st.getPropertyValue(n).trim(); }, L = 46, Rr = w < 600 ? 14 : 112, T = 22, B = 34, X = function (t) { return L + t / Clock.END * (w - L - Rr); }, Y = function (v) { return h - B - v / o.cap * (h - T - B); };
    c.fillStyle = col("--panel"); c.fillRect(0, 0, w, h); c.font = "14px 'Atkinson Hyperlegible', sans-serif";
    [390, 780, 1170].forEach(function (t, i) { c.fillStyle = col("--bg"); c.fillRect(X(t - 75), T, X(t) - X(t - 75), h - T - B); c.fillStyle = col("--muted"); c.textAlign = "center"; c.fillText(w < 600 ? "B" + (i + 1) : "Boss " + (i + 1), X(t - 37), T - 7); });
    c.strokeStyle = col("--line"); c.lineWidth = 1; c.fillStyle = col("--muted");
    [0, .5, 1].forEach(function (f) { var v = Math.round(o.cap * f); c.beginPath(); c.moveTo(L, Y(v)); c.lineTo(w - Rr, Y(v)); c.stroke(); c.textAlign = "right"; c.fillText(v + " s", L - 8, Y(v) + 5); });
    c.textAlign = "center"; [0, 5, 10, 15, 20].forEach(function (m) { c.fillText(m + " min", Math.max(L + 14, Math.min(w - 26, X(m * 60))), h - 11); });
    var cols = ["--second", "--ink", "--accent"], ends = [], out = [];
    Clock.PLAYERS.forEach(function (p, i) {
      var q = Clock.run(p[1], o), s = col(cols[i]); c.strokeStyle = s; c.lineWidth = 3; c.lineJoin = "round"; c.setLineDash(i === 0 ? [7, 4] : []); c.beginPath(); q.pts.forEach(function (a, k) { k ? c.lineTo(X(a[0]), Y(a[1])) : c.moveTo(X(a[0]), Y(a[1])); }); c.stroke(); c.setLineDash([]);
      var e = q.pts[q.pts.length - 1]; if (q.out !== null) { c.fillStyle = s; c.beginPath(); c.arc(X(e[0]), Y(0), 7, 0, 7); c.fill(); }
      ends.push({ n: p[0], x: X(e[0]), y: Y(e[1]), s: s });
      out.push('<div><b style="color:' + s + '">' + p[0] + ":</b> " + (q.out !== null ? "runs out at " + mmss(q.out) : q.low > 5 ? "makes it, with " + mmss(q.low) + " spent under 15 seconds" : "makes it, and is never in danger") + ".</div>");
    });
    if (Rr > 50) { ends.sort(function (a, b) { return a.y - b.y; }); ends.forEach(function (e, i) { if (i && e.y - ends[i - 1].y < 19) e.y = ends[i - 1].y + 19; }); var over = ends[2].y - (h - B); if (over > 0) ends.forEach(function (e, i) { e.y = Math.min(e.y, h - B - (2 - i) * 19); }); c.textAlign = "left"; ends.forEach(function (e) { c.fillStyle = e.s; c.fillText(e.n, w - Rr + 10, e.y + 5); }); }
    $("clkout").innerHTML = out.join("");
    $("cv-per").textContent = o.per + " s"; $("cv-cap").textContent = o.cap + " s"; $("cv-drain").textContent = o.drain + "x";
  }
  function sync() {
    document.querySelectorAll("[data-set]").forEach(function (b) { b.setAttribute("aria-pressed", state.v[b.dataset.id] === b.dataset.set); });
    document.querySelectorAll("[data-row]").forEach(function (r) { r.dataset.v = state.v[r.dataset.row] || ""; });
    document.querySelectorAll("[data-group]").forEach(function (b) { b.setAttribute("aria-pressed", state.c[b.dataset.group] === b.dataset.opt); });
    eachList(function (s, b) {
      if (!b.limit) return; var n = b.items.filter(function (i) { return state.v[i.id] === "keep"; }).length, el = $("count-" + b.id);
      el.textContent = "Keeping " + n + " of " + b.limit + (n > b.limit ? ", cut " + (n - b.limit) + " more" : ""); el.dataset.state = n > b.limit ? "over" : n === b.limit ? "ok" : "";
    });
    var g = state.bench; drawGun(g);
    document.querySelectorAll("[data-bench]").forEach(function (c) {
      var t = c.dataset.bench, v = c.dataset.val; c.setAttribute("aria-pressed", t === "shape" || t === "load" ? g[t] === v : g.parts[t] === v);
    });
    var pl = partList(g), leg = pl.filter(function (p) { return p.tier === "Legendary"; }).length;
    $("slots").textContent = pl.length + " of 5" + (leg > 1 ? ", more than one legendary" : "");
    $("gname").textContent = gunName(g); $("greact").innerHTML = "<b>" + g.shape + " and " + g.load + ":</b> " + esc(BOARD.bench.react[g.shape + "+" + g.load][1]);
    $("gparts").innerHTML = pl.length ? pl.map(function (p) { return "<li><b>" + p.name + ".</b> " + esc(p.f[1]) + "</li>"; }).join("") : "<li>No parts yet.</li>";
    document.querySelectorAll("[data-toygear]").forEach(function (b) { b.setAttribute("aria-pressed", !!state.gear[b.dataset.toygear]); }); $("pdash").hidden = !state.gear.dash;
    $("out").value = report();
    var t = totals(); $("prog").textContent = t.done + " of " + t.all + " decided";
  }
  function fields() {
    document.querySelectorAll('textarea[id^="note-"]').forEach(function (t) { t.value = state.n[t.id.slice(5)] || ""; });
    document.querySelectorAll("[data-slider]").forEach(function (r) { r.value = state.s[r.id] || 3; });
    document.querySelectorAll("[data-clock]").forEach(function (r) { var v = state.clock[r.dataset.clock]; if (r.type === "checkbox") r.checked = v; else r.value = v; });
  }
  function eachList(fn) { BOARD.sections.forEach(function (s) { s.blocks.forEach(function (b) { if (b.type === "list" || b.type === "worlds") fn(s, b); }); }); }
  function eachChoice(fn) { BOARD.sections.forEach(function (s) { s.blocks.forEach(function (b) { if (b.type === "choice") fn(s, b); }); }); }
  function totals() {
    var all = 0, done = 0;
    eachList(function (s, b) { b.items.forEach(function (i) { all++; if (state.v[i.id]) done++; }); });
    eachChoice(function (s, b) { all++; if (state.c[b.id]) done++; }); return { all: all, done: done };
  }

  function report() {
    var t = totals(), o = ["FPS ROGUELITE BOARD, ROUND " + BOARD.round + " REPORT", t.done + " of " + t.all + " decided. Blank means still open.", ""];
    var open = [];
    o.push("CHOICES");
    eachChoice(function (s, b) { var p = b.options.filter(function (x) { return x.id === state.c[b.id]; })[0]; if (p) o.push("- " + b.title + " " + p.id + " " + p.name); else open.push(b.title); });
    if (open.length) o.push("- Still open: " + open.join(" / "));
    o.push("");
    BOARD.sections.forEach(function (s) {
      var L = [];
      s.blocks.forEach(function (b) {
        if (b.type !== "list" && b.type !== "worlds") return;
        var by = { keep: [], maybe: [], cut: [] }; b.items.forEach(function (i) { if (state.v[i.id]) by[state.v[i.id]].push(i.id + " " + i.name); });
        if (!by.keep.length && !by.maybe.length && !by.cut.length) return;
        L.push(b.title + (b.limit ? " (" + by.keep.length + " of " + b.limit + " kept)" : ""));
        ["keep", "maybe", "cut"].forEach(function (v) { if (by[v].length) L.push("- " + v[0].toUpperCase() + v.slice(1) + ": " + by[v].join(", ")); });
      });
      if (s.id === "world" && L.length) L.push("Wearing: " + worlds.filter(function (w) { return w.key === state.skin; })[0].name);
      if (s.id === "clock" && state.clockTouched) L.push("My clock numbers: " + state.clock.per + " s per kill, " + state.clock.cap + " s maximum, " + state.clock.drain + "x drain at the end, double time under 15 s " + (state.clock.help ? "on" : "off"));
      if (s.id === "weapon" && state.guns.length) { L.push("Guns I built"); state.guns.forEach(function (g) { L.push("- " + gunName(g) + ": " + g.shape + " + " + g.load + ", parts: " + (partList(g).map(function (p) { return p.name; }).join(", ") || "none")); }); }
      if ((state.n[s.id] || "").trim()) L.push("Note: " + state.n[s.id].trim());
      if (L.length) o.push(s.nav.toUpperCase(), L.join("\n"), "");
    });
    if ((state.n.set || "").trim()) o.push("CORRECTIONS TO WHAT WE AGREED", state.n.set.trim(), "");
    return o.join("\n").trim() + "\n";
  }

  function save() { try { localStorage.setItem(KEY, JSON.stringify(state)); } catch (e) {} if (window.claude && claude.hot && claude.hot.snapshot) claude.hot.snapshot(function () { return state; }); }
  function changed() { sync(); save(); }

  /* ---------- input ---------- */
  document.addEventListener("click", function (e) {
    var b = e.target.closest("button"); if (!b) return; var d = b.dataset;
    if (d.set) { if (state.v[d.id] === d.set) delete state.v[d.id]; else state.v[d.id] = d.set; changed(); }
    else if (d.group) { if (state.c[d.group] === d.opt) delete state.c[d.group]; else state.c[d.group] = d.opt; changed(); if (d.group === "LK") Scenes.look($("moodshot"), state.skin, state.c.LK || "RS6", 3); }
    else if (d.wear) { var before = b.getBoundingClientRect().top; state.skin = d.wear; wear(); save(); scrollBy({ top: b.getBoundingClientRect().top - before, behavior: "instant" }); }
    else if (d.bench) { var g = state.bench; if (d.bench === "shape" || d.bench === "load") g[d.bench] = d.val; else if (g.parts[d.bench] === d.val) delete g.parts[d.bench]; else g.parts[d.bench] = d.val; $("gsaved").textContent = ""; changed(); }
    else if (d.toygear) { if (state.gear[d.toygear]) delete state.gear[d.toygear]; else state.gear[d.toygear] = 1; toy.gear(state.gear); changed(); }
  });
  // Uses the act 3 odds, with at most one legendary.
  $("roll").addEventListener("click", function () {
    var B = BOARD.bench, g = { parts: {}, shape: pick(B.shapes), load: pick(B.loads) }, leg = false, wt = { Common: 35, Rare: 50, Legendary: 15, Cursed: 15 };
    B.places.forEach(function (p) {
      var o = p[1].filter(function (id) { return !(leg && PARTS[id].tier === "Legendary"); }), sum = o.reduce(function (a, id) { return a + wt[PARTS[id].tier]; }, 0), x = Math.random() * sum;
      for (var i = 0; i < o.length; i++) { x -= wt[PARTS[o[i]].tier]; if (x <= 0) { g.parts[p[0]] = o[i]; if (PARTS[o[i]].tier === "Legendary") leg = true; break; } }
    });
    state.bench = g; $("gsaved").textContent = ""; changed();
  });
  function pick(a) { return a[Math.floor(Math.random() * a.length)]; }
  $("savegun").addEventListener("click", function () {
    var j = JSON.stringify(state.bench), dup = state.guns.some(function (g) { return JSON.stringify(g) === j; });
    if (!dup) state.guns.push(JSON.parse(j)); $("gsaved").textContent = dup ? "Already in your report." : "Added. Your report has " + state.guns.length + (state.guns.length > 1 ? " guns." : " gun."); changed();
  });
  document.addEventListener("input", function (e) {
    var t = e.target; if (t.dataset.clock) { state.clock[t.dataset.clock] = t.type === "checkbox" ? t.checked : +t.value; state.clockTouched = true; drawClock(); } else if (t.dataset.slider) state.s[t.id] = +t.value; else if (/^note-/.test(t.id)) state.n[t.id.slice(5)] = t.value; else return; changed();
  });
  function copy() {
    var ok = function () { $("done").textContent = "Copied. Paste it into our chat."; $("copytop").textContent = "Copied"; setTimeout(function () { $("copytop").textContent = "Copy report"; }, 1800); };
    var no = function () { location.hash = "report"; $("out").focus(); $("out").select(); $("done").textContent = "Your browser blocked copying. The text is selected, so press Ctrl+C."; };
    try { navigator.clipboard.writeText(report()).then(ok, no); } catch (e) { no(); }
  }
  $("copy").addEventListener("click", copy); $("copytop").addEventListener("click", copy);
  var armed = 0;
  $("clear").addEventListener("click", function () {
    if (Date.now() - armed > 4000) { armed = Date.now(); this.textContent = "Press again to clear"; var me = this; setTimeout(function () { me.textContent = "Clear everything"; }, 4000); return; }
    armed = 0; this.textContent = "Clear everything"; var skin = state.skin; state = blank(); state.skin = skin; fields(); changed(); wear(); $("done").textContent = "Cleared.";
  });

  /* ---------- start ---------- */
  function start(kept) {
    var saved = kept && kept.v ? kept : null;
    if (!saved) try { saved = JSON.parse(localStorage.getItem(KEY)); } catch (e) {}
    if (saved) state = Object.assign(blank(), saved);
    document.querySelectorAll("[data-scene]").forEach(function (cv) { Scenes.look(cv, cv.dataset.scene, cv.dataset.scene === "tape" ? "RS8" : "light", 2); });
    fields(); sync(); wear();
    var spd = $("spd"), evt = $("evt"), shown = "";
    toy = Toy.start($("toy"), {
      onControl: function () { $("who").textContent = "You're in control."; },
      onFrame: function (s) {
        spd.textContent = Math.round(s.vx);
        var m = s.t - s.msgAt < 1.3 ? s.msg : ""; if (m !== shown) { shown = m; evt.firstChild.textContent = m; evt.dataset.good = !!m && s.good; }
      }
    });
    toy.gear(state.gear);
    [["pjump", "jump"], ["pslide", "slide"], ["pdash", "dash"]].forEach(function (p) {
      var b = $(p[0]); b.addEventListener("pointerdown", function (e) { e.preventDefault(); toy.press(p[1]); });
      ["pointerup", "pointerleave", "pointercancel"].forEach(function (n) { b.addEventListener(n, function () { toy.release(p[1]); }); });
      b.addEventListener("keydown", function (e) { if ((e.code === "Space" || e.code === "Enter") && !e.repeat) { e.preventDefault(); toy.press(p[1]); } });
      b.addEventListener("keyup", function () { toy.release(p[1]); });
    });
    $("pre").addEventListener("click", function () { toy.restart(); });
    addEventListener("resize", drawClock);
    // The hero is the one thing that moves by itself: a worn tape at 8 frames a second.
    if (!matchMedia("(prefers-reduced-motion: reduce)").matches) {
      var seen = true, n = 0; new IntersectionObserver(function (e) { seen = e[0].isIntersecting; }).observe($("hero"));
      setInterval(function () { if (seen && !document.hidden) Scenes.look($("hero"), state.skin, n % 40 > 35 ? "full" : "RS7", 5 + n); n++; }, 125);
    }
  }
  var hot = window.claude && claude.hot;
  if (hot && hot.ready) hot.ready(start); else start(hot && hot.data);
})();
