# Data and mods

Every number is in a TOML file in `data/`. Models, fonts and pictures are there too. The place of a file is its name: `data/weapons/whip.toml` is `weapons.whip`.

| File | Holds |
|---|---|
| `movement.toml` | Speeds, gravity, timing windows |
| `weapons/*.toml` | One weapon each: an attack, a second attack, a magazine |
| `enemies/*.toml` | One enemy each |
| `maps/*.toml` | Boxes, ramps, props, enemies, named places, and either a course or a `[room]` |
| `run.toml` | A run: the acts and their rooms, doors, teeth, prices, the candle, health, the Neighbour, level-ups and every card |
| `night.toml` | How long a night is, the handicaps, the ready-made nights, small bosses in normal rooms, and what comes after the King |
| `masks.toml` | Every mask, how it grows, and its three stitches |
| `parts/*.toml` | The parts of one weapon each |
| `items.toml` | Items, relics and what is one of a kind |
| `feel.toml` | The feel lab. Doesn't touch the rules |
| `outside.toml` | Where the camera goes when an attack is seen from outside. Doesn't touch the rules |
| `picture.toml` | The picture lab: texture size, dirt, colours, screens, fonts. Doesn't touch the rules |
| `sound.toml` | How loud each sound is, how it changes, and what the band plays when |
| `look.toml`, `controls.toml` | Surfaces, sky and light, level-up cards, and the buttons |
| `models/*.obj` | People, weapons and the Neighbour |
| `fonts/*.ttf` | Letters, each with its licence |
| `sounds/*.ogg` | Every sound. `CREDITS.txt` says where they come from |
| `art/*.png` | Woodcuts and paper for menus, cards and end screens |

Misspelled names in the first eight are errors that say which file and which word. If you save a mistake while playing, the game shows it and keeps the old numbers.

## A new weapon

Add a file. Attacks come in three shapes: `line` (whip, bullets, pellets), `cone` (a shove, a punch) and `grab`. Everything else is numbers: see `Attack` in `crates/sim/src/data.rs` for all of them. A weapon that needs a new *kind* of behaviour needs a new shape in `crates/sim/src/weapon.rs`.

Two numbers make a tip worth aiming: from `sweet_from` metres on it does `sweet_damage` times as much, and `snap` hurts everyone that close to the one it hit, with `snap_damage` of the damage.

`apart` makes a line start that many metres to either side of you, and `meets` how far ahead the two sides cross. Hits from both close to where they meet are worth `meets_damage` times as much and count as sweet.

Start with it using `--weapon ID`. The keys 1, 2, 3 and 4 know the whip, the shotgun, the revolver and the gauntlets.

## Blows in a row

A weapon with `[[row]]` hits differently every time, like the gauntlets. Each entry is one blow, and after the last one it starts again. `row_ends` is how many seconds you can wait before it starts again by itself.

- `how` is what it looks like: `right`, `left`, `hook` or `smash`. A new one needs a new movement in `frontends/raylib/src/view/fists.rs`.
- `damage`, `push`, `cooldown` and `range` are so many times the ones of `[attack]`. `windup`, `lift`, `angle`, `most`, `flings` and `topples` replace them. `across` pushes to the side.
- `topples` is how many blows it counts as for somebody big. `footing` on an enemy is how many of them it takes until they fall. Until then they only stumble, and after a fall they stand firm for a while.
- `above`: whoever a blow lifts goes this many metres higher than the highest place you'd reach yourself. Divided by their weight, so heavy ones only just. The gauntlets' Lift has it.
- `leaps`: somebody you threw into the air may be this many metres further away, and you jump up to them with the blow.
- `steps_in`: somebody just out of reach, and you go to them this fast with the blow.

## A weapon like the revolver

What it does is in `crates/sim/src/revolver.rs`. Any weapon with `head` in its `[attack]` works like this:

- `head`: this many times as much to the head. `bloom`: every shot makes the next one this many degrees wilder, and `calms` takes that away again, in degrees a second. `steady`: not while you slide. `each`: every shot needs its own press, holding the button does nothing more.
- `by_one` (outside of `[attack]`): `reload` opens it, and then every missing shell takes this long. A shot closes it with whatever is in there.
- A second attack with `every` goes on until the cylinder is empty, one shot every so many seconds.
- With `aims` you hold it to look closer, for that many seconds. `rest` is how long until you can again, `slows` how fast time runs, `sliding` means time only slows in a slide, and `gives` adds seconds for every kill.
- With `finds` you hold it for `windup` seconds and it hits whoever is closest to where you look, that many degrees around. With `marks` it picks more people in the air, one every `every` seconds.

The rules always count in steps, so slow time is up to whoever shows the game: multiply the seconds that go by with `sim::revolver::pace(&sim)`.

## People who fly into each other

A weapon can have several versions of its second attack: `[second]` is the normal one, called `second_name` in the menu, and every `[others.NAME]` is another. Players switch with V. A grab can `flail` (people are hit by the one you hold), `meet` (you fly at each other) or do neither (a plain throw). A cone can `flings` (they count as thrown), `loads` (shells for everyone the thrown one hits) and `returns` (sends balls of fire back). A line with a `fuse` sticks and goes off.

One rule for everyone who is thrown by the whip, rammed or knocked over: `[crash]` in `movement.toml`. It turns speed into damage for the one who flies and for whoever they hit. `[ram]` is what you do to people by sliding or landing into them. How much more those kills feed the candle is `crash` under `[candle]` in `run.toml`.

## Masks, stitches and parts

- **A part** has a `place` on the weapon, and only one fits in each. `places` in the weapon's file is the order they are shown in. `times` multiplies numbers of the weapon's `[attack]` and `set` replaces them, so many parts need no code. A part that does something new needs a line in the rules: look for `r.part("...")` in `crates/sim/src`.
- **A mask** says what makes it grow (`by`) and what it does at level 1 and level 10 (`amounts`). Every mask and stitch does something of its own, so a new one needs code too: `r.power("...")` and `r.stitched("...")`.
- A mask also hangs from your belt as `models/mask_ID.obj`, about 0.7 tall. Without one it only exists as a card. `build.py` makes them from the same shapes.
- All of them need a picture called `art/ID.png`. `tools/models/things.py` has the shapes and `art.py` prints them.

## Items

`items.toml` has everything you carry for a whole run. `kind` says where it comes from and what its card is made of: `item` (paper, among the level-ups and at the stall), `relic` (tin, behind a door) `single` (one of a kind, a name on black iron, behind a double or red door) or `gear` (how you move. Only in the grey room until the Fitting is there). `much` are the numbers it works with. How often each kind comes is in `run.toml`.

- `second` brings a second attack, by its name in `[others]` of the weapon's file. A part can do the same with `second` in `parts/*.toml`. `weapon`, `loads` and `fighting` say who gets it at all.
- What an item does is code, by its name, in `crates/sim/src/items.rs`. One that counts something says how far it is in `fill()`, and is then shown next to your masks. Those need a small print, `art/item_ID.png`.
- The thing on the card is `models/cut_ID.cut`, from `tools/models/cuts.py`. The print next to it is made from the same model by the game. The six parts that bring a second attack have their shapes in `tools/models/seconds.py`.
- To look at one: `scripts/pic.sh OUT.png --run whip --give item/rooster`. `--see NAME:SECONDS` shows an effect that long after it began: kneel, stomp, drum, stub, letter, shared, offering. `--see near:1 --act second:0.9 --hold` puts somebody in front of you and holds the second attack.
- The Letter to Yourself is kept from one run to the next in `save/grave.json`.

## The candle

The rules are in `crates/sim/src/candle.rs`, what you see of it in `frontends/raylib/src/view/blaze.rs`.

- `soft_cap` in `movement.toml` is the top speed with a full candle. With an empty one it's your running speed, and in between it follows the candle.
- `[burn]` in `run.toml` is burning it on purpose: how much faster you run and pick up speed, how much faster it goes down, and where it stops by itself. Also the fire that lies on the ground, and what you only see with good light (`offers`).
- `[neighbour]`: they go at `leave`, `leave_more` higher each time they came in this run, up to `leave_most`. After that only leaving the room helps. `faster_again` is what they get faster by.
- `[doors]` has `wax` (how often), `wax_more` (how much taller) and `wax_most` (the most in one run). `candles` under `[teeth]` is what the same costs at the stall. A taller candle only lasts longer, it isn't faster.
- The view gets wider with `burn_view` in `feel.toml`, and the band plays `burn_speed` times as fast, in `sound.toml`.
- To look at it: `--act burn:0.9 --hold --ahead --over`, with `--back` to look behind you. `--act burn+gear:0.4` presses both. `--wax 0` calls the Neighbour.

## Acts, doors and the stall

Each `[[act]]` in `run.toml` plays `length` rooms from its list in a new order. `layer` names what everybody here is dipped in: `data/layers.toml` has `paper`, `wax` and `gold`, each with `name`, `on`, and for a `shell` layer the damage `hard` that breaks shell and body at once. A map wears its act's layer when its `[room]` says `layer = true`. Only wax is switched on, and only `long_stairs` asks for it so far. A soft hit cracks the shell (`Event::Cracked`); the next hits are normal. `boss` is a map with somebody in it and `after` is a quiet map. Both can be left out. `people`, `tougher` and `harder` make an act worse than `[room]` says. `[doors]` says how often each reward is behind a door, `[teeth]` has the prices.

`[shop]` is the quiet room behind a `shop` door: its `map`, the `chance` that one of the doors leads there, `from` which fight on, how many rooms to `rest` after offering one, how many `things` are on the counter and how many you can buy (`buys`). `dearer` in `[teeth]` makes everything cost more for every fight you had. `sell` in `[parts]` is what the smith pays.

`[intro]` has `seconds`: how long the short intro before a boss or a small boss holds the fight still. Jump ends it early.

`attackers` in `[room]` is how many attack at once in the first room, `attackers_more` how many more every room, `attackers_most` the end of it.

## A new enemy

Add a file with a body (health, size, weight, speed) and an `[attack]`. There are three kinds so far:

| kind | What it does | Its own numbers |
|---|---|---|
| `claw` | Hits what's right in front | `reach` |
| `rush` | Runs in a straight line and hits anyone in it, other enemies too | `speed`, `time`, and `row` on the enemy: how many come side by side |
| `spit` | Throws a slow ball in a curve | `speed`, `burst`, `swallow`, `swallow_damage` |
| `stab` | Stabs down from above, after a longer warning | `lead` |

All have `range`, `windup` (the warning, at least 0.5), `rest` and `damage`. An enemy with `[fall]` (`damage`, `wide`, `time`) never flies: what would throw it or knock it down makes it fall over like a tree in that direction, it hurts whoever it lands on, and lies there until somebody finishes it. `steps` lets it step over walls up to that high. `lead` in an attack is how much of your movement they count on: 1 aims at where you'll be if you keep going like that, 0 at where you are. `lead` on the enemy itself does the same for how it runs to you. How many attack at once is in `run.toml`. `model` picks a look that exists in `frontends/raylib/src/models.rs`.

## The picture

`picture.toml` and `feel.toml` work the same way. Each `[effect]` has a name, a sentence and versions, and `pick` is the one it starts with. Add a version and it shows up in the menu. `whole` sets many effects at once.

- **Fonts:** put a `.ttf` in `data/fonts` and add a version to `[letters.options]` with its file name as `title` or `text`. Pixel fonts also need `text_step` or `title_step`, their own size in dots, so they only grow in whole steps and stay sharp.
- **Damage numbers:** `number_type` in `feel.toml` picks a font that only needs the ten digits.
- **Surfaces:** `paint` in `look.toml` is plain, slabs, cobble, plaster, tiles, stripes, cloth, wood, metal, mask or glow.

### Weather in a run

`data/weather.toml` has the kinds of weather. Each `[kinds.name]` has a `chance` for one street, the first street it can come in (`from`), and numbers that are added to those of the picture page while it lasts. `storm` goes to the sound: `[band.storm]` and `[band.dry]` in `data/sound.toml` say what the band does. It also brings the clouds in front of the moon and the lightning far away. Splashes and dirty water on the walls come with hard rain, from 0.45 on. While puddles from the weather are on the ground, slides lose less speed: `wet` under `[slide]` in `data/movement.toml`. To see one, type `weather storm` in the console.

The candle's own numbers are in `[candle]` in `data/run.toml`: `kill` is what one kill gives, and `streak`, `streak_most` and `streak_time` say how much more it gives while kills follow each other.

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

## Ways out

Every way out is a house, and what it gives decides what hangs over its door. A kind has four things:

1. An entry in `[doors]` in `look.toml`, with the name of the door in the rules: `light` is the colour that comes out (`light_right` if the right half has another one, `power` for how strong), `name` and `line` are for the note you read, and `cost` is the bad part that comes with it, on a red strip under the rest. `{teeth}`, `{curse}`, `{act}` and `{more}` (how much fuller the next room is) are filled in.
2. `models/sign_KIND.obj` hangs over the door. Up to 3.2 wide, its middle at 0, z towards the street. One large shape that you know from 25 metres away.
3. `models/inside_KIND.obj` stands in the room, which goes from z -0.3 to -3.3 and is 3.4 high. One or two things.
4. The rules have to offer it: `DoorKind` in `crates/sim/src/data.rs`, and `[doors]` in `run.toml`.

The picture on the notes is made from the sign, so there's nothing to draw. A kind without an entry looks like `onward`.

```sh
blender -b --python tools/models/houses.py -- mask     # sign_mask.obj and inside_mask.obj. Without a name, all of them
cargo run --release -p game -- --run whip --room 0 --over --doors mask,part --from 20,0,-9,-90,6 --shot 6:doors.png
```

## Level-up cards

`[deck]` in `look.toml` has the paper and ink of each rarity. `[deck.cards.NAME]` says which `scene_*.png` is behind a card, its colours, and how the scene moves (`turn` and `wave`). Frame, back, medal and scenes are made by `tools/models/cards.py`, in Blender.

## Sounds

- `sounds/whip.ogg` is one sound. `whip_1.ogg`, `whip_2.ogg` and so on are takes of it: one plays at random, never the same twice in a row.
- `sound.toml` has the numbers for each, like `loud`, `vary` (the pitch) and `rest` (seconds before it can start again). They're all explained at the top of it, and change while you play.
- `climb` makes a sound a note higher each time it comes in a row, like teeth and kills.
- With `grid` the band plays it: it waits for the next sixteenth, beat or bar. The note is taken from the chord of that bar. Record such a sound on D.
- Mono files work best for things that happen somewhere, because the game moves them left and right.
- `[keys.NAME]` is an instrument: `NAME_1.ogg` and so on, a note every `apart` keys, the first one `low` keys above D. The game picks the closest one and bends it. `lead_SONG` plays the `tune` of `[band.song.SONG]` when you kill, and `held_SONG` the last note of a fight, after its `run`. Every song needs both.
- `call_KIND.ogg` is how an enemy warns you, and `NAME_more_1.ogg` are extra takes. Both only play when they are on in the menu, under Sound. The switches are in `feel.toml`, with `group = "Sound"`.
- `tools/sounds/keys.py` makes all of these.
- What the Sound page plays when you turn something on is in `plan` in `frontends/raylib/src/sound/show.rs`. A new switch with `group = "Sound"` needs an entry there, and a test says so.
- `room` is how far only the guitars and the brass step back for a shot, if that is on.
- `wind`, `scrape` and `dread` never stop. They have to swell and fade like half a sine wave, because the game lays two of them over each other. `night` has to loop without a seam.
- They were mixed by a script. To change one there: `bash tools/sounds/fetch.sh DIR` once, then `python3 -I tools/sounds/mix.py DIR whip`.

### The band

- `songs` in `sound.toml` says which songs there are, and `acts` which song each act plays, in the order of `run.toml` (Low Town and The Slopes play `stomp`, The Avenue plays `chase`). With "Each act has its own song" off, they take turns, `song_rooms` rooms each. They change on a bar. `""` in the list is the first song the game had, the files without a name in them.
- Every song is one piece, 140 beats a minute, in layers: `sounds/band_stomp_drums.ogg` and so on. All of them run together all the time, so they never get out of step. Only their loudness changes, on a beat. `menu` and `stall` belong to all songs.
- A song is written once from beginning to end, and the night plays pieces of it. `small`, `middle`, `big`, `boss` and `end` in `[band.song.NAME]` say from which bar to which. The first three are a third of an act each, and `[band.few.…]` says who plays less then. `boss` is for the boss, and `end` comes once when it's down. After it nobody plays until you go on.
- `players` in `[band.song.NAME]` is the order kills in a row without a hit bring the players in. A fight starts with `players_start` of them, each kill adds one up to all of them, and a hit sends one home, but never those it started with. `players_least` is how soft `[band.few.…]` may make them. `players_loud` is how loud one of them is while the band grows this way. With "The band grows with a clean streak" off, `[band.fight]` follows the heat as before.
- With the candle nearly out, the layers mix into `[band.tired]` as far as the candle has gone into the red quarter. `[band.solo]` says which layer plays as the solo while you burn (`use` is the layer that stands in until a song has its own `_solo` recording, `loud` and `tail` its loudness and fade). The solo starts on the next eighth.
- A song may have a `[band.song.NAME.calm]` table with the same keys as `[band.calm]`. It plays in a cleared street, the shop, the Cane Field and while you choose cards, and the next bar brings the full song back. Without one, `[band.calm]` and the rests play as before.
- When a fight is over the drums stop, and one `[[band.rest]]` goes on until the next one. Which one is a surprise, but never the same twice in a row.
- `[band.calm]`, `[band.fight]` and the others in `sound.toml` say how loud each layer is then. A layer can follow `heat`, `flow`, `near` or `tired`.
- Any sound can make the fight hotter (`heat`), show that you move well (`flow`), push the band back (`dip`), knock it (`knock`), or make it hold its breath and come back with everything (`hold`).
- A layer can have any length that is a whole number of bars. `plan` in `[band.song.NAME]` has the chord of each bar, `[band.chords]` the notes that go with it, and `[band.triads]` the three that make the chord for the brass. New music needs a new plan.
- `SONG=stomp python3 -I tools/sounds/music.py DIR drums` makes one layer again. The notes are written in there as numbers.
- `--film LIST:OUT` writes the sound of a scripted game as numbers in `OUT.f32` (left and right, 44100 a second), including the band. It waits for the band's files first. `ffmpeg -f f32le -ar 44100 -ac 2 -i OUT.f32 -filter_complex ebur128=peak=true -f null -` checks its loudness and peak.

## A new room

A map with a `[room]`. Copy `maps/bandstand.toml`.

- `door` is where enemies come out, `exit` is where you leave, and each `[[room.wave]]` comes when `when` or fewer are left.
- Keep to the four heights: 1.4, 2.8, 6.4 and 10.4 m.
- `bounce` on a box throws you up that many metres, like an awning. `bell = true` makes it a bell: slam on it and everyone stops for a moment.
- Every `exit` is a house you walk into. The game builds it: you only leave a gap for its box in a row of houses.
    - The house is as deep as the shorter side of the box (4 or more) and as wide as the longer one (4 to 5, or its walls don't fit around the door). It's 7.9 high.
    - Its front is the side of the box that faces the middle of the map. Put it exactly where the walls next to it are, and don't let anything stand in the first 3 metres before it.
    - No `door` for enemies inside it, and the invisible wall goes further out than the middle of the box.
- `stall = { at, yaw }` in `[room]` is where the stall stands, `smith` where the weaponsmith does. The props are only what you see.
- Props for a quiet place: `stall` (with `look = "sign"` it has masks and something to hang a sign from), `forge`, `fire`, `table`, `barrel`, `cart`. `sign` hangs up the sign of a kind of door (`look = "shop"`). `person` is somebody who wants nothing from you: `look = "0 3"` is what kind and which colours, `id` what they do (`serve`, `hammer`, `dance` or nothing), and the middle number of `size` how tall they are.
- `door` has to be somewhere you get to with stairs and normal jumps. `cargo test` checks that nobody waits out of reach.
- A box or ramp's `look` is a name from `look.toml`: a colour, a `paint` for the surface and a `trim` for the top edge.
- Props with light, such as `lamp`, are worked into the room when it loads. `row` is a row of house fronts and `sheets` is a clothes line.
- Add the name to the `rooms` of an act in `run.toml`. Then run `cargo test`, which walks from every door to every exit, and `headless fuzz` and `headless runs`: they fail if somebody gets stuck in a wall.

- `slick` on a box is how little your feet hold there, 0 to 1, like the floor of the Club.
- `weak = true` makes a box break when somebody with Ballast slams on it. It is cut into pieces of about 5 metres, and only the one you hit goes. A piece under a `door` always holds.

### The workshop behind the menu

`data/maps/workshop.toml` is the room, made of the same boxes as every other one. Its furniture is drawn by props that begin with `den_`. `data/workshop.toml` has one camera for each word of the menu under `[shots.NAME]`: where it stands (`eye`), what it looks at (`to`), how wide it sees (`fov`), where you stand and look (`you`), and an extra light. `[masks]` says which masks hang on the wall.

### Maps from a script

Most of the later maps are written by `tools/maps/make.py`, which is shorter than the file it makes:

```sh
python3 tools/maps/make.py the_club float_shed
```

`m.box(x, y, z, width, height, depth, "look", slick=0.8)`, `m.ramp(...)`, `m.prop(...)`, `m.wave(...)`, `m.town(...)` for a row of houses all around with gaps for the ways out. It writes over the file in `data/maps`, so change the script and not the map. `the_stand.toml` and the first rooms are written by hand.

### Floats you can push

`[[room.rail]]` turns every box whose `id` begins with `float` into one thing on rails. `way` is how far it goes to both sides, `mid` and `size` say where people stand in its way, `light` how much of your speed it takes on, and `from` how fast it has to be to run people over. `model` is what hangs on it.

## Bosses

A map with `[room.boss]` is a boss's place, and `boss` of an act in `run.toml` says which ones can wait there. `name`, `face` (the model on the posters and on the clock), `wax` (what they give back when they fall), and `who`, `keep` and `every` for the people who keep coming. One of these says how the fight goes, and each has its own rules in `crates/sim/src/boss/`:

- `judges`: they sit on the box called `stand`, on `legs` that can be broken. Each `seat` has a `rule`: `still`, `ground` or `second` (your second attack). Break it, and the one who holds that sign jumps down for `stay` seconds and attacks in their own way: `slam` (a wave to jump over), `sweep` (slide under it) or `mark` (paper to hit back). When you hit one from closer than `near`, their signs don't count for `flinch` seconds. `downs`, `more_down` and `faster` say how it gets worse each round. Every boss can have `rounds`, `free` (seconds between two), `close` and `close_every` (how near it comes by itself, and how often) and `far`.
- `flood`: water that rises, and balls you hit back
- `king`: a float that drives through the street

After you have beaten a boss `learns` times (`night.toml`), they know one more trick.

A **small boss** is an enemy with `small = true`. They come in a normal room, at most one in each act: `[small]` in `night.toml` says who, how often and how strong. `quake` is a wave along the ground after a jump. What each of them does is in `crates/sim/src/small.rs`. A door of the kind `small` leads to one (`small` in `[doors]` of `run.toml`), and `unknown` is how often the Gentleman is behind a question mark. `walks` is how often he comes by himself, and `comes` when in the fight. What you see then is in `frontends/raylib/src/passing.rs`: look at it with `--first "add gentleman" --passing 1.4`.

`[[dress]]` on an enemy is what they wear from some act on: `model`, where it is (`on`), and what it changes.

## How hard a night is

`night.toml` has the three lengths, the four arms with their handicaps, and the ready-made nights. A new handicap needs a `[[arm.step]]` with an `id`, a `name` and a `text`, and code that asks for it. A new ready-made night only needs a `[[ready]]`. What you have won is in `save/nights.json`.

`scripts/pic.sh OUT.png --menu tonight` shows the page, and `--run whip --long 2 --with fuller,early` starts such a night. `--visit MAP` goes to a map as it would be in a run, `--meet 4` looks at the small boss from 4 metres, and `--clock 12` starts 12 minutes into the night.

## A mod

A folder in `mods/` with the same layout. It only holds what it changes:

```toml
# mods/long_whip/weapons/whip.toml
[attack]
range = 12.0
sweet_from = 11.0
```

- `models/`, `fonts/`, `sounds/` and `art/` in a mod replace files with the same name.
- Mods are laid on top in alphabetical order. A folder that starts with `_` is off.
- In maps, pieces with an `id` are changed by that id, and new ids are added.
- `mods/_example` is a small one to copy.

## How weapons, parts and hands look

- `data/mounts.toml` has every weapon's places and what each part looks like there. The rules never read it. A new part needs `data/parts`, a model `data/models/NAME.obj` for your hand, and `[WEAPON.PART] hand = [{ file = "NAME" }]`. For the menus there is also `laid`, with a `fine_NAME.mask`. A new place is one line in `[WEAPON.places]`.
- `[WEAPON.grips]` only says where your hands go: `at`, `along` and a `kind` (around, grip, under, over). The glove closes around the weapon by itself, with all its parts. A part can move a hand with its own `grips`. A weapon without any gets a guess, and a line in the log.
- An `.obj` can have pieces (`o NAME`), and a part `hides` them.
- The glove's bones are in `data/hands.toml`.
- `hides` with a name in capitals, like `"Cord"`, hides whatever sits in that place. The Ball and Chain does that.
- `[WEAPON.weapon]` says what moves: `opens` (swings out while you reload), `turns` (goes one further with every shot), `cocks` (is pulled back before a shot) and `spins` (what it goes around on your finger). The parts in those places move with them.
- `cargo test --release -p game hands -- --nocapture` measures every weapon with every part: how deep hands go into it and it into you, in millimetres.
