# To go on in a new thread

Read this first, then `todo.md` and `looks.html`. Nothing is half finished or uncommitted.

## Where things are

- `DESIGN.md`: only what João decided. Proposals never go there. They go in `board/concepts/`, `board/data.js` or the chat.
- `board/todo.md`: everything asked for and not done. Keep it up to date.
- `board/handoff-parts.md`, `handoff-doors.md`, `handoff-rules.md`: what's open and good to know about hands and weapons, doors, and rules.
- `board/looks.html` and `board/looks/`: the page with the looks and the open questions, and its pictures. When João's LOOKS REPORT comes, write the picks into `board/looks/README.md`, the decisions into `DESIGN.md`, and then build.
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

The looks page: https://claude.ai/artifact/WopZMY6d3ENSfKXMhigVuk (made from `board/looks.html` and `board/looks/*.webp`, same rule about the ids).

- `--take part` opens the choice behind a door, `--weather storm` sets the weather, `--console 'line;'` runs a console line first, `--laid NAME` saves one thing alone without a background. All of them work with `scripts/pic.sh`.
- New models of items: `tools/models/things.py`, their prints in `tools/models/art.py`. Signs over doors: `tools/models/houses.py`.
