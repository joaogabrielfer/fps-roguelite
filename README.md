# FPS roguelite

The design is in [DESIGN.md](DESIGN.md). This is the first build: a grey room with movement, a whip and a shotgun.

## Play

```sh
cargo run --release -p game
```

It needs Rust, `cmake`, `clang` and a C compiler. On Arch: `sudo pacman -S --needed base-devel cmake clang rustup`.

The controls are on screen for the first seconds, and in the menu (Esc). In the menu's **Feel lab** you pick between versions of each camera, weapon and hit effect, mark them, and press **Copy report**.

To change numbers, edit any file in `data/` while the game runs. Start with `data/movement.toml`.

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
| `playtests` | Plans the headless frontend plays and checks |
| `board` | The idea board |

A frontend only creates a `Sim`, calls `step(input, commands)` and reads the state and events. The same inputs always give the same game, so a recording from one frontend plays in the other.

## Check

```sh
cargo test                                                    # the rules
cargo build --profile playtest -p headless
target/playtest/headless plan playtests/*.json                # scripted play
target/playtest/headless fuzz --games 1000 --seconds 60       # thousands of bad players
```
