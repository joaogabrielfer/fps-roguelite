# The console

Type what you want to happen, in the grey room or in the middle of a run. The game stands still while it's open.

**Open and close it** with the key left of 1 (`'` on a Brazilian keyboard, `` ` `` on an American one). Esc closes it too. The key is `console` in `data/controls.toml`.

**While you type** it shows the words that fit, with what they do:

| Key | What it does |
| --- | --- |
| Tab | writes the marked word |
| Up, Down | mark another word. On an empty line: what you typed before |
| Enter | does it |
| Page Up, Page Down, mouse wheel | scroll |
| Ctrl+V | paste |
| Ctrl+Backspace | deletes a word |

In this list, words in [brackets] can be left out. Yellow lines are yours, red ones say what was wrong.

## Finding out

| Write | What it does | Example |
| --- | --- | --- |
| `help [command]` | Every command, or more about one | `help give` |
| `list what` | Everything of a kind there is, with what it does | `list masks` |
| `status` | What you have on right now | `status` |

## What you have on

| Write | What it does | Example |
| --- | --- | --- |
| `give thing [worn, fine or royal] [how many]` | Puts any mask, stitch, part or level-up on you | `give damage royal 3` |
| `take thing` | Takes it off you again | `take long_tom` |
| `mask name level` | Puts a mask on at this level | `mask eel 6` |
| `second name` | Another second attack for the weapon you hold | `second yank` |
| `weapon name` | Another weapon, only in the grey room | `weapon shotgun` |
| `bare` | Takes everything off you, only in the grey room | `bare` |

## You

| Write | What it does | Example |
| --- | --- | --- |
| `health percent` | Your health | `health 20` |
| `candle percent` | Your candle, in a run | `candle 20` |
| `teeth number` | Your money, in a run | `teeth 100` |
| `safe [on or off]` | Nothing hurts you and the candle doesn't burn | `safe on` |
| `level` | A level-up right now, in a run | `level` |

## Enemies

| Write | What it does | Example |
| --- | --- | --- |
| `add enemy [how many]` | Puts enemies around you | `add latecomer 6` |
| `add gentleman` | In a run, small bosses come in through a door: `gentleman`, `big_mouth`, `godmother`, `triplets` | `add godmother` |
| `crowd [how many]` | Runners who only follow you, only in the grey room | `crowd 80` |
| `wound percent [enemy]` | Everyone here loses this much of the health they have left, or only one kind of them | `wound 50 king` |
| `kill` | Everyone here dies and nobody else comes. In a run that ends the room | `kill` |
| `clear` | Takes away everyone you added in the grey room, and cleans the floor | `clear` |

## Where you are

| Write | What it does | Example |
| --- | --- | --- |
| `run weapon` | Starts a run | `run whip` |
| `room number` | Goes to that room of the run | `room 5` |
| `doors first [second]` | What is behind the doors, once the room is over. `question` is the red question mark, `small` a small boss, `ash` and `home` are for after the King | `doors question mask` |
| `offer what` | The choice behind such a door right now, or the weaponsmith's table | `offer part` |
| `grey` | Back to the grey room | `grey` |
| `place name` | Goes to a place in the grey room | `place course` |
| `again` | The run or the time trial from the start | `again` |

## Time and looks

| Write | What it does | Example |
| --- | --- | --- |
| `slow [speed]` | How fast time goes. 1 is normal, 0.3 is slow motion | `slow 0.3` |
| `feel effect [version]` | Any option from the Feel and Picture pages | `feel dirt filthy` |
| `weather what` | The weather of this street of a run, all at once. mine is as you picked it | `weather storm` |

## Numbers in data/

| Write | What it does | Example |
| --- | --- | --- |
| `get number` | What a number in data/ is | `get run.candle.seconds` |
| `set number value` | Changes a number in data/ until you close the game. The files stay as they are | `set run.candle.seconds 60` |
| `changed` | Every number you changed with set, ready to copy | `changed` |
| `undo` | Forgets everything you changed with set | `undo` |

## The console itself

| Write | What it does | Example |
| --- | --- | --- |
| `copy` | Copies everything on this page | `copy` |
| `wipe` | Empties this page | `wipe` |
| `close` | Closes the console. So do Esc and the key that opened it | `close` |

## Things to try

- A strong build at once: `give long_tom`, `mask eel 10`, `give damage royal 5`
- The last rooms without playing the first: `run shotgun`, `safe on`, `room 8`
- A shop now: `kill`, `doors shop mask`, and walk through
- The slow builds: `give ball_and_chain`, `mask penitent 10`, `give ballast`
- A slower candle: `set run.candle.seconds 60`. Like it? `changed` shows it and `copy` copies the page. Put it in `data/run.toml` to keep it
- Look at an attack: `slow 0.2`

## Good to know

- The grey room's table (Tab, or View on a controller) does the same with the mouse
- `set` never changes files. It lasts until you close the game or write `undo`
- A run where the console changed something isn't added to your runs
- What the console does to the game is in the recordings too, except changed numbers
