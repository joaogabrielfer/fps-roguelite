(function () {
  var KEY = "fps-board-r4", root = document.documentElement;
  var $ = function (id) { return document.getElementById(id); };
  var esc = function (s) { return String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/"/g, "&quot;"); };
  var blank = function () { return { v: {}, c: {}, n: {}, names: {}, own: {}, level: 70, minute: 12, luck: 0, slots: 2, cover: 0 }; };
  var state = blank();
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
    return '<div class="block"><h3>' + esc(b.title) + "</h3>" + (b.q ? "<p>" + esc(b.q) + "</p>" : "") + (b.tryNames ? '<div class="chips">' + b.tryNames.map(function (n, i) { return '<button type="button" class="chip" data-cover="' + i + '" aria-pressed="false">' + esc(n) + "</button>"; }).join("") + "</div>" : "") + '<div class="opts' + (b.visual || b.draw === "look" ? " big" : b.draw ? " covers" : "") + '">' + b.options.map(function (o) {
      return '<button type="button" class="opt" data-group="' + b.id + '" data-opt="' + o.id + '" aria-pressed="false">' + (b.visual ? '<canvas data-hud="' + o.id + '" width="960" height="540"></canvas>' : b.draw ? '<canvas class="art" data-draw="' + b.draw + '" data-art="' + o.id + '" width="' + (b.draw === "cover" ? '780" height="1040' : '1120" height="630') + '"></canvas>' : "") +
        "<b>" + esc(o.name) + "</b><span>" + esc(o.text) + '</span><span class="mine">' + o.id + (o.star ? ", my pick" : "") + "</span></button>"; }).join("") + "</div></div>";
  }
  var build = {
    list: listBlock, choice: choiceBlock,
    table: function (b) {
      return '<div class="block"><h3>' + esc(b.title) + "</h3>" + (b.intro ? "<p>" + esc(b.intro) + "</p>" : "") + '<div class="scroll"><table><thead><tr>' + b.cols.map(function (c) { return "<th>" + esc(c) + "</th>"; }).join("") + "</tr></thead><tbody>" +
        b.rows.map(function (r) { return "<tr>" + r.map(function (c) { return "<td>" + esc(c) + "</td>"; }).join("") + "</tr>"; }).join("") + "</tbody></table></div></div>";
    },
    hud: function (b) {
      return '<div class="block"><h3>' + esc(b.title) + '</h3></div><div class="dials"><div><label for="d-level">Candle</label><input type="range" id="d-level" min="0" max="100" value="70"><div><span>Out</span><span>Full</span></div></div><div><label for="d-minute">The King</label><input type="range" id="d-minute" min="0" max="20" step="0.5" value="12"><div><span>Start of the run</span><span>He\'s here</span></div></div></div>';
    },
    levelup: function (b) {
      return '<div class="block"><h3>' + esc(b.title) + '</h3><p>25 levels, about one run. Move the luck slider to feel the difference. While you have an empty mask slot, a mask can show up.</p><div class="lvl"><div class="lvltop"><h4 id="lvn"></h4><div class="ctl"><div><label for="lv-luck">Luck: <span id="lv-luckv"></span></label><input type="range" id="lv-luck" min="0" max="150" step="5" value="0"></div><div><label for="lv-slots">Empty mask slots at the start: <span id="lv-slotsv"></span></label><input type="range" id="lv-slots" min="0" max="6" value="2"></div><button type="button" class="btn" id="lv-reset">New run</button></div></div><div class="muted" id="lvodds"></div><div class="cards" id="lvcards"></div><div class="got" id="lvgot" aria-live="polite"></div></div></div>';
    },
    names: function (b) {
      return '<div class="block"><div class="bh"><h3>' + esc(b.title) + '</h3><button type="button" class="btn" data-fill="' + b.id + '">Use Claude\'s picks for the blank ones</button></div>' + (b.sample ? '<div class="sample" id="sample"></div><p>Columns: ' + esc(b.heads.join(", ").toLowerCase()) + '. A star marks my pick.</p>' : "<p>The first is the new name, the second is the old one.</p>") + '<div class="rows' + (b.free ? "" : " two") + '">' + b.rows.map(function (r) {
        return '<div class="nrow"><div class="name"><span class="nm">' + esc(r[1]) + '</span><span class="id">' + r[0] + '</span></div><div class="chips">' + r[2].map(function (n, i) { return '<button type="button" class="chip" data-name="' + r[0] + '" data-i="' + i + '" aria-pressed="false">' + esc(n) + (b.free && i === r[3] ? ' <span class="dot" aria-label="my pick">★</span>' : "") + "</button>"; }).join("") +
          (b.free ? '<input type="text" id="own-' + r[0] + '" placeholder="Or your own" aria-label="Your own name for ' + esc(r[1]) + '">' : "") + (r[4] ? '<span class="why">' + esc(r[4]) + "</span>" : "") + "</div></div>"; }).join("") + "</div></div>";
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

  /* ---------- state to screen ---------- */
  function screens() { document.querySelectorAll("[data-hud]").forEach(function (cv) { Scenes.screen(cv, { id: cv.dataset.hud, level: state.level / 100, minute: state.minute, seed: 5 }); }); }

  /* ---------- art: drawn once, when it comes near the screen ---------- */
  var COVER = []; BOARD.sections.forEach(function (s) { s.blocks.forEach(function (b) { if (b.tryNames) COVER = b.tryNames; }); });
  function draw(cv) { cv.dataset.done = 1; if (cv.dataset.draw === "cover") Art.cover(cv, cv.dataset.art, COVER[state.cover] || COVER[0]); else Art.look(cv, cv.dataset.art); }
  function covers(all) { document.querySelectorAll('[data-draw="cover"]').forEach(function (cv) { if (all || cv.dataset.done) draw(cv); }); }
  function watchArt() {
    var io = new IntersectionObserver(function (es) { es.forEach(function (e) { if (e.isIntersecting) { io.unobserve(e.target); draw(e.target); } }); }, { rootMargin: "600px" });
    document.querySelectorAll("[data-draw]").forEach(function (cv) { io.observe(cv); });
    if (document.fonts && document.fonts.load) document.fonts.load('40px "Bowlby One"').then(function () { covers(); }, function () {});
  }

  /* ---------- names ---------- */
  function eachNames(fn) { BOARD.sections.forEach(function (s) { s.blocks.forEach(function (b) { if (b.type === "names") fn(s, b); }); }); }
  var ROW = {}; eachNames(function (s, b) { b.rows.forEach(function (r) { ROW[r[0]] = r; }); });
  function chosen(id) { var own = (state.own[id] || "").trim(); return own || (state.names[id] !== undefined ? ROW[id][2][state.names[id]] : ""); }
  function word(id) { return "<b>" + esc((chosen(id) || ROW[id][2][ROW[id][3]])) + "</b>"; }
  function low(id) { return word(id).replace(/<b>(.)/, function (m, a) { return "<b>" + a.toLowerCase(); }); }
  function sample() {
    var w = low, tiers = (chosen("WD20") || ROW.WD20[2][0]).split(","), t = function (i) { return "<b>" + esc((tiers[i] || tiers[tiers.length - 1]).trim()) + "</b>"; };
    $("sample").innerHTML = "<p>You have ten " + w("WD10") + "s for your " + w("WD9") + ". Three go on " + w("WD15") + ", two on " + w("WD6") + ", one on a " + w("WD7") + " and one on a " + w("WD8") + ". Your " + w("WD14") + " is low when the first " + w("WD18") + " opens, full of " + w("WD12") + ". Later you find a " + t(1) + " " + w("WD3") + " and a new " + w("WD1") + " for your " + w("WD2") + ". With a little " + w("WD13") + ", the next " + w("WD4") + " comes with its second " + w("WD5") + ". In act 3 you take it all to " + word("WD17") + " for the " + w("WD16") + ".</p>";
  }

  /* ---------- level-up demo ---------- */
  var U = BOARD.levelup, TUNE = [], lv;
  BOARD.sections.forEach(function (s) { s.blocks.forEach(function (b) { if (b.id === "tuning") TUNE = b.items; }); });
  function odds() { var L = state.luck + lv.luck + lv.streak * 4, c = U.odds.Common, r = U.odds.Rare * (1 + L / 100), g = U.odds.Legendary * (1 + L / 40), s = c + r + g; return { L: L, Common: c / s, Rare: r / s, Legendary: g / s }; }
  function newRun() { lv = { n: 1, luck: 0, streak: 0, masks: [], got: [], cards: [], more: false }; deal(); }
  function deal() {
    var o = odds(), used = {}, out = [], n = lv.more ? 5 : 3; lv.more = false;
    while (out.length < n) {
      var left = U.masks.filter(function (m) { return lv.masks.indexOf(m[0]) < 0 && !used[m[0]]; });
      if (lv.masks.length < state.slots && left.length && Math.random() < U.maskChance) { var m = left[Math.floor(Math.random() * left.length)]; used[m[0]] = 1; out.push({ t: "Mask", name: m[0], text: m[1] }); continue; }
      var x = Math.random(), tier = x < o.Legendary ? "Legendary" : x < o.Legendary + o.Rare ? "Rare" : "Common", i = TUNE[Math.floor(Math.random() * TUNE.length)];
      if (used[i.id]) continue; used[i.id] = 1; out.push({ t: tier, id: i.id, name: i.name, text: i.f[["Common", "Rare", "Legendary"].indexOf(tier)] });
    }
    lv.cards = out; drawLv(true);
  }
  function take(k) {
    var c = lv.cards[k]; if (!c) return;
    lv.streak = lv.cards.some(function (x) { return x.t !== "Common"; }) ? 0 : lv.streak + 1;
    if (c.t === "Mask") lv.masks.push(c.name);
    if (c.id === "TN15") { lv.luck += { Common: 5, Rare: 9, Legendary: 15 }[c.t]; if (c.t === "Legendary") lv.more = true; }
    lv.got.push(c); lv.n++; if (lv.n > U.total) { lv.cards = []; drawLv(); } else deal();
  }
  function drawLv(pop) {
    var o = odds(), pc = function (v) { return Math.round(v * 100) + "%"; };
    $("lvn").textContent = lv.n > U.total ? "The King is here" : "Level " + lv.n + " of " + U.total;
    $("lv-luckv").textContent = state.luck; $("lv-slotsv").textContent = state.slots;
    $("lvodds").textContent = "Each card right now: " + pc(o.Common) + " common, " + pc(o.Rare) + " rare, " + pc(o.Legendary) + " legendary. Total luck " + o.L + (lv.streak ? ", including " + lv.streak * 4 + " from bad streak protection" : "") + ".";
    var has = {}; lv.got.forEach(function (g) { has[g.name] = (has[g.name] || 0) + 1; });
    $("lvcards").innerHTML = lv.cards.length ? lv.cards.map(function (c, i) { return '<button type="button" class="card' + (pop ? " pop" : "") + '" data-card="' + i + '" data-t="' + c.t + '"><span class="tier" data-t="' + c.t + '">' + c.t + "</span><b>" + esc(c.name) + "</b><span>" + esc(c.text) + '</span><span class="old">' + (has[c.name] ? "You have " + has[c.name] : "") + "</span></button>"; }).join("") : "<p>That's a full run: " + lv.got.filter(function (g) { return g.t === "Legendary"; }).length + " legendary, " + lv.got.filter(function (g) { return g.t === "Rare"; }).length + " rare and " + lv.masks.length + " masks. Start a new one with different luck and compare.</p>";
    $("lvgot").innerHTML = lv.got.map(function (g) { return '<span data-t="' + g.t + '">' + esc(g.name) + "</span>"; }).join("");
  }

  function sync() {
    document.querySelectorAll("[data-set]").forEach(function (b) { b.setAttribute("aria-pressed", state.v[b.dataset.id] === b.dataset.set); });
    document.querySelectorAll("[data-row]").forEach(function (r) { r.dataset.v = state.v[r.dataset.row] || ""; });
    document.querySelectorAll("[data-group]").forEach(function (b) { b.setAttribute("aria-pressed", state.c[b.dataset.group] === b.dataset.opt); });
    eachList(function (s, b) {
      if (!b.limit) return; var n = b.items.filter(function (i) { return state.v[i.id] === "keep"; }).length, el = $("count-" + b.id);
      el.textContent = "Keeping " + n + " of " + b.limit + (n > b.limit ? ", cut " + (n - b.limit) + " more" : ""); el.dataset.state = n > b.limit ? "over" : n === b.limit ? "ok" : "";
    });
    document.querySelectorAll("[data-name]").forEach(function (b) { b.setAttribute("aria-pressed", !(state.own[b.dataset.name] || "").trim() && state.names[b.dataset.name] === +b.dataset.i); });
    document.querySelectorAll("[data-cover]").forEach(function (b) { b.setAttribute("aria-pressed", +b.dataset.cover === state.cover); });
    sample();
    $("out").value = report();
    var t = totals(); $("prog").textContent = t.done + " of " + t.all + " decided";
  }
  function fields() {
    document.querySelectorAll('textarea[id^="note-"]').forEach(function (t) { t.value = state.n[t.id.slice(5)] || ""; });
    document.querySelectorAll('input[id^="own-"]').forEach(function (t) { t.value = state.own[t.id.slice(4)] || ""; });
    $("d-level").value = state.level; $("d-minute").value = state.minute; $("lv-luck").value = state.luck; $("lv-slots").value = state.slots;
  }
  function eachList(fn) { BOARD.sections.forEach(function (s) { s.blocks.forEach(function (b) { if (b.type === "list") fn(s, b); }); }); }
  function eachChoice(fn) { BOARD.sections.forEach(function (s) { s.blocks.forEach(function (b) { if (b.type === "choice") fn(s, b); }); }); }
  function totals() {
    var all = 0, done = 0;
    eachList(function (s, b) { b.items.forEach(function (i) { all++; if (state.v[i.id]) done++; }); });
    eachChoice(function (s, b) { all++; if (state.c[b.id]) done++; });
    eachNames(function (s, b) { b.rows.forEach(function (r) { all++; if (chosen(r[0])) done++; }); }); return { all: all, done: done };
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
        if (b.type === "names") {
          var got = b.rows.filter(function (r) { return chosen(r[0]); }); if (!got.length) return;
          if (b.free) { L.push(b.title); got.forEach(function (r) { L.push("- " + r[0] + " " + r[1] + ": " + chosen(r[0]) + ((state.own[r[0]] || "").trim() ? " (my own)" : "")); }); }
          else { var nw = got.filter(function (r) { return state.names[r[0]] === 0; }), od = got.filter(function (r) { return state.names[r[0]] === 1; }); L.push(b.title); if (nw.length) L.push("- New name: " + nw.map(function (r) { return r[0] + " " + r[2][0]; }).join(", ")); if (od.length) L.push("- Keep the old name: " + od.map(function (r) { return r[0] + " " + r[2][1]; }).join(", ")); }
          return;
        }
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
    return o.join("\n").trim() + "\n";
  }

  function save() { try { localStorage.setItem(KEY, JSON.stringify(state)); } catch (e) {} if (window.claude && claude.hot && claude.hot.snapshot) claude.hot.snapshot(function () { return state; }); }
  function changed() { sync(); save(); }

  /* ---------- input ---------- */
  document.addEventListener("click", function (e) {
    var b = e.target.closest("button"); if (!b) return; var d = b.dataset;
    if (d.set) { if (state.v[d.id] === d.set) delete state.v[d.id]; else state.v[d.id] = d.set; changed(); }
    else if (d.group) { if (state.c[d.group] === d.opt) delete state.c[d.group]; else state.c[d.group] = d.opt; changed(); }
    else if (d.name) { delete state.own[d.name]; var f = $("own-" + d.name); if (f) f.value = ""; if (state.names[d.name] === +d.i) delete state.names[d.name]; else state.names[d.name] = +d.i; changed(); }
    else if (d.fill) { eachNames(function (s, x) { if (x.id === d.fill) x.rows.forEach(function (r) { if (!chosen(r[0])) state.names[r[0]] = r[3]; }); }); changed(); }
    else if (d.cover) { state.cover = +d.cover; covers(true); changed(); }
    else if (d.card) take(+d.card);
  });
  $("lv-reset").addEventListener("click", newRun);
  document.addEventListener("input", function (e) {
    var t = e.target;
    if (t.id === "d-level" || t.id === "d-minute") { state[t.id.slice(2)] = +t.value; screens(); save(); return; }
    if (t.id === "lv-luck") { state.luck = +t.value; drawLv(); save(); return; }
    if (t.id === "lv-slots") { state.slots = +t.value; drawLv(); save(); return; }
    if (/^own-/.test(t.id)) state.own[t.id.slice(4)] = t.value; else if (/^note-/.test(t.id)) state.n[t.id.slice(5)] = t.value; else return; changed();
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
    armed = 0; this.textContent = "Clear everything"; state = blank(); fields(); changed(); screens(); covers(); newRun(); $("done").textContent = "Cleared.";
  });

  /* ---------- start ---------- */
  function start(kept) {
    var saved = kept && kept.v ? kept : null;
    if (!saved) try { saved = JSON.parse(localStorage.getItem(KEY)); } catch (e) {}
    if (saved) state = Object.assign(blank(), saved);
    newRun(); fields(); sync(); screens(); watchArt();
    var hero = $("hero"), n = 4;
    Scenes.screen(hero, { id: "CB1", level: .8, minute: 14, seed: n });
    // The hero is the one thing that moves by itself: the candle burns down, then a kill fills it.
    if (!matchMedia("(prefers-reduced-motion: reduce)").matches) {
      var seen = true, level = .8; new IntersectionObserver(function (e) { seen = e[0].isIntersecting; }).observe(hero);
      setInterval(function () { if (!seen || document.hidden) return; n++; level -= .011; if (level < .06) level = 1; Scenes.screen(hero, { id: "CB1", level: level, minute: 14, seed: n }); }, 125);
    }
  }
  var hot = window.claude && claude.hot;
  if (hot && hot.ready) hot.ready(start); else start(hot && hot.data);
})();
