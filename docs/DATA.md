# Data and mods

Everything that isn't code is a TOML file in `data/`. The place of a file is its name: `data/weapons/whip.toml` is `weapons.whip`.

| File | Holds |
|---|---|
| `movement.toml` | Speeds, gravity, timing windows |
| `weapons/*.toml` | One weapon each: an attack, a second attack, a magazine |
| `enemies/*.toml` | One enemy each |
| `maps/*.toml` | Boxes, ramps, props, enemies, named places and the course |
| `feel.toml` | The feel lab. Doesn't touch the rules |
| `look.toml`, `controls.toml` | The picture, and the buttons |

Misspelled names in the first four are errors that say which file and which word. If you save a mistake while playing, the game shows it and keeps the old numbers.

## A new weapon

Add a file. Attacks come in three shapes: `line` (whip, bullets, pellets), `cone` (a shove, a punch) and `grab`. Everything else is numbers: see `Attack` in `crates/sim/src/data.rs` for all of them. A weapon that needs a new *kind* of behaviour needs a new shape in `crates/sim/src/weapon.rs`.

Start with it using `--weapon ID`. The keys 1 and 2 only know the whip and the shotgun for now.

## A mod

A folder in `mods/` with the same layout. It only holds what it changes:

```toml
# mods/long_whip/weapons/whip.toml
[attack]
range = 12.0
sweet_from = 11.0
```

- Mods are laid on top in alphabetical order. A folder that starts with `_` is off.
- In maps, pieces with an `id` are changed by that id, and new ids are added.
- `mods/_example` is a small one to copy.
