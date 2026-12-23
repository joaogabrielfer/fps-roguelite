# To do

Everything asked for and not finished. What's done moves down until it has been played. `plan.html` (published as an artifact, João marks it and pastes a report) says in which order, and what is proposed for each.

## Now

Asked on 2026-12-23, after playing. This list comes first.

- [ ] Inventory works with a real mouse
- [ ] Grey room: a table for trying everything, the console with a manual, and the name of the second attack on screen all the time
- [ ] Picture page: show the versions of an option side by side
- [ ] Cane Field: something behind the cane
- [ ] A part that will go into the sack shows that with a picture, not a line of text
- [ ] More masks means each one is a bit slower to grow, only a bit
- [ ] The weaponsmith you meet without choosing the shop still has the old screen
- [ ] The throw is a weaker swing. Make it a bit better
- [ ] Esc closes the stall or the smith and also opens the menu. It should do only one of the two
- [ ] A better screen for selling
- [ ] A better look for the bad half you get in some rooms
- [ ] All your numbers in the inventory, with your level, and a way back to where nothing is picked
- [ ] Small sounds for kills, quiet enough not to take over
- [ ] Weather that changes during a run. About 75% of the time as in João's settings, sometimes no rain, sometimes more rain and puddles, rarely a storm. With a reason each time, and the music goes along
- [ ] Candle: souls that fly into it, more of them and brighter when kills follow each other
- [ ] Keep the comparisons of looks (concepts, how things are now) in the repo, for later: board/looks/
- [ ] The order of the maps is different in every run, and many more maps, so each run feels like its own
- [ ] A bit harder towards the last rooms, and a slightly faster candle

Before that:

- [ ] Speed: 250 people at 150 fps on the laptop. Now 94 (34 before), and everything else is over 150. Numbers in speed.md
- [ ] Going into a street before it is ready stops the picture for a moment, longer on the laptop
- [ ] One-handed tricks: reloading and pumping the shotgun with one hand while the other holds the candle, something like it for the whip. Notes in handoff-parts.md
- [ ] Say it on screen when a part went on, went into the sack or was lost (`Event::Fitted`, `CameOff`, `Stowed`, `Lost`, `Sold`, `NoRoom`)
- [ ] Nobody standing on roofs that you only reach at very high speed (the second room): check
- [ ] A picture of every kind of item side by side
- [ ] Sounds of the doors were never heard in the running game
- [ ] Portuguese for everything, after those
- [ ] Docs for modders, later

Agreed, to build after the looks are settled:

- [ ] Item cards among the level-ups (one in six, no limit, never twice): Firecracker String, Church Key, Paper Umbrella, Loose Tooth, Candle Stub, Marching Drum, Rooster, Rum Cake, Rope Belt. The sugar cane juice becomes one too. Not Wet Boots. Careful with how many kinds of things there are
- [ ] Better second attacks through parts and items: Flail Grip, Fisherman's Reel, Wrecking Ball, Coat Hook, Both Feet, Stomp
- [ ] Level-ups that aren't always the same
- [ ] A question mark on a door that leads to a costume you don't know yet, and on other things you haven't met

## To think through with João

- The candle: giving wax away for a reward, things you only see with enough light, burning it faster for a boost, speed that depends on it, a build that swings up and down and one that hoards. On the page
- Longer runs (25 to 30 minutes) as something you switch on, with stronger enemies and a stronger boss. Now a full run is 8 to 9 minutes. On the page
- One file to download: everything inside the program, and it offers to write out data/ where you want it

## Later, in this order

- The revolver, the Judges (branch `judges`), the menu as a place with fixed cameras, the map editor
- Builds with little movement, as rare exceptions
- Faint rain noise, a first explanation of ramming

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
