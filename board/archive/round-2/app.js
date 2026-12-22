(function () {
  var KEY = "fps-board-r2", root = document.documentElement;
  var $ = function (id) { return document.getElementById(id); };
  var esc = function (s) { return String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/"/g, "&quot;"); };
  var blank = function () { return { v: {}, c: {}, n: {}, s: {}, skin: "strip", bench: { parts: ["kick", "both"], shape: "Drum", load: "Ember" }, guns: [] }; };
  var state = blank(), toy;
  var worlds = BOARD.sections[0].blocks[0].items;
  var SWATCH = {
    strip: ["#FF6A13", "#DDE1E5", "#D9A63A", "#FFB300", "#F3D9A0"], storm: ["#5D6F4A", "#2F3B3A", "#D8D2B6", "#F2D544", "#3E7C86"],
    lost: ["#4E8C74", "#F4E7C6", "#A48CCB", "#C99A3E", "#E9FFF2"], library: ["#6B1F2A", "#D9742B", "#D9A24A", "#1C0B14", "#FFD65C"],
    carnival: ["#D9126B", "#F2B705", "#13A89A", "#C98A1E", "#5B2A6E"], spring: ["#E23D6D", "#CFE3DC", "#FFD54A", "#B9742A", "#7A3FB0"],
    fall: ["#8CC7F0", "#3F83B8", "#8A93A0", "#C8102E", "#FFFFFF"]
  };
  function on(hex) { var n = parseInt(hex.slice(1), 16); return ((n >> 16) * .3 + (n >> 8 & 255) * .59 + (n & 255) * .11) > 125 ? "#14181E" : "#FFFFFF"; }

  /* ---------- building the page ---------- */
  function verdict(i) {
    return '<div class="verdict" role="group" aria-label="Verdict on ' + esc(i.name) + '">' + ["keep", "maybe", "cut"].map(function (v) {
      return '<button type="button" data-id="' + i.id + '" data-set="' + v + '" aria-pressed="false">' + v[0].toUpperCase() + v.slice(1) + "</button>"; }).join("") + "</div>";
  }
  function nameCell(i, extra) {
    var meta = [i.id]; if (i.cost) meta.push(i.cost + (i.cost > 1 ? " points" : " point")); if (extra) meta.push(extra); if (i.isNew) meta.push("new"); if (i.star) meta.push("my pick");
    return '<div class="name"><span class="nm">' + esc(i.name) + '</span><span class="id">' + esc(meta.join(", ")) + "</span></div>";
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
    bench: function () {
      var B = BOARD.bench, chip = function (t, v, n) { return '<button type="button" class="chip" data-bench="' + t + '" data-val="' + v + '" aria-pressed="false">' + n + "</button>"; };
      return '<div class="bench"><svg id="gun" viewBox="0 0 900 340" role="img" aria-label="The shotgun you are building"></svg><div class="bctl"><div class="stack"><div><h3>Parts <span id="slots" class="muted"></span></h3><div class="chips">' +
        B.parts.map(function (p) { return chip("part", p.id, p.name); }).join("") + '</div></div><div><h3>Magazine shape</h3><div class="chips">' + B.shapes.map(function (s) { return chip("shape", s, s); }).join("") +
        '</div></div><div><h3>Magazine load</h3><div class="chips">' + B.loads.map(function (s) { return chip("load", s, s); }).join("") + '</div></div></div><div class="gun"><h3 id="gname"></h3><p id="greact"></p><ul id="gparts"></ul><div class="act"><button type="button" class="btn" id="savegun">Add this gun to my report</button></div><div class="done" id="gsaved" role="status"></div></div></div></div>';
    },
    odds: function () {
      return '<div class="block"><h3>Why carry fewer tomes?</h3><p>The chance that one specific inscription you want shows up behind an inscription door. This assumes three possible inscriptions per tome and three choices per door.</p><div class="odds">' + [1, 2, 3, 4, 5, 6].map(function (n) {
        return "<div><span>" + n + (n > 1 ? " tomes" : " tome") + '</span><i style="width:' + 100 / n + '%">' + Math.round(100 / n) + "%</i></div>"; }).join("") + "</div><p>More tomes give you more base effects at once. Fewer give you the exact build you had in mind, and leave points for other things.</p></div>";
    },
    loadouts: function (b) {
      return '<div class="block"><h3>Three ways to spend them</h3><div class="loads">' + b.items.map(function (k) {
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
  var LOADC = { Ember: "#F0562A", Spark: "#2F97EE", Magnet: "#8C5BD6", Quake: "#B9812A", Leech: "#2F9850" };
  function drawGun(b) {
    var has = function (p) { return b.parts.indexOf(p) >= 0; }, L = LOADC[b.load], end = has("long") ? 742 : 640, o = [];
    var R = function (x, y, w, h, f, rx) { o.push('<rect x="' + x + '" y="' + y + '" width="' + w + '" height="' + h + '" rx="' + (rx || 0) + '" fill="' + f + '"/>'); };
    var P = function (d, f, s, w) { o.push('<path d="' + d + '" fill="' + (f || "none") + '"' + (s ? ' stroke="' + s + '" stroke-width="' + w + '" stroke-linecap="round" stroke-linejoin="round"' : "") + "/>"); };
    var C = function (x, y, r, f) { o.push('<circle cx="' + x + '" cy="' + y + '" r="' + r + '" fill="' + f + '"/>'); };
    var steel = "#59636F", dark = "#2A313A", light = "#8A95A1", wood = "#8B5330", wood2 = "#6B3D21";
    // magazine sits behind the body
    if (b.shape === "Drum") { R(318, 186, 44, 30, dark); C(340, 246, 58, dark); C(340, 246, 47, L); for (var i = 0; i < 6; i++) C(340 + Math.cos(i * 1.047) * 29, 246 + Math.sin(i * 1.047) * 29, 9, dark); C(340, 246, 9, "#fff"); }
    if (b.shape === "Stub") { R(312, 186, 56, 40, dark, 4); R(319, 200, 42, 20, L, 3); }
    if (b.shape === "Belt") { R(318, 186, 44, 24, dark); for (i = 0; i < 9; i++) { var t = i / 8, x = 336 - t * 150, y = 214 + Math.sin(t * 3.1) * 66 + t * 34; o.push('<g transform="translate(' + x + " " + y + ") rotate(" + (70 - t * 95) + ')"><rect x="-8" y="-21" width="16" height="42" rx="3" fill="' + L + '"/><rect x="-8" y="9" width="16" height="12" fill="#D8B24A"/></g>'); } }
    if (b.shape === "Twin") { [292, 350].forEach(function (x) { P("M" + x + " 186 l46 0 l-16 92 l-46 0 Z", dark); P("M" + (x + 4) + " 200 l30 0 l-11 64 l-30 0 Z", L); }); }
    // stock and grip
    P("M36 172 L186 128 L262 128 L262 184 L190 192 L58 252 Z", wood); P("M36 172 L50 168 L72 246 L58 252 Z", wood2); P("M212 184 L262 184 L246 250 L206 250 Z", wood2);
    P("M262 190 q8 34 40 30 q14 -4 12 -30", null, dark, 7);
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
    var my = has("both") ? 80 : 116, mh = has("both") ? 78 : 42;
    if (has("kick")) { R(end, my - 6, 56, mh + 12, "#E2B23A", 4); for (i = 0; i < 3; i++) P("M" + (end + 10 + i * 16) + " " + (my + mh) + " l8 " + (-mh) + " l5 0 l-8 " + mh + " Z", dark); P("M" + (end + 14) + " " + (my - 14) + " l-14 -20 M" + (end + 34) + " " + (my - 14) + " l-14 -20", null, "#E2B23A", 5); }
    if (has("choke")) { var mx = end + (has("kick") ? 60 : 4), cy = my + mh / 2; P("M" + (mx + 62) + " " + (cy - 40) + " L" + (mx + 34) + " " + (cy - 40) + " A40 40 0 0 0 " + (mx + 34) + " " + (cy + 40) + " L" + (mx + 62) + " " + (cy + 40), null, "#C8322E", 22); o.push('<rect x="' + (mx + 56) + '" y="' + (cy - 51) + '" width="20" height="22" fill="#E6EBEF"/><rect x="' + (mx + 56) + '" y="' + (cy + 29) + '" width="20" height="22" fill="#E6EBEF"/>'); }
    $("gun").innerHTML = o.join("");
  }
  function gunName(b) { return "The " + BOARD.bench.react[b.shape + "+" + b.load][0]; }
  function partName(id) { return BOARD.bench.parts.filter(function (p) { return p.id === id; })[0]; }

  /* ---------- state to screen ---------- */
  function wear() {
    var w = worlds.filter(function (w) { return w.key === state.skin; })[0] || worlds[0];
    root.setAttribute("data-skin", w.key);
    document.querySelectorAll("[data-world]").forEach(function (e) { e.dataset.worn = e.dataset.world === w.key; });
    document.querySelectorAll("[data-wear]").forEach(function (e) { e.textContent = e.dataset.wear === w.key ? "Wearing it" : "Wear this world"; });
    $("moodtitle").textContent = "Moodboard: " + w.name;
    $("moodgrid").innerHTML = '<div class="shot"><canvas id="moodshot" width="960" height="540" role="img" aria-label="' + esc(w.name) + '"></canvas></div>' + w.materials.map(function (m, i) { var c = SWATCH[w.key][i]; return '<div class="mat" style="background:' + c + ";color:" + on(c) + '">' + esc(m) + "</div>"; }).join("") +
      '<div class="refs"><h3>Look at</h3><ul>' + w.refs.map(function (r) { return "<li>" + esc(r) + "</li>"; }).join("") + '</ul></div><div class="sound"><span>Sounds like</span><b>' + esc(w.sound) + "</b></div>";
    Scenes.style($("moodshot"), w.key, state.c.RS || "RS1");
    document.querySelectorAll("[data-style]").forEach(function (cv) { if (cv.dataset.done !== w.key) { Scenes.style(cv, w.key, cv.dataset.style); cv.dataset.done = w.key; } });
    if (toy) toy.redraw();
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
      var t = c.dataset.bench, v = c.dataset.val, p = t === "part" ? g.parts.indexOf(v) >= 0 : g[t] === v;
      c.setAttribute("aria-pressed", p); if (t === "part") c.disabled = !p && g.parts.length >= 3;
    });
    $("slots").textContent = g.parts.length + " of 3";
    $("gname").textContent = gunName(g); $("greact").innerHTML = "<b>" + g.shape + " and " + g.load + ":</b> " + esc(BOARD.bench.react[g.shape + "+" + g.load][1]);
    $("gparts").innerHTML = g.parts.length ? g.parts.map(function (p) { p = partName(p); return "<li><b>" + p.name + ".</b> " + esc(p.text) + "</li>"; }).join("") : "<li>No parts yet.</li>";
    $("out").value = report();
    var t = totals(); $("prog").textContent = t.done + " of " + t.all + " decided";
  }
  function fields() {
    document.querySelectorAll('textarea[id^="note-"]').forEach(function (t) { t.value = state.n[t.id.slice(5)] || ""; });
    document.querySelectorAll("[data-slider]").forEach(function (r) { r.value = state.s[r.id] || 3; });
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
      if (s.id === "world") { var sl = s.blocks.filter(function (b) { return b.type === "sliders"; })[0].items.filter(function (x) { return state.s[x.id]; }); if (sl.length) { L.push("Mood (1 is left, 5 is right)"); sl.forEach(function (x) { L.push("- " + x.name + ": " + state.s[x.id] + " (" + x.left + " to " + x.right + ")"); }); } }
      if (s.id === "weapon" && state.guns.length) { L.push("Guns I built"); state.guns.forEach(function (g) { L.push("- " + gunName(g) + ": " + g.shape + " + " + g.load + ", parts: " + (g.parts.map(function (p) { return partName(p).name; }).join(", ") || "none")); }); }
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
    else if (d.group) { if (state.c[d.group] === d.opt) delete state.c[d.group]; else state.c[d.group] = d.opt; changed(); if (d.group === "RS") Scenes.style($("moodshot"), state.skin, state.c.RS || "RS1"); }
    else if (d.wear) { var before = b.getBoundingClientRect().top; state.skin = d.wear; wear(); save(); scrollBy({ top: b.getBoundingClientRect().top - before, behavior: "instant" }); }
    else if (d.bench) { var g = state.bench; if (d.bench === "part") { var i = g.parts.indexOf(d.val); if (i >= 0) g.parts.splice(i, 1); else if (g.parts.length < 3) g.parts.push(d.val); } else g[d.bench] = d.val; $("gsaved").textContent = ""; changed(); }
  });
  $("savegun").addEventListener("click", function () {
    var j = JSON.stringify(state.bench), dup = state.guns.some(function (g) { return JSON.stringify(g) === j; });
    if (!dup) state.guns.push(JSON.parse(j)); $("gsaved").textContent = dup ? "Already in your report." : "Added. Your report has " + state.guns.length + (state.guns.length > 1 ? " guns." : " gun."); changed();
  });
  document.addEventListener("input", function (e) {
    var t = e.target; if (t.dataset.slider) state.s[t.id] = +t.value; else if (/^note-/.test(t.id)) state.n[t.id.slice(5)] = t.value; else return; changed();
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
    document.querySelectorAll("[data-scene]").forEach(function (cv) { Scenes.paint(cv, cv.dataset.scene); });
    fields(); sync(); wear();
    var spd = $("spd"), hud = spd.parentNode, evt = $("evt"), shown = "";
    toy = Toy.start($("toy"), {
      onControl: function () { $("who").textContent = "You're in control."; },
      onFrame: function (s) {
        spd.textContent = Math.round(s.vx); hud.style.fontStretch = Math.round(Math.min(150, 50 + Math.max(0, s.vx - 8) * 4.2)) + "%";
        var m = s.t - s.msgAt < 1.3 ? s.msg : ""; if (m !== shown) { shown = m; evt.firstChild.textContent = m; evt.dataset.good = !!m && s.good; }
      }
    });
    [["pjump", "jump"], ["pslide", "slide"]].forEach(function (p) {
      var b = $(p[0]); b.addEventListener("pointerdown", function (e) { e.preventDefault(); toy.press(p[1]); });
      ["pointerup", "pointerleave", "pointercancel"].forEach(function (n) { b.addEventListener(n, function () { toy.release(p[1]); }); });
      b.addEventListener("keydown", function (e) { if ((e.code === "Space" || e.code === "Enter") && !e.repeat) { e.preventDefault(); toy.press(p[1]); } });
      b.addEventListener("keyup", function () { toy.release(p[1]); });
    });
    $("pre").addEventListener("click", function () { toy.restart(); });
  }
  var hot = window.claude && claude.hot;
  if (hot && hot.ready) hot.ready(start); else start(hot && hot.data);
})();
