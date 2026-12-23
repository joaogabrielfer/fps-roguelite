# Data and mods

Every number is in a TOML file in `data/`. Models, fonts and pictures are there too. The place of a file is its name: `data/weapons/whip.toml` is `weapons.whip`.

| File | Holds |
|---|---|
| `movement.toml` | Speeds, gravity, timing windows |
| `weapons/*.toml` | One weapon each: an attack, a second attack, a magazine |
| `enemies/*.toml` | One enemy each |
| `maps/*.toml` | Boxes, ramps, props, enemies, named places, and either a course or a `[room]` |
| `run.toml` | A run: which rooms, the candle, health, the Neighbour, level-ups and every card |
| `feel.toml` | The feel lab. Doesn't touch the rules |
| `picture.toml` | The picture lab: texture size, dirt, colours, screens, fonts. Doesn't touch the rules |
| `look.toml`, `controls.toml` | Surfaces, sky and light, and the buttons |
| `models/*.obj` | People, weapons and the Neighbour |
| `fonts/*.ttf` | Letters, each with its licence |
| `art/*.png` | Woodcuts and paper for menus, cards and end screens |

Misspelled names in the first five are errors that say which file and which word. If you save a mistake while playing, the game shows it and keeps the old numbers.

## A new weapon

Add a file. Attacks come in three shapes: `line` (whip, bullets, pellets), `cone` (a shove, a punch) and `grab`. Everything else is numbers: see `Attack` in `crates/sim/src/data.rs` for all of them. A weapon that needs a new *kind* of behaviour needs a new shape in `crates/sim/src/weapon.rs`.

Start with it using `--weapon ID`. The keys 1 and 2 only know the whip and the shotgun for now.

## A new enemy

Add a file with a body (health, size, weight, speed) and an `[attack]`. There are three kinds so far:

| kind | What it does | Its own numbers |
|---|---|---|
| `claw` | Hits what's right in front | `reach` |
| `rush` | Runs in a straight line and hits anyone in it, other enemies too | `speed`, `time`, and `row` on the enemy: how many come side by side |
| `spit` | Throws a slow ball in a curve | `speed`, `burst`, `swallow`, `swallow_damage` |

All have `range`, `windup` (the warning, at least 0.5), `rest` and `damage`. How many attack at once is in `run.toml`. `model` picks a look that exists in `frontends/raylib/src/models.rs`.

## The picture

`picture.toml` and `feel.toml` work the same way. Each `[effect]` has a name, a sentence and versions, and `pick` is the one it starts with. Add a version and it shows up in the menu. `whole` sets many effects at once.

- **Fonts:** put a `.ttf` in `data/fonts` and add a version to `[letters.options]` with its file name as `title` or `text`. Pixel fonts also need `text_step` or `title_step`, their own size in dots, so they only grow in whole steps and stay sharp.
- **Surfaces:** `paint` in `look.toml` is plain, slabs, cobble, plaster, tiles, stripes, cloth, wood, metal, mask or glow.

## Models and woodcuts

Both are made by scripts in Blender (5.2 was used), so there are no `.blend` files:

```sh
blender -b --python tools/models/build.py              # all models, about half a minute
blender -b --python tools/models/build.py -- whip      # only one
blender -b --python tools/models/art.py                # all woodcuts, about two minutes
cargo run --release -p game -- --model whip --shot 30:whip.png    # a picture of one, turned 30 degrees
```

A model can also come from anywhere else. It has to be an `.obj` saved with normals and one group of faces per material, and the material names are the list in `material()` in `frontends/raylib/src/models.rs`. The colours come from there, so one body can wear four sets of colours. After `x y z`, a point may have three more numbers that say how open it is: 1 in the open, 0 deep in a fold, where dirt collects.

In a woodcut, grey is how much ink there is and transparent is outside the shape. The paper colour comes from the game.

## A new room

A map with a `[room]`. Copy `maps/bandstand.toml`.

- `door` is where enemies come out, `exit` is where you leave, and each `[[room.wave]]` comes when `when` or fewer are left.
- Keep to the four heights: 1.4, 2.8, 6.4 and 10.4 m.
- `bounce` on a box throws you up at that speed, like an awning.
- A box or ramp's `look` is a name from `look.toml`: a colour, a `paint` for the surface and a `trim` for the top edge.
- Props with light, such as `lamp`, are worked into the room when it loads. `row` is a row of house fronts and `sheets` is a clothes line.
- Add the name to `rooms` in `run.toml`. Then run `headless fuzz --map bandstand` and `headless runs`: they fail if somebody gets stuck in a wall.

## A mod

A folder in `mods/` with the same layout. It only holds what it changes:

```toml
# mods/long_whip/weapons/whip.toml
[attack]
range = 12.0
sweet_from = 11.0
```

- `models/`, `fonts/` and `art/` in a mod replace files with the same name.
- Mods are laid on top in alphabetical order. A folder that starts with `_` is off.
- In maps, pieces with an `id` are changed by that id, and new ids are added.
- `mods/_example` is a small one to copy.
