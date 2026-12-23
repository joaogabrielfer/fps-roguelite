# To do

Everything asked for and not finished. What's done moves down until it has been played. `plan.html` (published as an artifact, João marks it and pastes a report) says in which order, and what is proposed for each.

## How to read this

`[x]` built and checked, `[~]` being built, `[ ]` not started. "João" lines are what was asked, in their words. "Check" is how to know it works.

## 1. What wasn't working (plan report, 2026-12-22)

- [x] **Inventory with the mouse.** João: "it is not working for me". The mouse was put back in the middle of the window in every picture. Checked with a real, simulated mouse in the running game
- [x] **Cane Field.** João: "it is just empty after the cane plantation stops. fix this somehow, be inteligent".
  - Cane that goes on to the horizon over low hills, a dirt road, a sugar mill with a chimney, a chapel, palms, a few lit houses, all dark so the stall and the forge stay the brightest
  - Check: pictures from the ground, from the hills and from a jump, no edge visible, benchmark not slower
- [x] **Parts and the sack.** A part goes straight on the weapon if its place is empty, and into the sack if it's taken. One exception: with 3 parts on, a new one also goes into the sack, because João's rule is 3 parts at most. João: right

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

## 5. From the looks report (23 December), nothing of it built

**João: "Don't edit any code now".** Wait for the FITTING REPORT and a clear go. The page is `fitting.html`, and the ids in brackets are its questions. In João's order:

- [ ] **Into the sack**, "instead of having written into your sack": a sewn patch of a sack with an arrow while you point at the part, an animation when it goes in, and a sound `[s-sack]`
- [ ] **Items as cards**: print on its side, the real thing hanging off it like a charm on a keychain, as a 3D model. Three kinds, all called items: item, rare item, one-of-a-kind item `[i-hang] [i-up] [i-kinds] [i-rare] [i-one]`
- [ ] **What hurts you**: the red strip shrinks to a small patch with only the picture once you've chosen. The full text is in the inventory `[s-patch]`
- [ ] **Question mark room**: plain and red, no sign that somebody is in there. Can be used for other things later, such as ash `[s-ask] [x-ash]`
- [ ] **Perks shine**: the metal behind the picture reflects. Seen on the page, moves with the mouse
- [ ] **The Fitting** with pins on cloth. Pins are the points, perks are what you buy. All tables are in DESIGN.md. Open: `[f-right] [f-prices] [f-trunk] [f-needle]`
- [ ] **What you don't have yet** stays a dark shape in menus
- [ ] **The candle is speed**: how much is left decides your top speed, "40 to 6, we iterate on this" `[c-speed]`
- [ ] **Burn it on purpose**: a button for everyone, gives running speed and acceleration, not faster hits. Gear makes it better. A nice effect `[c-button] [c-burn] [c-look] [c-gear]`
- [ ] **Things you only see with enough light**, and **wax as a reward** behind a door
- [ ] **Bellows, Second Wick, Snuffer** as items. Snuffer: the Neighbour doesn't come in its 3 seconds
- [ ] **Two ways to play with the candle**: one that swings up and down, one that saves up
- [ ] **20 minutes from the first run on.** After the first win +5, then +10, both obligatory and with everything getting tougher, then a tree of handicaps like heat in Hades with straight parts and a few ready-made runs `[r-night] [r-ten] [r-pay] [r-ready]`
- [ ] **The third act**, "the next large thing". Needs the Avenue, two bosses and the King
- [ ] **Maps**: by hand first, then variants, Cemetery Hill first. The same map twice in a run is fine if it looks different
- [ ] **Small bosses**: at most one in each act. Its door says who is inside and what you win
- [ ] **A boss who just walks by**
- [ ] **Weather**: splashes as sprites when it rains more, clouds in front of the moon in a storm, dirty water on the walls, soft lightning far away, longer slides on wet ground. How often it changes stays as it is
- [ ] **Slow builds that still move**, 5 of 100. Nothing for standing still `[w-*]`
- [ ] **Your numbers in the inventory**: too big now. A paper tucked away at the edge of the screen, only icons and percentages. Pointing at it, going right past the masks or a button opens it, with a nice sound `[s-paper]`
- [ ] **The revolver** and its parts `[v-*]`

Order to build, proposed `[o-order]`: the small screens and weather, item cards, candle, revolver, full nights, the Fitting.

Maybe later: one single file to download, a tall candle that also hits harder.

Said to be good: sack while you choose, selling, red strip, Cane Field, shop and smith in one, the table and the console. A fourth part goes into the sack: right.

Built and not played by João yet: light flying into the candle, the bell for kills, rain and the band in a storm, the better throw, the harder last rooms with the shorter candle.

## 6. Agreed, after the looks are settled

- **Item cards** among the level-ups (look: section 5): one in six, no limit, never the same twice. Firecracker String, Church Key, Paper Umbrella, Loose Tooth, Candle Stub, Marching Drum, Rooster, Rum Cake, Rope Belt, and the sugar cane juice. Not Wet Boots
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

- The Judges (branch `judges`), the menu as a place with fixed cameras, the map editor
- Faint rain noise, a first explanation of ramming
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
