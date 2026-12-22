// node build.mjs            -> regenerates ../IDEAS.md from data.js
// node build.mjs --single F -> also writes a single-file copy of the board to F
import { readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
const dir = new URL(".", import.meta.url), B = createRequire(import.meta.url)("./data.js"), o = [];
const star = i => (i.star ? " ★" : "") + (i.tier ? ` [${B.tiers[i.tier]}]` : "") + (i.tag ? ` (${i.tag})` : "");
o.push(`# Idea board, round ${B.round}`, "", "Generated from `board/data.js`. Edit that file, then run `node board/build.mjs`.", "",
  "Nothing here is decided. Agreed things are in [DESIGN.md](DESIGN.md). ★ marks my pick. Names and numbers are placeholders.", "");
const ch = Object.fromEntries(B.sections.flatMap(s => s.blocks.filter(x => x.type === "choice").map(x => [x.id, x.options.find(y => y.star)])));
const fill = t => t.replace(/\{(\w+)\}/g, (_, k) => B.pitch.words[k][ch[k].id]);
o.push("## Pitch", "", "With my picks where something is still open.", "", `**${ch.FN.name}.** ${ch.TA.name}`, "", ...B.pitch.paras.flatMap(p => [fill(p), ""]), ...B.pitch.points.map(p => `- **${p[0]}:** ${fill(p[1])}`), "", `Short: ${B.pitch.short}`, "");
for (const s of B.sections) {
  o.push(`## ${s.nav}`, "", s.intro, "");
  for (const b of s.blocks) {
    if (b.type === "choice") { o.push(`### ${b.title} (pick one)`, ""); if (b.q && !b.visual) o.push(b.q, ""); b.options.forEach(x => o.push(`- **${x.id} ${x.name}**${star(x)}: ${x.text}`)); o.push(""); }
    if (b.type === "ash" || b.type === "mixer") o.push(`### ${b.title}`, "", "Interactive, only on the board.", "");
    if (b.type === "worlds") b.items.forEach(w => { o.push(`### ${w.id} ${w.name}${star(w)}`, "", w.pitch, ""); w.facts.forEach(f => o.push(`- **${f[0]}:** ${f[1]}`)); o.push(`- **Materials:** ${w.materials.map(m => m[0]).join(", ")}`, `- **Look at:** ${w.refs.join("; ")}`, `- **Sounds like:** ${w.sound}`, ""); });
    if (b.type === "sliders") { o.push(`### ${b.title}`, ""); b.items.forEach(x => o.push(`- **${x.id} ${x.name}:** ${x.left} to ${x.right}`)); o.push(""); }
    if (b.type === "bench") { o.push("### Shotgun parts on the bench", ""); o.pop(); o.pop(); o.push("### Magazine pairings", "", "| Shape + load | Name | Effect |", "|---|---|---|"); for (const [k, v] of Object.entries(B.bench.react)) o.push(`| ${k.replace("+", " + ")} | ${v[0]} | ${v[1]} |`); o.push(""); }
    if (b.type === "names") { o.push(`### ${b.title}`, "", `| ID | What | ${b.heads.join(" | ")} | My pick |`, `|---|---|${"---|".repeat(b.heads.length)}---|`); b.rows.forEach(r => o.push(`| ${r[0]} | ${r[1]} | ${r[2].join(" | ")} | ${r[2][r[3]]} |`)); o.push(""); }
    if (b.type === "table") { o.push(`### ${b.title}`, ""); if (b.intro) o.push(b.intro, ""); o.push(`| ${b.cols.join(" | ")} |`, `|${"---|".repeat(b.cols.length)}`, ...b.rows.map(r => `| ${r.join(" | ")} |`), ""); }
    if (b.type === "loadouts") o.push(`### ${b.title}`, "", b.intro, ""), b.items.forEach(k => o.push(`- **${k.name}** (${k.note.toLowerCase()}): ${k.rows.map(r => `${r[0]} (${r[1]})`).join(", ")}`)), o.push("");
    if (b.type === "list") {
      o.push(`### ${b.title}${b.limit ? ` (keep ${b.limit})` : ""}`, ""); if (b.intro) o.push(b.intro, "");
      if (b.layout === "table") { o.push(`| ID | Name | ${b.cols.join(" | ")} |`, `|---|---|${"---|".repeat(b.cols.length)}`); b.items.forEach(i => o.push(`| ${i.id} | **${i.name}**${star(i)} | ${i.f.join(" | ")} |`)); }
      else b.items.forEach(i => o.push(b.layout === "tomes" ? `- **${i.id} ${i.name}.** Levels by: ${i.by.toLowerCase()}. ${i.base} Inscriptions: ${i.ins.join("; ")}.` : b.layout === "weapons" ? `- **${i.id} ${i.name}**${star(i)} (${i.link.toLowerCase()}): ${i.parts}` : `- **${i.id} ${i.name}**${i.cost ? ` (${i.cost})` : ""}${star(i)}: ${i.text}`));
      o.push("");
    }
  }
}
writeFileSync(new URL("../IDEAS.md", dir), o.join("\n").trim() + "\n");
const k = process.argv.indexOf("--single");
if (k > 0) writeFileSync(process.argv[k + 1], readFileSync(new URL("index.html", dir), "utf8").replace(/<script src="(\w+\.js)"><\/script>/g, (_, f) => `<script>\n${readFileSync(new URL(f, dir), "utf8")}\n</script>`));
