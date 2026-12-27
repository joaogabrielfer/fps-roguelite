# Playing without a window

The headless frontend is the whole game as text. It uses the same rules as the window, so anything an agent finds is true for players too.

```sh
cargo build --profile playtest -p headless      # fast, with extra checks on
H=target/playtest/headless
```

## Talk to it

One JSON object per line in, one per line out.

```sh
$H                                   # one program, talking on stdin and stdout
$H serve &                           # or: a server that keeps games between calls
$H call '{"op":"new","game":"ana"}' '{"op":"observe","game":"ana"}'
```

On Windows only the first way works, not `serve` and `call`. WSL has both.

With `serve`, each agent uses its own `game` name. Games run side by side on all cores. An `id` in a request comes back in its answer.

| op | What it does | Fields |
|---|---|---|
| `new` | Starts a game, or starts it over | `game`, `map`, `seed`, `weapon`, `skill` (perfect, good, new, human). For the next night `long` (0 to 2) and `with` (handicaps). `"run": true` starts it right away, with the things in `give`: `["part/needle", "mask/eel", "damage:2"]` |
| `observe` | Position, speed, enemies with the angle to turn, free space, next gate | |
| `map` | The map from above, in letters and heights | `cell`, `radius` |
| `act` | Plays steps, then says what happened | `steps` |
| `try` | Plays several plans from this moment, side by side, and changes nothing | `plans` (lists of steps) |
| `search` | Looks for inputs that reach a goal | `goal`: `{"reach":[x,y,z]}`, `"speed"` or `"height"`. `seconds`, `tries`, `play` |
| `save`, `load` | Keeps a moment and goes back to it | `slot` |
| `set` | Changes one number in this game only | `path` such as `movement.jump.speed`, `value` |
| `data` | Reads the data files | `path` |
| `things` | Everything to try out without a run, with names and texts. `what` and `rank` go into `try` | |
| `record` | Saves everything done so far as a recording | `path` |
| `reload`, `list`, `close`, `help` | | |

## Steps

A step without `do` holds buttons for a while, exactly like hands:

```json
{"seconds": 0.5, "z": 1, "yaw": 90, "hold": ["slide", "jump"]}
{"until": "falling", "hold": ["jump"]}
```

The buttons are `jump`, `slide`, `attack`, `second`, `reload`, `gear`, `gear2` and `burn`. `x` and `z` are the stick (right and forward), angles are degrees, `turn` is relative. `until` can be `ground`, `air`, `falling`, `stopped` or `ready`.

Ready-made steps press the same buttons for you:

| do | Fields |
|---|---|
| `go_to` | `at` [x, z], or `enemy`, or neither for the next gate. `slide`, `near` |
| `look_at` | `at` [x, y, z], or `enemy` |
| `attack` | `enemy`, `times`, `near` (the distance to keep) |
| `throw` | `enemy`, `yaw`. Whip only |
| `slam_on` | `enemy` |
| `land` | `with` slide, jump or nothing. `error_ms` is a mistake on purpose, negative is early. `slam` |
| `command` | `{"weapon":"shotgun"}`, `{"crowd":20}`, `"restart"`, `{"place":"street"}`, `{"run":"whip"}`, `{"room":2}`, `{"pick":0}`, `{"second":{"weapon":"whip","name":"yank"}}` (the names are in the weapon's file). For testing, also in a run: `{"try":{"what":{"mask":"eel"},"rank":0}}`, `{"take_back":{"part":"needle"}}`, `{"mask_level":{"mask":"eel","level":6}}`, `{"health":0.5}`, `{"candle":0.2}`, `{"teeth":50}`, `{"add":{"kind":"reveller","count":5}}`, `"kill"`, `{"safe":true}`, `"level_up"`, `{"doors":["shop"]}`, `{"offer":"part"}`, `"smith"` |

`enemy` is an id or `"nearest"`. The `skill` of a game adds aiming and timing errors to ready-made steps, so "new" plays like somebody new.

## Runs

`{"do":"command","command":{"run":"whip"}}` starts a run from any game. `observe` then has a `run` part: health, candle, the room and how it's going, the Neighbour, balls in the air and the exits. Each enemy's `attack` says when it's warning (`wind`) or rushing.

- `ram` is you going into somebody on a slide or a hard landing, `crash` is somebody flying into someone else (`into` is who, or null for a wall). A kill with `crash` true feeds the candle more.
- Time stands still while `run.choose` holds cards. Take one with `{"pick":0}`, or none with `"leave"`. A level-up can't be left.
- `run.exits` says what each way out gives. Where there's a stall, stand at it and use `"talk"`.
- For testing, `{"give":{"mask":"eel"}}` hands you something: `mask`, `part`, `{"stitch":{"mask":"eel","name":"slime"}}`, `"hook"` or `"drink"`.
- A shop is a room of its own behind a `shop` door: `run.stall` and `run.smith` say where they stand, `can_still_buy` how many things you can still get.
- At the smith's, `"talk"` opens your weapon: `run.bench` has every place and your sack. `{"put_on":{"part":"needle"}}` (with `"instead":"spinning_top"` if the weapon is full), `{"take_off":"needle"}`, `{"sell":"needle"}`, and `"leave"` when you're done.
- A part to choose has `goes`: its place, what comes `off`, whether it `asks` what comes off, and what is `lost` from a full sack. Afterwards the events `fitted`, `came_off`, `stowed`, `lost`, `sold` and `no_room` say what happened.
- Without a run, in the grey room, you can have anything: `{"try":{"what":{"mask":"eel"}}}`, `{"try":{"what":{"stat":"damage"},"rank":2}}`, `{"take_back":{"mask":"eel"}}`, `{"mask_level":{"mask":"eel","level":5}}`, `{"health":0.5}`, and `"bare"` takes it all off. `run` then has `practice` true and `phase` `practice`: nothing burns, nobody dies, no level-ups.
- `phase` is `arriving`, `fight`, `clear` (walk into an exit) or `over`. `"restart"` begins again.
- `{"room":2}` jumps to a room, for testing. The first is 0.

A bot plays whole runs, to see what a change does to the balance:

```sh
$H runs --weapon shotgun --skill new --games 120       # who won, what hurt them, how low the candle got per room
$H runs --games 1 --seed 5 --record run.json
$H replay run.json --story                             # when everything happened, crashes too
cargo run --release -p game -- --replay run.json       # watch it
$H runs --weapon revolver --skill perfect --give part/merry_go_round,part/needles_eye     # with these on from the start
$H runs --long 2 --with fuller,tricks                  # the longest night, with handicaps
```

- `--give` takes `part/ID`, `mask/ID`, `item/ID`, `stitch/MASK/ID`, `hook`, `drink`, `candles`, or a card like `damage:2` (2 is Royal). Names that don't exist are an error, also in `--with`.
- **`stuck`** counts the places where nothing happened for a long time: 45 seconds in a fight, or 60 with the doors open. Each has its seed, the room, where the bot stood and who was left. The first of a kind is a recording in `reports/`. Often it's only the bot that is lost. But when the stand of the Judges shut the doors again, this would have said so.
- With a gun, every fourth bot shoots at the judges and leaves the legs of their stand alone.
- `--safe` heals the bot by orders that are in the recording, so these play back too.
- Bots only use the second attack for a few things. With the Merry-Go-Round they hold it.

With `--ram --slam` and `--skill human` it plays most like João with the slam mask. With `--ram` it slides into everyone and throws people at each other, to see if that is too good. The bot gets scared by nothing. Compare its results with each other, not with a person's. `--skill human` is the closest: it was fitted to real runs, and kills about as fast with the shotgun as a person. It gets hit more, though, so for its survival look at a copy of `data/` where enemies do 0.6 of their damage.

Each room in the result has the lowest candle and the lowest health of the runs that reached it. If one of them is always near full, that clock isn't doing anything.

## Recordings, and tables to learn from

The game keeps every run a person plays, in `save/recordings/`. It stays on that computer, and git ignores it. Bots keep theirs with `--keep`:

```sh
$H runs --weapon whip --skill human --games 300 --keep save/recordings/bots
$H recordings save/recordings save/recordings/bots     # who played what, for how long, and what still plays back the same
$H rows save/recordings --out /tmp/rows                # one table for each run, for numpy.load
```

- A `.run` file holds what the hands did in every step, and in its second line who played, how it ended and a `fingerprint` of the last moment. It is about 7 MB for an hour. `replay` and the game's `--replay` read it too.
- It only plays back the same with the same rules (`rules`, `numbers`). After a change to them, `rows` leaves it out and says so. So before the rules change, `scripts/keep-version.sh` puts this version (5 MB) into `save/recordings/versions/`, and that one still makes tables out of them: `V=save/recordings/versions/NAME; $V/headless --root $V rows ...`. Otherwise `commit` says which version to build again. Runs with the console's help are marked `helped`.
- A row is a twentieth of a second. `columns.json` names the 281 columns. The old 280 keep their places; `gauntlets` is added at the end. First what the player saw, measured from them and turned with the view: speed, health, candle, weapon, walls all around, how far down the floor is, the 12 nearest enemies, 4 balls. Then `do_`: what the hands did in the time after it. Then `got_`: what came of it.
- Tables are about ten times as large as recordings. Make them when you need them.
- Adding a column: `names` and `see` in `frontends/headless/src/rows.rs`, in the same order. Old recordings then have it too. The gauntlets column is after the old 280, written by `table` at the end of each row so old indices stay put.

## Movement, which is hard to reason about

Don't work it out. Ask:

- `try` compares ideas: "land 80 ms early", "land in time", "jump first".
- `search` answers "can anyone get up there?" and "what is the fastest anyone can go?". It plays thousands of plans and gives back the steps of the best one. A miss isn't proof that it's impossible.

On its first day `search` found that hopping on flat ground reached 35 m/s in 4 seconds. That is now a test in `crates/sim/tests/rules.rs`.

## Faults

After every step the game checks things that must always be true (`Sim::check`): positions are numbers, nobody is inside a wall, nothing moves at 200 m/s, and so on. When one fails, the game stops and writes a recording to `reports/`. The same fault is only written once.

```sh
$H replay reports/*.json                                     # does it still happen?
cargo run --release -p game -- --replay reports/1234abcd.json   # watch it
```

New systems should add their own rules to `Sim::check`. That is what makes thousands of runs useful.

## Many games at once

```sh
$H fuzz --games 4000 --seconds 90     # players that mash, run, fight and climb
$H plan playtests/*.json              # scripted games with expected results
$H bench
```

A plan is a list of requests. `expect` checks the answer: a value has to match, `[low, high]` is a range.

```json
[{"op": "new"},
 {"op": "act", "steps": [{"do": "attack", "enemy": 1, "near": 4, "times": 2}], "expect": {"/sum/kills": 1}}]
```

## A brief for a testing agent

> You are testing a fast FPS through `target/playtest/headless call`. Use the game name `<yours>`. Read docs/HEADLESS.md first. You play as: `<somebody who only wants speed / a first-timer / somebody who tries to get out of the map>`. Find things that are broken, unfair, boring or too good. For each: what you did (steps that repeat it from `new`), what happened, what you expected. Record the game if it helps. Don't change files.

## Pictures

An agent can also look at the game, without a window appearing:

```sh
cargo run --release -p game -- --replay my.json --shot 2.5:/tmp/a.png --size 1280x720
```

This one needs a display and a graphics card. The rest doesn't.
