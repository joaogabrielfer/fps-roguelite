# Plan

Everything João brought up on 22 and 23 December that isn't built, in the order I'd do it. Proposals, so nothing here is set.

## 1. First, play what's there

These decide the rest, and only João can answer them.

- **Is it hard enough?** A careful bot won 75% of its runs before and 25% after the harder rules. New parts waiting in the sack came later and make it a little harder still. If it's too much: `more` and `attackers_more` in data/run.toml.
- **Do you find a weaponsmith often enough?** Now one is in every shop, and behind some doors when you have something in your sack. If a part waits for too long, I'd make that door likelier, not the swap easier.
- **Laptop:** the benchmark again. Goal 250 people at 150 fps. If it isn't enough, next are the light of the door houses and the number of shadows.

## 2. Items as cards among the level-ups

**What João said:** various items show up in level-ups, rarer than the normal ones and not of the strongest kind. They are cards too, but different ones, so they stand apart and still belong. The list comes later.

**How I'd do it:**

- **What they are:** a level-up makes a number bigger. An item does something: one sentence, no percentage up front.
- **How often:** about one level-up in six has one item among its three cards, never two. Not in the first two level-ups, so you know the normal ones first.
- **How strong:** about as good as a Fine level-up. The strong ones stay behind doors, in shops and with bosses.
- **How they look:** the same size, paper and print as a level-up, but lying on its side like a photograph, with the thing itself instead of a symbol, and without a Worn, Fine or Royal plate. Same family, another shape, so you see it before you read it.
- **Where they go:** they hang on the string with what you learned in the inventory, in their own shape.
- **To decide:** a limit on how many you carry, or none? Can the same one come twice?

**Ten to start the list with:**

| Item | What it does |
|---|---|
| Firecracker string | Every tenth kill goes off with a bang |
| Wet boots | Slides leave water. Who runs through it slips |
| Church key | The first hit after a door opens counts twice |
| Paper umbrella | Hold jump to fall slower |
| Loose tooth | Someone you kick into a wall drops one more tooth |
| Candle stub | Once per room, a candle that goes out burns 5 more seconds |
| Marching drum | Every fourth hit in time with the music pushes everyone back |
| Rooster | Tells you where the last three are |
| Rum cake | Eat at the stall: half price, and everything sways for a room |
| Rope belt | Jump right after a grab and you fly along |

## 3. Level-ups that aren't always the same

- The three cards of one level-up never raise two things of the same kind (damage and critical damage, for example).
- What you didn't take last time comes less often.
- Every fifth level-up is a choice between two changes instead of three numbers: "more pellets, more spread".
- With the items from 2, about a third of level-ups then have something besides plain numbers.

## 4. Second attacks

They already hit harder the faster you are. Items and parts for them:

- **Wrecking ball** (whip): what you caught stays on the whip and swings around you. It hurts by your speed, and lets go after three hits or when you throw it.
- **Double knot** (whip): catches a second one if they stand close together.
- **Spring stock** (shotgun): the kick with the stock throws you back as far as them.
- **Short fuse** (shotgun): the firework goes off when you shoot it.

## 5. One hand for the weapon, one for the candle

- Shotgun: throw it up and catch it by the pump to load a shell. Reload by pressing it against your hip and flicking shells in. With an empty one, spin it around a finger.
- Whip: it curls back around your arm after a hit, and cracks once behind you when you wait.
- Your candle hand helps only for the throw and the heaviest kick, and the flame bends with it.
- The hands already come from data, so every trick is a list of moments in `data/hands.toml` and works for other weapons.

## 6. Smaller things

- Say it on screen when a part went on, went into the sack or was lost.
- Grey room: a menu with everything there is, to try it without a run.
- Picture page: a preview of what each option changes.
- A page with one of every kind of item side by side, to check that they belong together.
- Door sounds: listen to them in the running game.
- The unreachable people on roofs in the second room: check.
- Docs for modders.

## 7. Portuguese

All at once, after 2 and 3, because those bring the most new sentences. Every text goes into one file per language, and a test finds the ones without a translation.

## 8. Large ones, one at a time

1. The menu as a place with fixed cameras. The first run is the tutorial, and the time trials are there.
2. The Judges (half built on the branch `judges`).
3. The map editor.
4. The revolver. Its parts as a proposal first.
5. Builds with less movement.
6. The sound of rain, and a first explanation of ramming.
