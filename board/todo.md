# To do

Everything asked for and not finished. What's done moves down until it has been played. `plan.html` (published as an artifact, João marks it and pastes a report) says in which order, and what is proposed for each.

## Now

- [ ] Speed: 250 people at 150 fps on the laptop. Now 94 (34 before), and everything else is over 150. Numbers in speed.md
- [ ] Laptop: the game itself ran at 10 fps while the benchmark was smooth. Fixed what does that (speed.md), João has to say if it is gone
- [ ] Going into a street before it is ready stops the picture for a moment, longer on the laptop
- [ ] One-handed tricks: reloading and pumping the shotgun with one hand while the other holds the candle, something like it for the whip. Notes in handoff-parts.md
- [ ] Say it on screen when a part went on, went into the sack or was lost (`Event::Fitted`, `CameOff`, `Stowed`, `Lost`, `Sold`, `NoRoom`)
- [ ] Is a weaponsmith easy enough to find, now that only they swap parts? `[shop]` and `workbench` in data/run.toml
- [ ] Second attacks: take out the shotgun's firework and stock. Keep the kick, and all three of the whip
- [ ] Switching second attacks in a run, through parts or other items. Each must be better than the default one. João hasn't picked how yet, see plan.html
- [ ] Grey room: a proper screen for trying things out. Second attacks (now only V and a line at the bottom, João didn't notice them), cards, masks, stitches, parts, hooks, drinks and people. Always show what is active. The rules can do most of it already, see handoff-rules.md
- [ ] A debug console for changing all of that by typing, also in a run. The same list as the grey room's screen
- [ ] Is it hard enough now? A careful bot wins 25% of its runs (75% before). `more` and `attackers_more` in data/run.toml
- [ ] Nobody standing on roofs that you only reach at very high speed (the second room): check
- [ ] Picture page: a preview of what each option changes
- [ ] Portuguese for everything
- [ ] A picture of every kind of item side by side
- [ ] Sounds of the doors were never heard in the running game
- [ ] Docs for modders

## To say yes or no to

- [ ] Items as cards among the level-ups: rarer than the normal ones, never the strongest, and clearly another kind of card. Nothing built, see plan.html
- [ ] Ideas for level-ups that aren't always the same
- [ ] Items for second attacks, and the whip that swings an enemy like a wrecking ball

## Later

- The Judges (branch `judges`), the map editor, the revolver
- Builds with less movement
- The menu as a place with fixed cameras, the first run as the tutorial, time trials there
- Sound of rain, a first explanation of ramming

## Done, waiting to be played

- The weaponsmith's table: your weapon above, your sack below, what the part does on paper. Click or drag to move a part, right click twice to sell. Esc closes it and the stall
- The Cane Field is a small square now: a forge, a fire, a table, a cart, signs, and people who look at you
- Doors: a note says what you win, and a red strip under it says the price. It comes up wherever you see the sign and look at the door. The small note is for further away than 20 metres, or behind something
- A part for a taken place goes into your sack, and only a weaponsmith swaps them. Pointing at a part says which of the two will happen
- Inventory with the mouse: pointing tells at once, resting on a part for half a second brings the camera there
- Inventory: you hold the weapon, every part has its name, masks and level-ups hang on the right and move away while you look at the weapon
- Hands that really hold the weapon, from data (`grips` in data/mounts.toml), and the candle in the left one
- Parts change how the weapon looks in your hands
- Doors as real houses you walk into
- The shop is a room of its own that you choose to go to, with a weaponsmith in it
- Harder runs, slower masks
- About twice as fast on the desktop
- Bench: less on it, the weapon large, with the new part on it and names under every place
- Mask level-up: a print like our cards, animated in layers
- Masks in carved frames, stitches embroidered, level-ups as prints, with toggles for the older ones
- Second attacks hit harder the faster you are
- Rarity, parts, hooks, drinks and stitches easy to tell apart, and pointing at something tells more
- Sounds and music that react to play
- Your picture and feel settings as the defaults
