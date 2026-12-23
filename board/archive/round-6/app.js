(function () {
  var KEY = "fps-board-r6", root = document.documentElement;
  var $ = function (id) { return document.getElementById(id); };
  var esc = function (s) { return String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/"/g, "&quot;"); };
  var blank = function () { return { v: {}, c: {}, n: {}, run: { rule: 0, route: 15, boss: 90, rooms: 4 } }; };
  var state = blank();
  var RUN = [
    { k: "route", name: "Way between rooms:", min: 5, max: 30, step: 5, u: " s" },
    { k: "boss", name: "A boss, for a normal player:", min: 45, max: 180, step: 15, u: " s" },
    { k: "rooms", name: "Rooms per act, if fixed:", min: 3, max: 6, step: 1, u: "" }
  ], RULES = ["As many as you manage", "Fixed number", "Fixed, and the King catches up"];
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
    return '<div class="block"><h3>' + esc(b.title) + "</h3>" + (b.q ? "<p>" + esc(b.q) + "</p>" : "") + '<div class="opts">' + b.options.map(function (o) {
      return '<button type="button" class="opt" data-group="' + b.id + '" data-opt="' + o.id + '" aria-pressed="false">' + 
        "<b>" + esc(o.name) + "</b><span>" + esc(o.text) + '</span><span class="mine">' + o.id + (o.star ? ", my pick" : "") + "</span></button>"; }).join("") + "</div></div>";
  }
  var build = {
    list: listBlock, choice: choiceBlock,
    table: function (b) {
      return '<div class="block"><h3>' + esc(b.title) + "</h3>" + (b.intro ? "<p>" + esc(b.intro) + "</p>" : "") + '<div class="scroll"><table><thead><tr>' + b.cols.map(function (c) { return "<th>" + esc(c) + "</th>"; }).join("") + "</tr></thead><tbody>" +
        b.rows.map(function (r) { return "<tr>" + r.map(function (c) { return "<td>" + esc(c) + "</td>"; }).join("") + "</tr>"; }).join("") + "</tbody></table></div></div>";
    },
    run: function (b) {
      return '<div class="block"><h3>' + esc(b.title) + '</h3><p>How long a room takes is a guess: 95 seconds for a first-timer, 65 for a normal player, 40 for somebody who masters the movement. Choosing cards and doors pauses the clock.</p><div class="run"><div class="chips" role="group" aria-label="Rule for the rooms">' + RULES.map(function (n, i) { return '<button type="button" class="chip" data-rule="' + i + '" aria-pressed="false">' + n + "</button>"; }).join("") + '</div><div class="runctl">' + RUN.map(function (d) {
        return '<div><label for="run-' + d.k + '">' + d.name + ' <b id="runv-' + d.k + '"></b></label><input type="range" id="run-' + d.k + '" min="' + d.min + '" max="' + d.max + '" step="' + d.step + '"></div>'; }).join("") + '</div><div id="runplot"></div><p id="runnote" aria-live="polite"></p></div></div>';
    },
    bosses: function (b) {
      return '<div class="block"><h3>' + esc(b.title) + '</h3><div class="bosses">' + b.items.map(function (i) {
        return '<article class="boss" data-row="' + i.id + '"><canvas data-draw="boss" data-art="' + i.id + '" width="720" height="540" role="img" aria-label="' + esc(i.name) + ', drawn in the game\'s style"></canvas><div class="btxt"><div class="btop"><h4>' + esc(i.name) + '</h4><span class="id">' + i.id + ", was " + esc(i.was) + (i.star ? ", my pick" : "") + "</span></div><p>" + esc(i.who) + "</p><dl>" + [["Changes the rules", i.rule], ["The fight", i.fight], ["If you move well", i.mover], ["Leaves you", i.drop]].map(function (f) { return "<div><dt>" + f[0] + "</dt><dd>" + esc(f[1]) + "</dd></div>"; }).join("") + "</dl>" + verdict(i) + "</div></article>"; }).join("") + "</div></div>";
    },
    rooms: function (b) {
      return '<div class="block"><h3>' + esc(b.title) + "</h3><p>" + esc(b.intro) + '</p><div class="rooms">' + b.items.map(function (i) {
        return '<article class="room" data-row="' + i.id + '">' + plan(i) + '<div class="rtxt"><h4>' + esc(i.name) + '</h4><span class="id">' + i.id + ", " + esc(i.act) + (i.star ? ", my pick" : "") + "</span><p>" + esc(i.text) + "</p>" + verdict(i) + "</div></article>"; }).join("") + "</div></div>";
    }
  };
  // Room plans are 40 by 24 units. Shapes: b box, r ramp, w water, c cane, l line, p post, g gap in the wall.
  var LEVEL = { "1.4": "#6E4A78", "2.8": "#94698F", "6.4": "#C39AA6", "10.4": "#F0D9C0" };
  function plan(i) {
    var s = "", late = "";
    i.plan.forEach(function (q) {
      var t = q[0], x = q[1], y = q[2], w = q[3], h = q[4], v = q[5];
      if (t === "b") { s += '<rect x="' + x + '" y="' + y + '" width="' + w + '" height="' + h + '" fill="' + LEVEL[v] + '" stroke="#1C0E24" stroke-width=".25"/>'; if (w >= 3 && h >= 2) late += '<text x="' + (x + w / 2) + '" y="' + (y + h / 2 + .55) + '" fill="' + (v > 5 ? "#1C0E24" : "#F8EBD3") + '" text-anchor="middle">' + v + "</text>"; }
      else if (t === "r") { var cx = x + w / 2, cy = y + h / 2, a = { e: 0, s: 90, w: 180, n: 270 }[v], L = Math.min(v === "e" || v === "w" ? w : h, 9) * .36; s += '<rect x="' + x + '" y="' + y + '" width="' + w + '" height="' + h + '" fill="#805783" stroke="#1C0E24" stroke-width=".25"/>'; late += '<g transform="translate(' + cx + " " + cy + ") rotate(" + a + ')"><path d="M' + -L + " 0H" + L + "M" + (L - 1) + " -1L" + L + " 0L" + (L - 1) + ' 1" fill="none" stroke="#F8EBD3" stroke-width=".4"/></g>'; }
      else if (t === "w") s += '<rect x="' + x + '" y="' + y + '" width="' + w + '" height="' + h + '" fill="#235E78"/>';
      else if (t === "c") { s += '<rect x="' + x + '" y="' + y + '" width="' + w + '" height="' + h + '" fill="#2F6B4C"/>'; for (var k = 1; k < w; k += 1.5) s += '<path d="M' + (x + k) + " " + (y + .6) + "v" + (h - 1.2) + '" stroke="#57966B" stroke-width=".35" stroke-dasharray="1 .7"/>'; }
      else if (t === "l") s += '<path d="M' + x + " " + y + "L" + w + " " + h + '" stroke="#F07C99" stroke-width=".35" stroke-dasharray="1.2 .5"/>';
      else if (t === "p") late += '<circle cx="' + x + '" cy="' + y + '" r=".75" fill="#F07C99" stroke="#1C0E24" stroke-width=".25"/>';
      else if (t === "g") { var side = w === "n" || w === "s"; late += '<rect x="' + (side ? x : w === "w" ? 0 : 39.3) + '" y="' + (side ? (w === "n" ? 0 : 23.3) : y) + '" width="' + (side ? 4 : .7) + '" height="' + (side ? .7 : 4) + '" fill="#F2A516"/>'; }
    });
    return '<svg viewBox="0 0 40 24" role="img" aria-label="Plan of ' + esc(i.name) + ' from above"><rect width="40" height="24" fill="#3C2447"/>' + s + '<rect x=".35" y=".35" width="39.3" height="23.3" fill="none" stroke="#CDB6C6" stroke-width=".7"/>' + late + "</svg>";
  }

  $("agreed").innerHTML = BOARD.agreed.map(function (a) { return "<div><dt>" + esc(a[0]) + "</dt><dd>" + esc(a[1]) + "</dd></div>"; }).join("");
  $("dropped").innerHTML = "<b>Dropped:</b> " + esc(BOARD.dropped.join("; ")) + ".";
  BOARD.sections.forEach(function (s) {
    var el = document.createElement("section"); el.id = s.id;
    el.innerHTML = '<div class="wrap"><div class="head"><h2>' + esc(s.title) + "</h2><p>" + esc(s.intro) + "</p></div>" + s.blocks.map(function (b) { return build[b.type](b); }).join("") +
      '<div class="note"><label for="note-' + s.id + '">Notes on ' + esc(s.nav.toLowerCase()) + '</label><textarea id="note-' + s.id + '"></textarea></div></div>';
    $("main").appendChild(el);
  });
  $("navlist").innerHTML = [{ id: "set", nav: "Agreed" }].concat(BOARD.sections, [{ id: "report", nav: "Report" }]).map(function (s) { return '<li><a href="#' + s.id + '">' + esc(s.nav) + "</a></li>"; }).join("");

  /* ---------- drawings: made once, when they come near the screen ---------- */
  function draw(cv) { Art.boss(cv, cv.dataset.art); }
  function watchArt() {
    var io = new IntersectionObserver(function (es) { es.forEach(function (e) { if (e.isIntersecting) { io.unobserve(e.target); draw(e.target); } }); }, { rootMargin: "600px" });
    document.querySelectorAll("[data-draw]").forEach(function (cv) { io.observe(cv); });
  }

  /* ---------- what fits in a run ---------- */
  var PLAYERS = [{ name: "First-timer", room: 95, boss: 1.4 }, { name: "Normal player", room: 65, boss: 1 }, { name: "Expert", room: 40, boss: .7 }], BIG = 1200, AT = [390, 780, 1200];
  function live(p, o) {
    var t = 0, parts = [], rooms = 0, bosses = 0, add = function (k, s) { parts.push({ k: k, a: t, s: s }); t += s; };
    for (var act = 0; act < 3; act++) {
      for (var n = 0; o.rule === 0 ? t < AT[act] : n < o.rooms; n++) { if (o.rule === 2 && t >= BIG) break; add("room", p.room); rooms++; t += o.route; }
      if (act < 2 && !(o.rule === 2 && t >= BIG)) { add("boss", o.boss * p.boss); bosses++; t += o.route; }
    }
    add("king", o.boss * 1.5 * p.boss); return { parts: parts, rooms: rooms, bosses: bosses, end: t, king: t - o.boss * 1.5 * p.boss };
  }
  function clock(s) { return Math.floor(s / 60) + ":" + ("0" + Math.round(s % 60)).slice(-2); }
  function runs() {
    var o = state.run, R = PLAYERS.map(function (p) { return live(p, o); }), top = Math.max(1500, Math.max.apply(null, R.map(function (r) { return r.end; })) + 30), X = function (s) { return (s / top * 100).toFixed(2) + "%"; }, h = "";
    RUN.forEach(function (d) { $("run-" + d.k).value = o[d.k]; $("runv-" + d.k).textContent = o[d.k] + d.u; }); $("run-rooms").disabled = o.rule === 0;
    document.querySelectorAll("[data-rule]").forEach(function (b) { b.setAttribute("aria-pressed", +b.dataset.rule === o.rule); });
    h += '<div class="legend"><span><i class="k-room"></i>Room</span><span><i class="k-boss"></i>Boss</span><span><i class="k-king"></i>The King</span></div><div class="tracks"><div class="mark" style="left:' + X(BIG) + '"></div>';
    R.forEach(function (r, k) { h += '<div class="who"><b>' + PLAYERS[k].name + "</b> " + r.rooms + " rooms, " + r.bosses + (r.bosses === 1 ? " boss" : " bosses") + ", the King at " + clock(r.king) + '</div><div class="track">' + r.parts.map(function (q) { return '<i class="k-' + q.k + '" style="left:' + X(q.a) + ";width:" + X(q.s) + '"></i>'; }).join("") + "</div>"; });
    h += '<div class="axis">'; for (var m = 0; m * 60 < top; m += top > 2100 ? 10 : 5) h += '<span style="left:' + X(m * 60) + '">' + m + (m ? "" : " min") + "</span>"; $("runplot").innerHTML = h + "</div></div>";
    var a = R[0], c = R[2]; $("runnote").textContent = o.rule === 0 ? "Everyone meets the King just after minute 20. The expert opens " + (c.rooms - a.rooms) + " more doors than the first-timer, and each door is a part, a mask or money."
      : o.rule === 1 ? "Everyone opens " + a.rooms + " doors. The expert is done in " + Math.round(c.end / 60) + " minutes, and the first-timer needs " + Math.round(a.end / 60) + "."
      : a.rooms < c.rooms || a.bosses < 2 ? "The King catches the first-timer after " + a.rooms + " rooms, before they've seen everything the expert gets." : "With these numbers the King never catches anyone.";
  }

  function sync() {
    document.querySelectorAll("[data-set]").forEach(function (b) { b.setAttribute("aria-pressed", state.v[b.dataset.id] === b.dataset.set); });
    document.querySelectorAll("[data-row]").forEach(function (r) { r.dataset.v = state.v[r.dataset.row] || ""; });
    document.querySelectorAll("[data-group]").forEach(function (b) { b.setAttribute("aria-pressed", state.c[b.dataset.group] === b.dataset.opt); });
    eachList(function (s, b) {
      if (!b.limit) return; var n = b.items.filter(function (i) { return state.v[i.id] === "keep"; }).length, el = $("count-" + b.id);
      el.textContent = "Keeping " + n + " of " + b.limit + (n > b.limit ? ", cut " + (n - b.limit) + " more" : ""); el.dataset.state = n > b.limit ? "over" : n === b.limit ? "ok" : "";
    });
    $("out").value = report();
    var t = totals(); $("prog").textContent = t.done + " of " + t.all + " decided";
  }
  function fields() {
    document.querySelectorAll('textarea[id^="note-"]').forEach(function (t) { t.value = state.n[t.id.slice(5)] || ""; });
  }
  function eachList(fn) { BOARD.sections.forEach(function (s) { s.blocks.forEach(function (b) { if (b.items) fn(s, b); }); }); }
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
    var rn = RULES[state.run.rule].toLowerCase() + ", " + RUN.map(function (d) { return d.name.replace(":", "").toLowerCase() + " " + state.run[d.k] + d.u; }).join(", ");
    BOARD.sections.forEach(function (s) {
      var L = []; if (s.id === "clock" && JSON.stringify(state.run) !== JSON.stringify(blank().run)) L.push("Model left at: " + rn);
      s.blocks.forEach(function (b) {
        if (!b.items) return;
        var by = { keep: [], maybe: [], cut: [] }; b.items.forEach(function (i) { if (state.v[i.id]) by[state.v[i.id]].push(i.id + " " + i.name); });
        if (!by.keep.length && !by.maybe.length && !by.cut.length) return;
        L.push(b.title + (b.limit ? " (" + by.keep.length + " of " + b.limit + " kept)" : ""));
        ["keep", "maybe", "cut"].forEach(function (v) { if (by[v].length) L.push("- " + v[0].toUpperCase() + v.slice(1) + ": " + by[v].join(", ")); });
      });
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
    var b = e.target.closest("button"), d = b ? b.dataset : {}; if (!b) return;
    if (d.set) { if (state.v[d.id] === d.set) delete state.v[d.id]; else state.v[d.id] = d.set; changed(); }
    else if (d.group) { if (state.c[d.group] === d.opt) delete state.c[d.group]; else state.c[d.group] = d.opt; changed(); }
    else if (d.rule) { state.run.rule = +d.rule; runs(); changed(); }
  });
  document.addEventListener("input", function (e) {
    var t = e.target;
    if (/^run-/.test(t.id)) { state.run[t.id.slice(4)] = +t.value; runs(); changed(); return; }
    if (/^note-/.test(t.id)) state.n[t.id.slice(5)] = t.value; else return; changed();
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
    armed = 0; this.textContent = "Clear everything"; state = blank(); fields(); changed(); runs(); $("done").textContent = "Cleared.";
  });

  /* ---------- start ---------- */
  function start(kept) {
    var saved = kept && kept.v ? kept : null;
    if (!saved) try { saved = JSON.parse(localStorage.getItem(KEY)); } catch (e) {}
    if (saved) state = Object.assign(blank(), saved);
    fields(); sync(); runs(); watchArt();
    // The hero is the one thing that moves by itself: the King's float comes a little closer, then the street starts over.
    var hero = $("hero"), far = 34, night = function () { Art.retro(hero, { res: 1, col: 1, wob: 1, tex: 1, candle: .15 + (far - 23) / 40, king: far, fog: 30 }); }; night();
    if (!matchMedia("(prefers-reduced-motion: reduce)").matches) {
      var seen = true; new IntersectionObserver(function (e) { seen = e[0].isIntersecting; }).observe(hero);
      setInterval(function () { if (!seen || document.hidden) return; far -= .12; if (far < 23) far = 48; night(); }, 200);
    }
  }
  var hot = window.claude && claude.hot;
  if (hot && hot.ready) hot.ready(start); else start(hot && hot.data);
})();
