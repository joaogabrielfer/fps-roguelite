(function () {
  var KEY = "fps-board-r5", root = document.documentElement;
  var $ = function (id) { return document.getElementById(id); };
  var esc = function (s) { return String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/"/g, "&quot;"); };
  var blank = function () { return { v: {}, c: {}, n: {}, mix: { res: 2, col: 1, wob: 0, tex: 1 }, ash: { foe: 20, you: 12, burn: 2, exit: 3 } }; };
  var state = blank();
  var MIX = [
    { k: "res", name: "Size of the picture", opts: ["180 lines", "270", "360", "540"], star: 2, why: "Fewer lines mean bigger pixels, but at full speed you need to see far." },
    { k: "col", name: "Colours", opts: ["Very few", "Few", "Many"], star: 1, why: "Fewer colours mean more dithering dots." },
    { k: "wob", name: "Wobble", opts: ["None", "Light", "Strong"], star: 0, why: "The shaky corners of the first PlayStation. In motion it's far stronger than in a still, and tiring at your speeds." },
    { k: "tex", name: "Texture", opts: ["Flat", "Soft", "Rough"], star: 1, why: "Flat is the cleanest, rough is the dirtiest." }
  ];
  var ASH = [
    { k: "foe", name: "Enemies get tougher per chamber:", min: 10, max: 35, step: 1, u: "%" },
    { k: "you", name: "You get stronger per chamber:", min: 0, max: 25, step: 1, u: "%" },
    { k: "burn", name: "Candle speed:", min: 1, max: 3, step: 0.25, u: "x" },
    { k: "exit", name: "Chambers between exits:", min: 1, max: 6, step: 1, u: "" }
  ];
  /* ---------- building the page ---------- */
  function verdict(i) {
    return '<div class="verdict" role="group" aria-label="Verdict on ' + esc(i.name) + '">' + ["keep", "maybe", "cut"].map(function (v) {
      return '<button type="button" data-id="' + i.id + '" data-set="' + v + '" aria-pressed="false">' + v[0].toUpperCase() + v.slice(1) + "</button>"; }).join("") + "</div>";
  }
  function nameCell(i, extra) {
    var meta = [i.id]; if (i.cost) meta.push(i.cost + (i.cost > 1 ? " points" : " point")); if (extra) meta.push(extra); if (i.tag) meta.push(i.tag); if (i.star) meta.push("my pick");
    return '<div class="name"><span class="nm">' + esc(i.name) + '</span><span class="id">' + esc(meta.join(", ")) + "</span>" + (i.tier ? '<span class="tier" data-t="' + i.tier + '">' + BOARD.tiers[i.tier] + "</span>" : "") + "</div>";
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
    return '<div class="block"><h3>' + esc(b.title) + "</h3>" + (b.q ? "<p>" + esc(b.q) + "</p>" : "") + '<div class="opts' + (b.draw === "low" ? " big" : b.draw ? " covers" : "") + '">' + b.options.map(function (o) {
      return '<button type="button" class="opt" data-group="' + b.id + '" data-opt="' + o.id + '" aria-pressed="false">' + (b.draw ? '<canvas class="' + (b.draw === "name" ? "art" : "") + '" data-draw="' + b.draw + '" data-art="' + o.id + '" data-title="' + esc(o.name) + '" width="' + (b.draw === "name" ? '780" height="1040' : '480" height="270') + '"></canvas>' : "") +
        "<b>" + esc(o.name) + "</b><span>" + esc(o.text) + '</span><span class="mine">' + o.id + (o.star ? ", my pick" : "") + "</span></button>"; }).join("") + "</div></div>";
  }
  var build = {
    list: listBlock, choice: choiceBlock,
    table: function (b) {
      return '<div class="block"><h3>' + esc(b.title) + "</h3>" + (b.intro ? "<p>" + esc(b.intro) + "</p>" : "") + '<div class="scroll"><table><thead><tr>' + b.cols.map(function (c) { return "<th>" + esc(c) + "</th>"; }).join("") + "</tr></thead><tbody>" +
        b.rows.map(function (r) { return "<tr>" + r.map(function (c) { return "<td>" + esc(c) + "</td>"; }).join("") + "</tr>"; }).join("") + "</tbody></table></div></div>";
    },
    ash: function (b) {
      return '<div class="block"><h3>' + esc(b.title) + '</h3><p>Each line is a kind of build. The higher it goes, the longer a room takes, and when it crosses the dashed line the candle runs out before the room does. A rough model with made-up builds, only good for comparing settings.</p><div class="ash"><div class="ashctl">' + ASH.map(function (d) {
        return '<div><label for="ash-' + d.k + '">' + d.name + ' <b id="ashv-' + d.k + '"></b></label><input type="range" id="ash-' + d.k + '" min="' + d.min + '" max="' + d.max + '" step="' + d.step + '"></div>'; }).join("") + '</div><div class="ashplot" id="ashplot"></div><div class="scroll"><table id="ashtable"></table></div><p class="muted" id="ashnote" aria-live="polite"></p><div class="act"><button type="button" class="btn" id="ash-reset">Back to my numbers</button></div></div></div>';
    },
    mixer: function (b) {
      return '<div class="block"><h3>' + esc(b.title) + '</h3><div class="mixer"><canvas id="mix" width="640" height="360" role="img" aria-label="The parade street in the retro look, with your settings"></canvas><div class="mixctl">' + MIX.map(function (d) {
        return '<div role="group" aria-label="' + d.name + '"><b>' + d.name + '</b><div class="chips">' + d.opts.map(function (n, i) { return '<button type="button" class="chip" data-mix="' + d.k + '" data-i="' + i + '" aria-pressed="false">' + n + (i === d.star ? ' <span class="dot" aria-label="my pick">★</span>' : "") + "</button>"; }).join("") + "</div><span>" + d.why + "</span></div>"; }).join("") + "</div></div></div>";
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
  $("navlist").innerHTML = [{ id: "pitch", nav: "Pitch" }, { id: "set", nav: "Agreed" }].concat(BOARD.sections, [{ id: "report", nav: "Report" }]).map(function (s) { return '<li><a href="#' + s.id + '">' + esc(s.nav) + "</a></li>"; }).join("");

  /* ---------- the pitch: undecided words open a small menu, and it's the same choice as the one further down ---------- */
  var CH = {}; BOARD.sections.forEach(function (s) { s.blocks.forEach(function (b) { if (b.type === "choice") CH[b.id] = b; }); });
  function pick(id) { var b = CH[id]; return b.options.filter(function (o) { return o.id === state.c[id]; })[0] || b.options.filter(function (o) { return o.star; })[0]; }
  function said(id) { var o = pick(id); return BOARD.pitch.words[id] ? BOARD.pitch.words[id][o.id] : o.name; }
  function fill(text, slot) { return text.split(/\{(\w+)\}/).map(function (p, i) { return i % 2 ? (p === "KF" && pick("RO").id === "RO2" ? slot(null, "a war hammer") : slot(p, said(p))) : slot(null, p); }).join(""); }
  function plain(id, t) { return t; }
  function slot(id, t) { return id ? '<span role="button" tabindex="0" class="slot" data-slot="' + id + '" data-open="' + !state.c[id] + '" aria-haspopup="true">' + esc(t) + "</span>" : esc(t); }
  var shown = "";
  function pitch() {
    var P = BOARD.pitch, n = 0; Object.keys(P.words).concat(["FN", "TA"]).forEach(function (k) { if (!state.c[k]) n++; });
    $("pitchtext").innerHTML = "<h2>" + slot("FN", said("FN")) + '</h2><p class="tag">' + slot("TA", said("TA")) + "</p>" + P.paras.map(function (p) { return "<p>" + fill(p, slot) + "</p>"; }).join("");
    $("pitchpoints").innerHTML = P.points.map(function (p) { return "<div><dt>" + esc(p[0]) + "</dt><dd>" + fill(p[1], slot) + "</dd></div>"; }).join("");
    $("pitchshort").textContent = P.short;
    $("pitchnote").textContent = n ? "Press the underlined words to change them. " + n + (n === 1 ? " is" : " are") + " still open and showing my pick." : "Every part of the pitch is chosen. You can still press the underlined words to change them.";
    if (shown !== said("FN")) { shown = said("FN"); Art.cover($("pitchcover"), "CV1", shown); }
  }
  function pitchText() { var P = BOARD.pitch; return said("FN") + ". " + said("TA") + "\n" + P.paras.map(function (p) { return fill(p, plain); }).join("\n") + "\n" + P.points.map(function (p) { return "- " + p[0] + ": " + fill(p[1], plain); }).join("\n"); }
  function menu(btn) {
    var m = $("slotmenu"), id = btn && btn.dataset.slot; if (!id || (!m.hidden && m.dataset.id === id)) { m.hidden = true; return; }
    m.dataset.id = id; m.innerHTML = "<b>" + esc(CH[id].title) + "</b>" + CH[id].options.map(function (o) { return '<button type="button" data-pitch="' + id + '" data-o="' + o.id + '" aria-pressed="' + (state.c[id] === o.id) + '">' + esc(BOARD.pitch.words[id] ? BOARD.pitch.words[id][o.id] : o.name) + (o.star ? ' <span aria-label="my pick">★</span>' : "") + "</button>"; }).join("");
    m.hidden = false; var w = $("pitchbox").getBoundingClientRect(), r = btn.getClientRects()[0]; m.style.left = Math.max(0, Math.min(w.width - m.offsetWidth, r.left - w.left)) + "px"; m.style.top = r.bottom - w.top + 6 + "px"; (m.querySelector('[aria-pressed="true"]') || m.querySelector("button")).focus({ preventScroll: true });
  }

  /* ---------- drawings: made once, when they come near the screen ---------- */
  function draw(cv) { cv.dataset.done = 1; if (cv.dataset.draw === "name") Art.cover(cv, "CV1", cv.dataset.title); else if (cv.dataset.draw === "low") Art.low(cv, cv.dataset.art); }
  function mixer() { var m = state.mix; Art.retro($("mix"), { res: m.res, col: m.col, wob: m.wob, tex: m.tex, candle: .8 }); }
  function watchArt() {
    var io = new IntersectionObserver(function (es) { es.forEach(function (e) { if (e.isIntersecting) { io.unobserve(e.target); draw(e.target); } }); }, { rootMargin: "600px" });
    document.querySelectorAll("[data-draw]").forEach(function (cv) { io.observe(cv); });
    if (document.fonts && document.fonts.load) document.fonts.load('40px "Bowlby One"').then(function () { document.querySelectorAll('[data-draw="name"]').forEach(function (cv) { if (cv.dataset.done) draw(cv); }); shown = ""; pitch(); }, function () {});
  }

  /* ---------- the endless model ---------- */
  // A full candle is 30 s and a room's 40 kills give back 2 s each, all divided by how fast it burns.
  // power 1 clears the King's last room in 45 s.
  var BUILDS = [{ name: "Normal build", power: 1.1, c: "#3987e5" }, { name: "Strong build", power: 1.7, c: "#C98500" }, { name: "Mutated build", power: 3, c: "#D55181" }], ROOMS = 40, plot;
  function climb(power, o) {
    var foe = 1, you = power, limit = 110 / o.burn, pts = [], teeth = 0, safe = 0, time = 0, n;
    for (n = 1; n <= ROOMS; n++) { foe *= 1 + o.foe / 100; you *= 1 + o.you / 100; var t = 45 * foe / you; pts.push(t); if (t > limit) break; time += Math.max(12, t) + 10; teeth += 20 * Math.pow(1.25, n - 1); if (n % o.exit === 0) safe = teeth; }
    var done = Math.min(n - 1, ROOMS); return { pts: pts, n: done, time: time / 60, all: teeth, safe: safe, exit: done - done % o.exit, limit: limit };
  }
  function num(v) { return v >= 1000 ? Math.round(v / 100) / 10 + "k" : String(Math.round(v)); }
  function ash() {
    var o = state.ash, R = BUILDS.map(function (b) { return climb(b.power, o); }), lim = R[0].limit, narrow = $("ashplot").clientWidth < 620, W = narrow ? 420 : 1000, H = narrow ? 330 : 360, L = 52, Rt = narrow ? 14 : 26, T = 40, B = 46;
    var N = Math.max(6, Math.min(ROOMS, Math.max.apply(null, R.map(function (r) { return r.n; })) + 2)), top = lim * 1.3, X = function (n) { return L + n / N * (W - L - Rt); }, Y = function (v) { return T + (1 - Math.min(v, top) / top) * (H - T - B); }, s = "", i;
    ASH.forEach(function (d) { $("ash-" + d.k).value = o[d.k]; $("ashv-" + d.k).textContent = o[d.k] + d.u; });
    var stp = top > 120 ? 40 : 20; for (i = 0; i <= top; i += stp) s += '<line x1="' + L + '" x2="' + (W - Rt) + '" y1="' + Y(i) + '" y2="' + Y(i) + '" class="grid"/><text x="' + (L - 9) + '" y="' + (Y(i) + 5) + '" text-anchor="end">' + i + "</text>";
    var xs = N > 24 ? 5 : N > 12 ? 3 : 1; for (i = 0; i <= N; i += xs) s += '<text x="' + X(i) + '" y="' + (H - B + 22) + '" text-anchor="middle">' + i + "</text>";
    s += '<text x="' + L + '" y="16">Seconds to clear a room</text><text x="' + (W - Rt) + '" y="' + (H - 4) + '" text-anchor="end">Chambers after the King</text>';
    s += '<line x1="' + L + '" x2="' + (W - Rt) + '" y1="' + Y(lim) + '" y2="' + Y(lim) + '" class="limit"/><text x="' + (L + 8) + '" y="' + (Y(lim) - 9) + '" class="strong">The candle lasts ' + Math.round(lim) + " s</text>";
    R.forEach(function (r, k) {
      var pts = [[0, 45 / BUILDS[k].power]].concat(r.pts.map(function (v, j) { return [j + 1, v]; })), last = pts.length - 1, a = pts[last - 1], b = pts[last];
      if (b && b[1] > lim) { var f = (lim - a[1]) / (b[1] - a[1]); if (f < 0) f = 0; pts[last] = [a[0] + (b[0] - a[0]) * f, Math.max(lim, Math.min(a[1], lim))]; }
      var e = pts[pts.length - 1]; s += '<path d="M' + pts.map(function (p) { return X(p[0]).toFixed(1) + " " + Y(p[1]).toFixed(1); }).join("L") + '" fill="none" stroke="' + BUILDS[k].c + '" stroke-width="2.5" stroke-linejoin="round"/><circle cx="' + X(e[0]) + '" cy="' + Y(e[1]) + '" r="6" fill="' + BUILDS[k].c + '" stroke="#2C1837" stroke-width="2"/>';
    });
    s += '<g id="ashhover" visibility="hidden"><line y1="' + T + '" y2="' + (H - B) + '" class="cross"/></g>';
    $("ashplot").innerHTML = '<div class="legend">' + BUILDS.map(function (b) { return '<span><i style="background:' + b.c + '"></i>' + b.name + "</span>"; }).join("") + '</div><svg viewBox="0 0 ' + W + " " + H + '" role="img" aria-label="Seconds to clear a room by chamber, for three builds. The table below has the results.">' + s + '</svg><div class="tip" id="ashtip" hidden></div>';
    $("ashtable").innerHTML = "<thead><tr><th>Build</th><th>Chambers cleared</th><th>Extra minutes</th><th>Teeth, leaving at the last exit</th><th>Teeth, pushing on and dying</th></tr></thead><tbody>" + R.map(function (r, k) {
      return "<tr><td>" + BUILDS[k].name + "</td><td>" + r.n + (r.n >= ROOMS ? " or more" : "") + "</td><td>" + Math.round(r.time) + "</td><td>" + (r.exit ? num(r.safe) + ", at chamber " + r.exit : "Never reaches one") + "</td><td>" + num(r.all * .4) + "</td></tr>"; }).join("") + "</tbody>";
    var m = R[2].n, n0 = R[0].n;
    $("ashnote").textContent = m >= ROOMS ? "A mutated build basically never stops here. Enemies have to climb clearly faster than you do." : n0 < o.exit ? "A normal build dies before the first exit, so for most players going on would be a trap." : "A normal build gets a taste, and a mutated one goes " + (m - n0) + " chambers further. Dying keeps 40% of the teeth, so leaving on time is worth it.";
    plot = { R: R, X: X, N: N, W: W };
  }
  function ashHover(e) {
    var svg = $("ashplot").querySelector("svg"), box = svg.getBoundingClientRect(), x = (e.clientX - box.left) / box.width * plot.W, n = Math.max(1, Math.min(plot.N, Math.round((x - plot.X(0)) / (plot.X(1) - plot.X(0))))), g = $("ashhover"), tip = $("ashtip"), px = plot.X(n) / plot.W * box.width;
    g.setAttribute("visibility", "visible"); g.setAttribute("transform", "translate(" + plot.X(n) + " 0)");
    tip.innerHTML = "<b>Chamber " + n + "</b>" + plot.R.map(function (r, k) { return '<span><i style="background:' + BUILDS[k].c + '"></i>' + BUILDS[k].name + ": " + (n <= r.n ? Math.round(r.pts[n - 1]) + " s" : "candle out") + "</span>"; }).join("");
    tip.hidden = false; tip.style.left = Math.max(0, Math.min(box.width - tip.offsetWidth, px + 14 + tip.offsetWidth > box.width ? px - tip.offsetWidth - 14 : px + 14)) + "px";
  }

  function sync() {
    document.querySelectorAll("[data-set]").forEach(function (b) { b.setAttribute("aria-pressed", state.v[b.dataset.id] === b.dataset.set); });
    document.querySelectorAll("[data-row]").forEach(function (r) { r.dataset.v = state.v[r.dataset.row] || ""; });
    document.querySelectorAll("[data-group]").forEach(function (b) { b.setAttribute("aria-pressed", state.c[b.dataset.group] === b.dataset.opt); });
    eachList(function (s, b) {
      if (!b.limit) return; var n = b.items.filter(function (i) { return state.v[i.id] === "keep"; }).length, el = $("count-" + b.id);
      el.textContent = "Keeping " + n + " of " + b.limit + (n > b.limit ? ", cut " + (n - b.limit) + " more" : ""); el.dataset.state = n > b.limit ? "over" : n === b.limit ? "ok" : "";
    });
    document.querySelectorAll("[data-mix]").forEach(function (b) { b.setAttribute("aria-pressed", state.mix[b.dataset.mix] === +b.dataset.i); });
    pitch(); $("out").value = report();
    var t = totals(); $("prog").textContent = t.done + " of " + t.all + " decided";
  }
  function fields() {
    document.querySelectorAll('textarea[id^="note-"]').forEach(function (t) { t.value = state.n[t.id.slice(5)] || ""; });
  }
  function eachList(fn) { BOARD.sections.forEach(function (s) { s.blocks.forEach(function (b) { if (b.type === "list") fn(s, b); }); }); }
  function eachChoice(fn) { BOARD.sections.forEach(function (s) { s.blocks.forEach(function (b) { if (b.type === "choice") fn(s, b); }); }); }
  function totals() {
    var all = 0, done = 0;
    eachList(function (s, b) { b.items.forEach(function (i) { all++; if (state.v[i.id]) done++; }); });
    eachChoice(function (s, b) { all++; if (state.c[b.id]) done++; });
    return { all: all, done: done };
  }

  function report() {
    var t = totals(), o = ["FPS ROGUELITE BOARD, ROUND " + BOARD.round + " REPORT", t.done + " of " + t.all + " decided. Blank means still open.", ""];
    var open = [];
    o.push("CHOICES");
    eachChoice(function (s, b) { var p = b.options.filter(function (x) { return x.id === state.c[b.id]; })[0]; if (p) o.push("- " + b.title + " " + p.id + " " + p.name); else open.push(b.title); });
    if (open.length) o.push("- Still open: " + open.join(" / "));
    o.push("");
    var mx = MIX.map(function (d) { return d.name.toLowerCase() + " " + d.opts[state.mix[d.k]].toLowerCase(); }).join(", "), as = ASH.map(function (d) { return d.name.replace(":", "").toLowerCase() + " " + state.ash[d.k] + d.u; }).join(", "), base = blank();
    BOARD.sections.forEach(function (s) {
      var L = []; if (s.id === "after") L.push("Model" + (JSON.stringify(state.ash) === JSON.stringify(base.ash) ? " (untouched)" : "") + ": " + as); if (s.id === "look") L.push("Retro mixer" + (JSON.stringify(state.mix) === JSON.stringify(base.mix) ? " (untouched)" : "") + ": " + mx);
      s.blocks.forEach(function (b) {
        if (b.type !== "list") return;
        var by = { keep: [], maybe: [], cut: [] }; b.items.forEach(function (i) { if (state.v[i.id]) by[state.v[i.id]].push(i.id + " " + i.name); });
        if (!by.keep.length && !by.maybe.length && !by.cut.length) return;
        L.push(b.title + (b.limit ? " (" + by.keep.length + " of " + b.limit + " kept)" : ""));
        ["keep", "maybe", "cut"].forEach(function (v) { if (by[v].length) L.push("- " + v[0].toUpperCase() + v.slice(1) + ": " + by[v].join(", ")); });
      });
      if ((state.n[s.id] || "").trim()) L.push("Note: " + state.n[s.id].trim());
      if (L.length) o.push(s.nav.toUpperCase(), L.join("\n"), "");
    });
    if ((state.n.set || "").trim()) o.push("CORRECTIONS TO WHAT WE AGREED", state.n.set.trim(), "");
    o.push("PITCH" + (Object.keys(BOARD.pitch.words).concat(["FN", "TA"]).some(function (k) { return !state.c[k]; }) ? " (open parts use Claude's picks)" : ""), pitchText(), "");
    return o.join("\n").trim() + "\n";
  }

  function save() { try { localStorage.setItem(KEY, JSON.stringify(state)); } catch (e) {} if (window.claude && claude.hot && claude.hot.snapshot) claude.hot.snapshot(function () { return state; }); }
  function changed() { sync(); save(); }

  /* ---------- input ---------- */
  document.addEventListener("click", function (e) {
    var b = e.target.closest("button, .slot"), d = b ? b.dataset : {};
    if (d.slot) { menu(b); return; }
    if (d.pitch) { state.c[d.pitch] = d.o; menu(); changed(); var back = document.querySelector('[data-slot="' + d.pitch + '"]'); if (back) back.focus({ preventScroll: true }); return; }
    if (!e.target.closest("#slotmenu")) menu(); if (!b) return;
    if (d.set) { if (state.v[d.id] === d.set) delete state.v[d.id]; else state.v[d.id] = d.set; changed(); }
    else if (d.group) { if (state.c[d.group] === d.opt) delete state.c[d.group]; else state.c[d.group] = d.opt; changed(); }
    else if (d.mix) { state.mix[d.mix] = +d.i; mixer(); changed(); }
    else if (b.id === "ash-reset") { state.ash = blank().ash; ash(); changed(); }
  });
  $("ashplot").addEventListener("pointermove", ashHover); $("ashplot").addEventListener("pointerdown", ashHover);
  $("ashplot").addEventListener("pointerleave", function () { $("ashhover").setAttribute("visibility", "hidden"); $("ashtip").hidden = true; });
  var wide = $("ashplot").clientWidth < 620; addEventListener("resize", function () { var w = $("ashplot").clientWidth < 620; if (w !== wide) { wide = w; ash(); } });
  document.addEventListener("input", function (e) {
    var t = e.target;
    if (/^ash-/.test(t.id)) { state.ash[t.id.slice(4)] = +t.value; ash(); changed(); return; }
    if (/^note-/.test(t.id)) state.n[t.id.slice(5)] = t.value; else return; changed();
  });
  document.addEventListener("keydown", function (e) { var s = e.target.closest && e.target.closest(".slot"); if (s && (e.key === "Enter" || e.key === " ")) { e.preventDefault(); menu(s); return; } if (e.key === "Escape" && !$("slotmenu").hidden) { var id = $("slotmenu").dataset.id; menu(); document.querySelector('[data-slot="' + id + '"]').focus(); } });
  $("pitchcopy").addEventListener("click", function () {
    var me = this, say = function (t) { me.textContent = t; setTimeout(function () { me.textContent = "Copy the pitch"; }, 1800); }, txt = pitchText() + "\n\nShort version: " + BOARD.pitch.short;
    try { navigator.clipboard.writeText(txt).then(function () { say("Copied"); }, function () { say("It's also at the end of the report"); }); } catch (x) { say("It's also at the end of the report"); }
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
    armed = 0; this.textContent = "Clear everything"; state = blank(); fields(); changed(); ash(); mixer(); $("done").textContent = "Cleared.";
  });

  /* ---------- start ---------- */
  function start(kept) {
    var saved = kept && kept.v ? kept : null;
    if (!saved) try { saved = JSON.parse(localStorage.getItem(KEY)); } catch (e) {}
    if (saved) state = Object.assign(blank(), saved);
    fields(); sync(); ash(); mixer(); watchArt();
    // The hero is the one thing that moves by itself: the candle burns down and the fog closes in, then a kill fills it.
    var hero = $("hero"), level = .85, night = function () { Art.retro(hero, { res: 0, col: 1, wob: 0, tex: 1, candle: level, fog: 5 + level * 17, tint: [58 + (1 - level) * 28, 30 + (1 - level) * 38, 66 + (1 - level) * 24], thick: 1 - level }); }; night();
    if (!matchMedia("(prefers-reduced-motion: reduce)").matches) {
      var seen = true; new IntersectionObserver(function (e) { seen = e[0].isIntersecting; }).observe(hero);
      setInterval(function () { if (!seen || document.hidden) return; level -= .014; if (level < .04) level = 1; night(); }, 160);
    }
  }
  var hot = window.claude && claude.hot;
  if (hot && hot.ready) hot.ready(start); else start(hot && hot.data);
})();
