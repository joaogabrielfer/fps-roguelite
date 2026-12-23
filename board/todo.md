# To do

Everything asked for and not finished. What's done moves down until it has been played. `plan.html` (published as an artifact, João marks it and pastes a report) says in which order, and what is proposed for each.

## How to read this

`[x]` built and checked, `[~]` being built, `[ ]` not started. "João" lines are what was asked, in their words. "Check" is how to know it works.

## 1. What wasn't working (plan report, 2026-12-22)

- [x] **Inventory with the mouse.** João: "it is not working for me". The mouse was put back in the middle of the window in every picture. Checked with a real, simulated mouse in the running game
- [x] **Cane Field.** João: "it is just empty after the cane plantation stops. fix this somehow, be inteligent".
  - Cane that goes on to the horizon over low hills, a dirt road, a sugar mill with a chimney, a chapel, palms, a few lit houses, all dark so the stall and the forge stay the brightest
  - Check: pictures from the ground, from the hills and from a jump, no edge visible, benchmark not slower
- [x] **Parts and the sack.** A part goes straight on the weapon if its place is empty, and into the sack if it's taken. One exception: with 3 parts on, a new one also goes into the sack, because João's rule is 3 parts at most. João hasn't said if that exception is right

## 2. To help with designing (plan report)

- [x] **Grey room table** (Tab): weapons with their second attacks, parts by place, masks with level and stitches, level-ups, enemies, health, candle, slow motion. Shows what is on you
- [x] **Console** (the key left of 1) with completion, and its manual in docs/CONSOLE.md
- [x] **Picture page**: every version of the option you're on hangs next to the page, click one to pick it
- [x] **Which second attack is on**, always on screen. João: "maybe it should have a small indicator in the whole game". Its name at the bottom right next to the shells, and one sentence when it changes. Check: whip and shotgun, grey room and run
- [x] **The page with looks** ("moodboard"): what kinds of things there are, what each looks like in the menus and in the street, and options to mark. Has to have: a question mark for a costume you don't know yet, special things as exceptions, the sugar cane juice as an item, the candle, longer runs, weather, one single file to download
- [x] **Keep these comparisons** in board/looks/, with the pictures, so we can look back

## 3. From the second list (2026-12-23), things to fix

- [x] **Esc** closed the stall and also opened the menu. Now it does one thing. Check: with a real key in the running game
- [x] **The lone weaponsmith is gone.** João: "I want the lone weapon smith room removed". That door had the old screen. The shop is now called "Shop and smith", with teeth and an anvil on its scales, and it comes a bit more often (55% instead of 45%), because it is the only place to change parts
- [x] **Throw.** João: "just a weaker version of the swing. improve it a bit". Reaches 10 m instead of 8.5, ready again after 0.5 s instead of 0.9, takes all of your own speed. Standing still it still kills nobody
- [x] **More masks grow slower**, "but not by that much": 12% more for each other mask
- [x] **Last rooms and the candle a bit harder**: second act 20% more people (was 10%), 25% tougher (was 15%), hits 20% harder (was 15%). A full candle lasts 31 s in a full street (was 34)

## 4. From the second list, things to build

- [x] **Part that goes into the sack**, João: "have some visual indicator for it, not some boring text". Pointing at one shows your sack next to the weapon, and the part drops into it. What's in the sack is seen too, and with a full sack the one that would be lost is marked red
- [x] **Selling.** João: "better interface for selling things". At the smith: a pan for teeth. Drag a part there or hold a button, the price is shown large before you let go. No more pressing twice
- [x] **The bad half of some doors**, João: "have better UI for the negative parts".
  - A red ribbon with a picture and the name when it starts
  - A small red tag with the picture stays on screen until it's over, instead of a line of red text
  - The same tag on the screen where you choose the Royal card
- [x] **Inventory**: all your numbers "like megabonk does", your level, and a way back to nothing picked
- [x] **Small sounds for kills**: a tiny bell that climbs when kills follow each other. Settings in [ting] in data/sound.toml, and "Sound of kills" on the Feel page. Nobody has listened to it yet
- [x] **Weather that changes in a run.** João: 75% of the time as in their settings, "maybe it stopps rainign, maybe the puddles accumulate a bit more, maybe the rain increases, and rarely it could happen a storm, all gets dirty". Wants reasons for why and when, and "work together with the music".
  - Changes slowly, never in the middle of a jump
  - Reasons: how deep into the run, what happens in the room, luck
  - The music goes along: quieter when it's dry, more drums in a storm
  - An option to keep it always the same
- [x] **Souls into the candle.** João: "some kind of visual indicator of the candle receiving things", "almost like souls going into the candle", brighter the more kills follow each other, "just be careful to not make it annoying". The kill streak also feeds the candle a little more

Not checked by anybody yet: how the kill bell, the rain and the storm music sound, how hard the last rooms are now, and the speed on the laptop. The moon still shines in a storm.

## 5. To think through with João

All of this is on the looks page (`looks.html`), waiting for the report. Its lines start with the short names in brackets, such as `[blaze]`.


- **Candle.** Wax for a reward. Things you only see with enough light. Burning it faster for a boost, on a button or from an item. Speed that depends on it. One way to play where it swings up and down, one that hoards it
- **Longer runs.** Now 8 to 9 minutes. 25 to 30 as difficulties you unlock, in a tree, with tougher enemies and boss, maybe more acts
- **Maps.** "have runs' order of maps be random, and have a lot more maps so each run feels unique". Order: the rooms of an act already come in a new order, but there are only 3 maps in the first act and 2 in the second, so you see them again in the same run. First more maps, then no map twice in a run. Goes together with the map editor
- **One file to download.** Everything inside the program, a tiny download, and it offers to write out data/ where you want it. Later, for giving it to others

## 6. Agreed, after the looks are settled

- **Item cards** among the level-ups: one in six, no limit, never the same twice. Firecracker String, Church Key, Paper Umbrella, Loose Tooth, Candle Stub, Marching Drum, Rooster, Rum Cake, Rope Belt, and the sugar cane juice. Not Wet Boots
- **Better second attacks** through parts: Flail Grip, Fisherman's Reel, Wrecking Ball, Coat Hook, Both Feet, Stomp. An item may give the plain version, a part the better one
- **Level-ups that aren't always the same**
- **One-handed tricks**: reloading and pumping with one hand while the other holds the candle. Notes in handoff-parts.md
- **Messages for parts** on screen: went on, into the sack, lost (`Event::Fitted`, `Stowed`, `Lost`, `Sold`, `NoRoom`)
- **One of every item side by side** in one picture
- **Portuguese** for everything, after those. Docs for modders later

## 7. Small things left

- Speed: 250 people at 150 fps on the laptop. Now 94 (34 before), everything else is over 150. speed.md
- Going into a street before it is ready stops the picture for a moment, 0.26 s here, 1.4 s on two cores
- Nobody should stand on roofs that you only reach at very high speed (the second room): check
- Sounds of the doors were never heard in the running game

## 8. Later, in this order

- The revolver, the Judges (branch `judges`), the menu as a place with fixed cameras, the map editor
- Ways to play with little movement, as rare exceptions (about 5% of builds)
- Faint rain noise, a first explanation of ramming
- **Rooms with a small boss that you choose to go into**, with better rewards (asked 23 December). Its door says who is inside and what you win
- **A second way to play the game, much further away** (asked 23 December, only a note for now): a mode that changes the core. Less shooting, more strategy: closer to Balatro, a real deck builder, maybe like the new Vampire Crawlers. Our cards, masks, parts and people should be usable in both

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
