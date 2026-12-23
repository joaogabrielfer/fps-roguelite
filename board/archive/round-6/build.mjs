// node build.mjs            -> regenerates ../IDEAS.md from data.js
// node build.mjs --single F -> also writes a single-file copy of the board to F
import { readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
const dir = new URL(".", import.meta.url), B = createRequire(import.meta.url)("./data.js"), o = [];
const star = i => (i.star ? " ★" : "") + (i.tier ? ` [${B.tiers[i.tier]}]` : "") + (i.tag ? ` (${i.tag})` : "");
o.push(`# Idea board, round ${B.round}`, "", "Generated from `board/data.js`. Edit that file, then run `node board/build.mjs`.", "",
  "Nothing here is decided. Agreed things are in [DESIGN.md](DESIGN.md). ★ marks my pick. Names and numbers are placeholders.", "");
for (const s of B.sections) {
  o.push(`## ${s.nav}`, "", s.intro, "");
  for (const b of s.blocks) {
    if (b.type === "choice") { o.push(`### ${b.title} (pick one)`, ""); if (b.q && !b.visual) o.push(b.q, ""); b.options.forEach(x => o.push(`- **${x.id} ${x.name}**${star(x)}: ${x.text}`)); o.push(""); }
    if (b.type === "run") o.push(`### ${b.title}`, "", "Interactive, only on the board.", "");
    if (b.type === "bosses") { o.push(`### ${b.title}`, ""); b.items.forEach(i => o.push(`#### ${i.id} ${i.name}${star(i)}, was ${i.was}`, "", i.who, "", `- **Changes the rules:** ${i.rule}`, `- **The fight:** ${i.fight}`, `- **If you move well:** ${i.mover}`, `- **Leaves you:** ${i.drop}`, "")); }
    if (b.type === "rooms") { o.push(`### ${b.title}`, "", "The plans are on the board.", ""); b.items.forEach(i => o.push(`- **${i.id} ${i.name}**${star(i)} (${i.act}): ${i.text}`)); o.push(""); }
    if (b.type === "table") { o.push(`### ${b.title}`, ""); if (b.intro) o.push(b.intro, ""); o.push(`| ${b.cols.join(" | ")} |`, `|${"---|".repeat(b.cols.length)}`, ...b.rows.map(r => `| ${r.join(" | ")} |`), ""); }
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
