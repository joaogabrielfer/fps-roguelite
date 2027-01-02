# To go on in a new thread

Read `CLAUDE.md` first, then this and `todo.md`. Main is clean, tested and built in João's folder.

**ON HOLD since 28 December 2026.** João: "lets put things on a hold for now. check to see with the subagents and start wrapping up". Start nothing until João says so. Messages up to 220 are sorted (220 is four notes on the gauntlets, only written down in `todo.md`, to do together with the gauntlets' branch). João may answer `board/sprint-4.html` ("SPRINT REPORT 4") at any time: put it into `said.md` as the next message first.

In the game: everything up to message 218, four parts on a weapon, and from message 219 the Ballast wave, the new Coffin Springs, the longer False Step and hold H to see yourself.

**Message 219 is half built, on branches nobody has merged.** Everything is committed on this computer (not pushed). Each branch has a file `docs/HOLD_*.md` with what is done, half done and missing, and most have `docs/MODELS_*.md` with the models it still needs. In the order I would merge them:

| Branch (`t3/...`) | State | Before it can go in |
|---|---|---|
| `small-bosses-their-real-models` | Rules and all models done, 355 tests pass. Pictures in `/storage/fps-pictures/small/` | The four fixes below, 8 bot nights, look at the pictures, show João |
| `critical-hits-and-level-ups` | The rule, the Cheat and all eight new level-ups work. Not read yet | All tests again, 16 bot nights per weapon (weapon damage was changed so criticals don't double it, and never measured), pictures, painted cards |
| `first-four-pieces-of-movement-gear` | Rules work, 16 own tests. Rules read, drawing not | Models, pictures, bots on every map for three of the four |
| `the-fitting-first-version` | Rules and page done. Not read yet | Click through it live, sounds, one stuck bot night to look at |
| `the-end-of-a-night` | Rules and new screen done. Not read yet | The small pictures are invisible on the dark ground, keys and second page never tried |
| `the-revolvers-sight-and-the-snuffer` | Works. Not read yet | It turned the revolver's Muzzle into the Sight and moved the old Muzzle parts there: compare with `board/sprint-3.html`. Upside Down lost all 16 bot nights (1 of 16 won without it) |
| `five-parts-for-the-whip-and-the-wrist` | Works. Not read yet | All tests again, bot nights, models |
| `five-parts-for-the-shotgun` | Works. Not read yet | Bot nights, also Trip Wire alone against each boss, look at it in motion, models |
| `the-gauntlets-next-parts` | All 13 parts. Not read yet | One stuck night with Encore (Three Terraces, seed 600), pictures, models |

- **Fixes for the small bosses** (found while reading `small.rs`): 1. `together()` lets only one hit per step through, so most pellets of a shotgun shot are lost on the split Triplets. Only a hit on *another* one of the three in the same step should be ignored. 2. The Godmother's children get `tough` twice, `s.most` already has it in. 3. The Gentleman's spin steers perfectly at you now. It used to turn slowly (`was + (want - was) * 3 * DT`). 4. `Event::Blocked` in `Sim::hurt` should only come from the ring of children, not from every hit that is stopped at the end of a round.
- **Flayed Kite, Bone Stilts, Pallbearers:** rules are in main, hidden with `waits = true` in `data/items.toml`. Their models are a task for an Opus helper, ready in `~/.cache/fps-gaunt/tasks/s3-models-gear.md`. It was started and stopped again, nothing was made (`t3/kite-stilts-and-grey-hands-real-models` is empty).
- On 28 December six of the nine had conflicts with main: crits, gear, Fitting and end of a night in `run.rs`, revolver in `candle.rs`, fists in `outside.rs`; gear also in `world.rs`, `items.toml`, `view.rs` and `cuts.py`. After each merge the others get more. One at a time.
- `t3/small-bosses-new-attacks-and-two-rounds` is already inside the models branch.

**Merging a branch:** read all its code, merge main into it, make its models (Opus or by hand, never borrowed ones), look at pictures, all tests, bots with each new thing, merge into `nights` (`~/.cache/fps-nights`), then `~/.cache/fps-gaunt/ship.sh MESSAGEFILE` (all tests, commit, push, build in João's folder). Tell João shortly and that the game has to be restarted.

**Tools:** the brief for helpers is `~/.cache/fps-gaunt/BRIEF.md`, tasks in `~/.cache/fps-gaunt/tasks/`. Heavy commands go through `~/.cache/fps-gaunt/heavy.sh`, with `FIRST=1` they get the next free place. My small scripts (pictures, cards, bots, all tests) are saved in `~/.cache/fps-gaunt/tools/`. They still have the old scratch folder in their paths.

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

Bloodshot (films written as code) runs on João's computer since 27 December: `~/.cache/fps-bloodshot`, how in its `GUIDE.md`. Always `. ~/.cache/fps-bloodshot/env.sh` first. Our pieces for it (clips with see-through backgrounds, all sounds as wav) are in `kit/`.

The second design round (acts, band, fair bosses, places on the fists, parts that feel new, what doesn't fit any more, menus). João answered it in message 190: https://claude.ai/artifact/KpUz6eDJs4yJSfFFizZwoW (made from `board/sprint-2.html` and `board/looks/sprint2/`, same rule about the ids).

The fourth design round (stronger perks and what to spend pins on, the five cards, more revolver parts, stylish animations, the Judges), waiting for João's report: https://claude.ai/artifact/18PynYCRfSDmngVGHN2Mk2 (made from `board/sprint-4.html`). The report begins with "SPRINT REPORT 4".

The third design round (the Fitting with a try-out, gear, the fists closed, more parts, critical hits, level-ups, the end of a night, new models), answered in message 219: https://claude.ai/artifact/WGszdTiDzkujA7f2s8UnMt (made from `board/sprint-3.html`, pictures in `board/looks/sprint3/`). The report begins with "SPRINT REPORT 3".

Helpers: code is written by DeepSeek V4.1 Flash (`delegate_task`, provider `opencode`, model `opencode-go/deepseek-v4.1-flash`, variant high, own worktree). Their tasks are in `~/.cache/fps-gaunt/tasks/ds-*.md`: judges, intros, small, gauntlets, six, masks, stilts, band. Read their code before merging. **Merged so far:** masks and items (their own models, prints and embroideries since message 195: `mask_lantern`/`mask_strongman` in `things.py`, `cuts.py`, `thread.py`. A mask without `data/models/fine_NAME.mask` falls back to the old black print, that is what João saw; a test now checks that every card has its own picture; decided by us, not João: the stitches of both masks, the ring from C hurts only with Lamp Oil or the Lantern, Church Key gives a cursed or guarded door's Royal level-up without the curse or the guard), intros (`crates/sim/src/intro.rs`, `frontends/raylib/src/intro.rs`), band (who plays when; the recordings for the solo and the calm versions are still missing: `band_NAME_solo.ogg`, and `[band.song.NAME.calm]`), the Stilt Walker and the wax (`crates/sim/src/stilt.rs`, `layer.rs`, `data/layers.toml`; rewritten while merging: whatever would throw or knock down somebody with `[fall]` makes them fall over like a tree, so nothing has to know about tripping; own model `body_8`…`leg_8` in `tools/models/bosses.py`, posed in `on_stilts` in `view.rs`; the wax is a tint, its crack is the old `snap` sound pitched down. A revolver bot once got stuck with a Big Mouth in the Three Terraces, seed 1202: look at it when the small bosses are merged), the Judges and three rounds (`crates/sim/src/boss.rs` `cap`/`freeing`, `boss/judges.rs`, `frontends/raylib/src/view/judges.rs`; own models `sign_still`, `sign_ground`, `sign_second`, `bad_mark`, `stand_leg_1`, `stand_leg_2` in `bosses.py`; sounds are old ones at another pitch). The Opus helper for the models is finished, everything is merged. The six parts with a new effect (28 December, rules partly rewritten while merging: `bell_hit`, `tail_step`, `hook`, `screw` in `weapon.rs`; `view/hooks.rs`, `tail.rs`, `glass.rs`). **Being finished by their helpers since the afternoon of 28 December, not merged:** `t3/gauntlet-parts-four-places-and-the-first` (four places, and Clap, One-Two, Too Many Hands, Handstand, Piston), `t3/small-bosses-new-attacks-and-two-rounds` (work in progress). Before each merge: read the code, look at pictures, make real models for what is borrowed, all tests, bots.

Not given to anybody yet, because it is design or sound: calm versions of the songs, the song for the Slopes, the solo, how the Long Stairs look, more realistic punches, models and cards for two masks and three items, the Entrudo's and the King's new attacks (code, after the Judges).

The design round for this sprint (the Judges, gauntlet parts, small bosses, the music boss, open questions). João answered it in message 184: https://claude.ai/artifact/Chqy6LqKVSCDLtLughoDFQ (made from `board/sprint.html` and `board/looks/sprint/`, published with the same paths. Same rule about the ids).

The teaser's second design round, answered: https://claude.ai/artifact/JspDyCEWG4zwL8dPTf5LzV (made from `board/teaser-2.html` and its pictures, sounds and clip in `board/looks/teaser/`, published with the same paths. Same rule about the ids).

The teaser screenplay, answered: https://claude.ai/artifact/2zQws5WbGnkyheGdbprFcA (made from `board/teaser.html` and `board/looks/teaser/`, published with the same paths. Its pictures come from `tools/teaser/storyboard.py` and `storyboard_turn.py`. Same rule about the ids).

The weapon parts, answered: https://claude.ai/artifact/5ujYwTJZ7wizkDGkc3Um7D (made from `board/parts.html`. `python board/sketches/pics.py FOLDER` packs its pictures into three scripts, publish those next to it as `index.html`. Same rule about the ids).

The plan page: https://claude.ai/artifact/MfCBPgrMoA6zw7YVccijAp (made from `board/plan.html`; publish it again after changing the file, and keep the ids so João's marks survive).

Relics, second attacks and long nights, answered: https://claude.ai/artifact/1oURq8uimZPRCKMpSfmYuQ (made from `board/relics.html`, `board/sketches/charms.js`, `board/sketches/charm.js` and `board/looks/`, same rule about the ids).

The Fitting, answered: https://claude.ai/artifact/JXHkwNyxGPk76UNwHJepaS (made from `board/fitting.html` and `board/looks/`, same rule about the ids).

The looks page, answered: https://claude.ai/artifact/WopZMY6d3ENSfKXMhigVuk (made from `board/looks.html` and `board/looks/*.webp`, same rule about the ids).

- `--take part` opens the choice behind a door, `--weather storm` sets the weather, `--console 'line;'` runs a console line first, `--laid NAME` saves one thing alone without a background. All of them work with `scripts/pic.sh`.
- The revolver and everything on it is one file, `tools/models/revolver.py`. What moves on it is in `frontends/raylib/src/view/six.rs`, its rules in `crates/sim/src/revolver.rs`.
- New models of items: `tools/models/cuts.py`. Masks and parts: `tools/models/things.py`, their prints in `tools/models/art.py`. Signs over doors: `tools/models/houses.py`.
- **Nights:** the clock, the acts and the ash are in `crates/sim/src/night.rs` and `run.rs`, bosses in `crates/sim/src/boss/`, small bosses in `small.rs`, the ball, Ballast and the Penitent in `heavy.rs`, floats in `rails.rs`. On the screen: `menu/tonight.rs` (choosing a night), `hud/night.rs` (the clock line and the health of bosses), `view/movers.rs` (everything that moves on a map). What you have won: `nights.rs`, kept in `save/nights.json`.
- **Models of bosses:** `tools/models/bosses.py`. **Maps:** `tools/maps/make.py`.
- **More for pictures:** `--menu tonight`, `--visit MAP`, `--meet DIST`, `--from X,Y,Z,YAW,PITCH`, `--clock MINUTES`, `--long 2 --with fuller`, `--first 'console;lines'`, `--act attack:0.3`, `--cards item/ID,part/ID,mask/ID`.
- **How strong a build is:** `target/release/headless runs --games 24 --weapon whip --skill human` lets a bot play whole nights. `--skill perfect` is the upper end. `headless fuzz` looks for people stuck in walls.
- **Recordings:** the game keeps João's runs in `save/recordings/`, bots with `runs --keep DIR`. `headless rows` makes tables for training out of them. After a change to the rules old ones only play back with their own commit. See docs/HEADLESS.md. No small player is trained yet, João only said yes to better headless and collecting data (message 130).
- **Baking models needs Blender,** `~/.local/opt/blender-5.2.6-linux-x64/blender` here. After changing a part: `build.py -- NAME`, then `fine.py -- NAME cpu`. More than 65,000 points in one thing isn't saved, and it only says "too many points". `thread.py` (stitches) needs scipy.
- **The menu** is the workshop: words in `menu/words.rs`, the room in `view/den.rs` and `models/den.rs`, cameras in `data/workshop.toml`. `--menu home|more|tonight|settings --row N` takes a picture of it
- **Music:** `tools/sounds/music.py` writes the band from notes, `SONG=stomp` and `SONG=chase` are the two in the game (`songs` in `data/sound.toml`), without it you get the first one. `tools/sounds/examples.py` makes clips for João to hear, `ONLY=10` is the whole fast song (2:18), `ONLY=12` the whole heavy one (2:22). `tools/sounds/even.py` says how loud each part of it is. `tools/sounds/keys.py` makes what kills play of the song and the warnings of the enemies, `Ideas` in `sound.rs` are the switches for them, and `sound/show.rs` plays each one when it's turned on in the menu. It reads the layers saved with `STEMS=~/.cache/fps-songs/stems`. The recordings come from `tools/sounds/fetch.sh`.
- **On the slow hard drive:** since 26 December 2026 the instrument samples and recordings, the songs' stems and old work pictures are in `/storage/fps-roguelite/`. In `~/.cache` there are links to them (`fps-songs`, `fps-doors`, `fps-playtest-7`, and `lib`, `rec`, `stems`, `out`, `broken` in `fps-sound-work`). If they look empty, the drive isn't mounted. Copy what you need often to the fast disk first. Since 2 January 2027 all of `fps-learn`, `fps-teaser`, `fps-bloodshot`, `bloodshot-look` and `fps-sound-work` are there too, with links in `~/.cache`. They work as before but start slower: PyTorch takes about 40 s the first time, a Bloodshot build about 50 s instead of 20. `~/.cache/blood` has to stay on the fast disk, because Blood refuses a link there
