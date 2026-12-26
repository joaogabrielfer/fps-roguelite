# A small trained player, with a JEPA part

João asked for this in messages 129, 130, 132 and 133. It learns from recordings. Nothing here changes the game.

1. **A world model** (`model.py`, `train.py`): an encoder makes 128 numbers of a moment, a predictor rolls them forward. With `jepa` it guesses its own numbers of the later moment, with `plain` the later table row, with `both` both.
2. **Copying hands** (`copy_hands.py`): a small head on it. João's runs will teach it. Until there are some, the bot `human` stands in, and it is only a rehearsal.
3. Later: practice in the headless game.

```sh
P=~/.cache/fps-learn/venv/bin/python            # its own Python with PyTorch, outside the repo
$P learn/tables.py                              # 540 bot nights to one packed table, about 25 minutes, 3.4 GB
$P learn/train.py both                          # about 10 minutes
$P learn/train.py jepa --round 0.5 --name jepa-round
$P learn/check.py plain jepa-round both         # the same questions for everybody, on test nights. --split val to choose
$P learn/train.py both --without human --name both-stranger
$P learn/copy_hands.py --direct                 # wants plain-, jepa- and both-stranger
```

Everything it makes is in `~/.cache/fps-learn`: `bots/` (tables), `models/`, and the logs and results. `guest.py` keeps the graphics card free for João's own trainings: it takes little, waits, and leaves when somebody else needs it.

## How it stays honest

- A night belongs to a split by its seed: seeds that end in 0 are for the test, in 5 for choosing. So no street of a test night was seen in training, with any weapon.
- Everybody gets the same small reader, trained the same way, and knows what the hands do until then.
- It checks for collapse in two ways: how spread out the 128 numbers are, and what can be read from them. The second one matters more. See below.

## What came out, 2026-12-26

Trained on 432 bot nights (69 hours), tested on 54 others (7 hours, 60,000 moments). No recorded run of João's exists yet.

**Guessing what happens next.** Share of the change that is explained, the average of 11 facts (speed, height, health, where the nearest enemy is, ...):

| | 0.25 s | 1 s | 2 s |
|---|---|---|---|
| Nothing changes | 32% | below 0 | below 0 |
| Small net on the table row, no world model | 73% | 57% | 47% |
| World model before training | 50% | 28% | 28% |
| `plain` | 62% | 54% | 51% |
| `jepa`, with `--round 0.5` | 57% | 53% | 52% |
| `both` | 61% | 56% | 54% |

- `both` is a little better than `plain` at 1 and 2 seconds. It's more than the luck of the nights, but each model was trained once only, so the luck of the training isn't ruled out.
- No full collapse: every one of the 128 numbers moves, and they spread over about 48 directions. But the first JEPA learned what is easy to guess (the candle) and left out enemies to the left and right and the wall ahead. Practising on short times too, and `--round 0.5`, repaired most of that. The try was chosen on the `val` nights. The first one had been looked at on the test nights before that.
- All world models lose the health (about 28% against 85 to 97% for the table row). It hardly moves, so it hardly counts in training. Read it from the table, or make it count more.

**Copying hands, a rehearsal** (`copy_hands.py --direct`). The bot `human` stands in, the world models never saw it. The average of stick and view, two tries:

| | 10 min | 30 min | 2 hours |
|---|---|---|---|
| The hands do the same again | 52% | 52% | 52% |
| Starts from nothing | 63% | 69% | 71% |
| Only the last moment, no world model | 61% | 65% | 66% |
| `plain`, then trained on | 59% | 66% | 68% |
| `jepa`, then trained on | 53% | 60% | 67% |
| `both`, then trained on | 55% | 63% | 67% |

- **No world model helped.** The same net without any training before is better with every amount of play.
- A first version of this used BatchNorm in the head. With 10 minutes of play that blew up on other nights and made the frozen models look far worse than they are. Those numbers are thrown away.
- This is one tick of the hands, not a game played. And a bot is a simple program, so it is easier to copy than a person.

**What bots don't show:** they never press reload or gear, use the second attack in 0.7% of the rows and jump in 1.4%.
