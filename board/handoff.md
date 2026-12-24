# To go on in a new thread

Read `CLAUDE.md` first, then this, `todo.md` and `relics.html`. Nothing is half finished or uncommitted.

**Where it stands (23 December 2026):** João answered the page "Relics, second attacks and long nights" and said **start building**. The order is in `todo.md`, section 5. Steps 1 (small screens, weather), 2 (items, relics, second attacks), 3 (the candle) and 4 (the revolver) are built and wait to be played. Step 5, nights at their full length, is next.

## Where things are

- `board/said.md`: every message from João, word for word. It wins over everything else. Add each new message there first.
- `board/agreed.md`: the full text of everything agreed on the boards, and what changed later.
- `DESIGN.md`: only what João decided. Proposals never go there. They go in `board/concepts/`, `board/data.js` or the chat.
- `board/todo.md`: everything asked for and not done. Keep it up to date.
- `board/handoff-parts.md`, `handoff-doors.md`, `handoff-rules.md`: what's open and good to know about hands and weapons, doors, and rules.
- `board/topics.md`: which messages talk about what. Start there when you look something up.
- `board/relics.html`: the last page, answered. When a report comes: picks into `board/looks/README.md`, decisions into `DESIGN.md`, wishes into `todo.md`.
- `board/fitting.html` and `board/looks.html`: the pages before that, already answered. `board/looks/` has the pictures of all three.
- `board/sketches/`: the new models of items on the relics page. `charms.py` makes them in Blender, `charms.js` is what comes out, `charm.js` draws them on the page. Not in the game.
- `board/speed.md`: the benchmark numbers.
- `docs/DATA.md`: how everything in `data/` works.
- `crates/sim`: the rules, without any picture. `frontends/raylib`: the game. `frontends/headless`: JSON for agents that play.

## How we work

- Commit and push to main freely. No Windows build every time: `scripts/build-win.sh`, only when asked.
- Pictures to check your own work: `scripts/pic.sh OUT.png --size 1920x1080 --run shotgun --room 3 --bag left`. `game --help` has all options. No windows and no sound on João's desktop.
- `--bag left,right` presses arrows, and `--bag 402/557,402/557` puts the mouse there, half a second for each step.
- Benchmark: `game --benchmark`, or the last line of Settings.
- `cargo test --release` before pushing.
- Agents that play the game: Sonnet 5.6 at medium effort, and not for long. Several agents at once are fine if the quality holds.
- Everything tunable lives in `data/`, so it can be changed and modded. Every new sentence will be translated to Portuguese.
- Versions João hasn't chosen between stay as options in the settings.

## Style

- Yellow like a candle helps you, red hurts you. Plain words. Dirty, but nothing jiggles or overlaps.
- Few things on screen, but never less than you need to decide.

The plan page: https://claude.ai/artifact/MfCBPgrMoA6zw7YVccijAp (made from `board/plan.html`; publish it again after changing the file, and keep the ids so João's marks survive).

Relics, second attacks and long nights, answered: https://claude.ai/artifact/1oURq8uimZPRCKMpSfmYuQ (made from `board/relics.html`, `board/sketches/charms.js`, `board/sketches/charm.js` and `board/looks/`, same rule about the ids).

The Fitting, answered: https://claude.ai/artifact/JXHkwNyxGPk76UNwHJepaS (made from `board/fitting.html` and `board/looks/`, same rule about the ids).

The looks page, answered: https://claude.ai/artifact/WopZMY6d3ENSfKXMhigVuk (made from `board/looks.html` and `board/looks/*.webp`, same rule about the ids).

- `--take part` opens the choice behind a door, `--weather storm` sets the weather, `--console 'line;'` runs a console line first, `--laid NAME` saves one thing alone without a background. All of them work with `scripts/pic.sh`.
- The revolver and everything on it is one file, `tools/models/revolver.py`. What moves on it is in `frontends/raylib/src/view/six.rs`, its rules in `crates/sim/src/revolver.rs`.
- New models of items: `tools/models/cuts.py`. Masks and parts: `tools/models/things.py`, their prints in `tools/models/art.py`. Signs over doors: `tools/models/houses.py`.
