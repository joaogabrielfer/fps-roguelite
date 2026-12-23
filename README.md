# FPS roguelite

The design is in [DESIGN.md](DESIGN.md). So far there's a grey room to practise moving, and a run: two acts of four rooms with a cane field between them, three enemies, a candle that kills keep burning, level-up cards, doors that say what they give, weapon parts, masks that grow, and a stall that takes gold teeth.

## Play

```sh
cargo run --release -p game
```

It needs Rust, `cmake`, `clang` and a C compiler. On Arch: `sudo pacman -S --needed base-devel cmake clang rustup`.

It opens on a menu: pick a run with the whip or the shotgun, or the grey room. The controls are on screen for the first seconds, and in the menu (Esc). In the menu, **Feel** has versions of each camera, weapon and hit effect, and **Picture** has versions of the look: texture size, dirt, colours, screens and fonts. Mark the ones you like and press **Copy report**.

**Tab** (View on a controller) shows what you carry in a run: you on a small stage, with your masks, parts and level-ups. It works while you choose a card too.

**Photo mode** is P, or the camera in the menu. It goes back through the last minute, and you fly a camera through it: slow motion, a path for the camera, your own character in the picture. F films it to `save/` as a smooth 60 fps video with sound, if `ffmpeg` is installed.

**How fast it runs** is measured by the benchmark: Settings, last line. It takes 50 seconds, says where it's below 150 fps and what each effect costs, copies all of that and keeps it in `save/benchmark.txt`. From a terminal: `game --benchmark`.

To change numbers, edit any file in `data/` while the game runs. Start with `data/run.toml` and `data/movement.toml`.

## Windows

The game is built for Windows from Linux or WSL:

```sh
scripts/build-win.sh --install            # the first time, on Arch: also installs what's missing
scripts/build-win.sh                      # makes dist/windows
scripts/build-win.sh /mnt/c/Games/fps     # or puts it in a Windows folder
```

Double click `game.exe`. It needs Windows 10 or newer and nothing else. The folder keeps its `save/` and your mods when you build again, but `data/` is replaced, so change numbers here in the repo or in a mod.

In WSL, clone the repo inside Linux (`~`) rather than under `/mnt/c`. Both work, but the first is much faster.

## How it is built

| Folder | What it is |
|---|---|
| `crates/sim` | All the rules. No graphics, sound or windows. Fixed 120 steps a second |
| `frontends/raylib` | The game you see. Draws the rules and reads your hands |
| `frontends/headless` | The same game as JSON, many at once, as fast as the computer allows. See [docs/HEADLESS.md](docs/HEADLESS.md) |
| `data` | Every number, weapon, enemy, map and effect. See [docs/DATA.md](docs/DATA.md) |
| `mods` | Folders laid over `data` |
| `scripts` | Building for Windows |
| `tools/models` | Makes the models, the woodcuts and the cards, in Blender. Only needed to change them |
| `tools/sounds` | Mixes the sounds out of free recordings. Only needed to change them |
| `playtests` | Plans the headless frontend plays and checks |
| `board` | The idea board |

A frontend only creates a `Sim`, calls `step(input, commands)` and reads the state and events. The same inputs always give the same game, so a recording from one frontend plays in the other.

## Check

```sh
cargo test                                                    # the rules
cargo build --profile playtest -p headless
target/playtest/headless plan playtests/*.json                # scripted play
target/playtest/headless fuzz --games 1000 --seconds 60       # thousands of bad players
target/playtest/headless runs --games 120                     # a bot plays whole runs
```

To look at one thing without playing up to it:

```sh
cargo run --release -p game -- --run whip --wax 0.25 --shot 3:low.png                   # the candle at a quarter
cargo run --release -p game -- --run whip --cards damage:2,luck:0 --shot 3:cards.png    # these cards. 2 is Royal
cargo run --release -p game -- --run whip --room 7 --give mask/eel --shot 3:eel.png     # the seventh place, with a mask on
cargo run --release -p game -- --run whip --tip --shot 3:tip.png                        # the first explanation
```
