# Untitled FPS roguelite: what is set

Only things João has decided go in this file. Proposals live in [IDEAS.md](IDEAS.md) and on the board (`board/index.html`), and move here once agreed.

Last updated: 2026-12-22, after round 5

## The game in one paragraph

A single-player FPS with roguelite and deckbuilder elements. Fights feel like Ultrakill and Doom. Power inside a run grows like Megabonk, Vampire Survivors and Balatro. Progress between runs works like Hades, with a loadout built like Black Ops 2's Pick 10.

## Goals

- Runs are quick and full of dopamine.
- Movement is easy to get OK at and hard to master. Players who master it fly through the maps.
- Every run's weapon feels different, even when you pick the same one twice.
- No clear-cut meta. Items carry small extra bonuses to balance them against each other.
- New players are never overwhelmed. Things unlock gradually.
- **Nobody needs a wiki.** Almost everything can be discovered inside the game, partly through the recipe book. The exceptions are ex-votos, and maybe some other rare items, which get an enigmatic hint on how to find them.
- **Lightweight,** so a lot of computers can run it, and **high frame rates** on the ones that can, since it's a fast FPS.
- **Controllers in mind** from the start, even with all the movement options.
- **Data-driven,** so adding items is easy and people can make mods.
- **Agents can play all of it without a window,** so lots of them can test every part of the game.

## Words

| Word | Meaning |
|---|---|
| Papangu | Who you play |
| Costume | What you wear. It sets how many pins you get and the rules |
| Pin | A loadout point |
| Candle | The small clock |
| Mask | A tome |
| Stitch | A mask's rare upgrade |
| Powder, Rig | A magazine's load, and its shape |
| Ash | The Catalyst for mutations |
| Trunk | An upgrade pack |
| Gold teeth | Money |
| The Dentist | The vault door |
| Ex-voto | A relic |
| The Fitting | The loadout screen |
| Worn, Fine, Royal, Haunted | Common, rare, legendary, cursed |

These stay plain: part, movement gear (or just gear), perk, wildcard, luck, mutation, workbench. All 40 new item names from round 4 are in.

## World and look

- **You are the papangu,** one of the masked revellers of Pernambuco's carnival. The old ones walked ahead of the Ash Wednesday procession with a whip, clearing the way, and were banned. That's why carnival here never ended.
- **The last parade.** A city made a deal: while the drums play, nobody dies. The masks grew into the faces and the parade can't stop.
- **It's always Tuesday.** Ash Wednesday never came, so the last day of carnival repeats. You die and it's Tuesday morning again. Everyone in town forgets except the people in your workshop. This replaces the tape.
- **The King of the parade** is the final boss. He is visible from minute one, on a float that is always a bit closer.
- **La Ursa,** the carnival bear and its handler, is the Thief boss.
- **The Judge** boss is a panel of literal parade judges. Kill one and their rule is gone.
- **You knock on doors.** Reward doors are the front doors of houses.
- **The hub** is the costume workshop where floats are built. Unlocks fill it up.
- Blood and bodies stay for the whole run. Once a room is over they become part of the map's model.
- **Later maps:** the meat market, the string theatre, the fairground.
- Mostly serious (2 of 5), dark (2 of 5), filthy (4 of 5), chunky shapes (4 of 5), maximum gore (5 of 5), a medium amount of story (3 of 5).
- **Look: full retro low poly.** 540 lines, few colours with dithering, light wobble, soft texture. Text, menus and the aim dot are drawn at full resolution.
- **At low candle the fog closes in,** until enemies appear at arm's length.
- One mask shape and colour per enemy type. Candle yellow only on things that help you. Blood in big flat shapes. The weapon gets the most detail. Enemies change pose 12 times a second, like puppets, but their position and the area you can hit move smoothly.
- Book, menus, map and loading screens are woodcuts, like cordel prints.
- **Cover:** the mask by candlelight.
- **Gore is useful:** slippery blood, bodies that can be ground up, thrown or jumped from.
- Camera and hit effects that other fast shooters have, such as tilting when you move sideways. Which ones, and how strong, comes from João's feel lab report.
- Maybe: frevo umbrella as the Kite, careta Sprinters, frevo that follows your speed.

## Scope

- **First version:** a single map and a single run.
- **Build order:** grey room (movement, whip and shotgun, no systems), then a candle test (Reveller, Sprinter, Spitter, candle, level-ups, the Neighbour), then one full run.
- **Later:** meta-progression across new maps, with Hades-style discovery, and more game modes: Boss night and Open fair, maybe One candle.

## Movement

Height turns into speed, and speed turns into height.

| Input | What happens |
|---|---|
| Slide on the ground | Small boost, then low friction |
| Jump | Horizontal speed is kept |
| Jump out of a slide | Higher jump |
| Slide in the air | Slam: you drop fast |
| Land holding slide | Part of the fall becomes forward speed |
| Press slide again as you land | All of the fall becomes forward speed |
| Jump as you land | The fall becomes height |

Supporting rules:

- The slide boost only works below a certain speed.
- There is a soft speed cap: you can always go faster, but each gain is smaller.
- Slopes speed you up and launch you.
- Slamming onto an enemy bounces you.
- Air control is simple: you steer towards where you look, with no speed gain.
- Slightly early or late jumps still count.

### Movement gear

- **The 10 launch pieces:** Meat Hook (Hook), False Step (Dash), Dead Man's Leap (Double jump), Greased Soles (Skates), Cat Nails (Wall claws), Thin Blood (Ghost step), Coffin Springs (Pogo), Flayed Kite (Kite), Bone Stilts (tall, can't slide, slams twice as hard) and Pallbearers (Crowd surf, enemies carry you).
- Maybe later: Bone rail, Heart in a jar, Ballast.
- Each has a passive bonus as well as its action. The stronger the action, the smaller the bonus.
- A few pieces can be exceptions that aren't really about movement, such as one that gives max health. They should stay rare.

### Controls

| Action | Keyboard and mouse | Controller (Xbox names) |
|---|---|---|
| Move, look | WASD, mouse | Sticks |
| Attack, second attack | Left click, right click | RT, LT |
| Jump | Space | RB, and A |
| Slide, slam | Left Ctrl | LB |
| Gear | Left Shift | L3, and B |
| Second gear | Q | B |
| Reload | R | X |
| Take, knock | E | X |
| Book | Tab | View |
| Level-up cards | 1, 2, 3 | D-pad left, up, right |

- Only Meat Hook, False Step and Thin Blood use the Gear button. The other seven change what jump and slide do.
- If two pieces want the same input, the second moves to the Gear button.
- Attack and slide stay held for about 0.15 s after letting go.
- Aim slows near enemies and never snaps. Landing timing is the same on every device. Perfect landings rumble.
- Back buttons and gyro through Steam. Every button can be changed.
- Maybe: a button to ask what anything is (F, or Y).

## Maps

- Ultrakill-style levels, mixed with more open segments and maybe some fully open maps later.
- **First map:** a chain of closed arenas joined by movement routes, with wide-open pockets.

## Inside a run

- You get stronger by **killing more**. Kills are not graded or worth different amounts.
- **Two clocks.** A small one that drains and that kills refill, and a big one of **about 20 minutes** that ends with the King. Winning removes the big one: that's **endless mode**.
- **The small clock is a candle on your weapon,** never a number to track.
- **At zero, the Neighbour comes for you:** the only bare face in the game, who can't be killed and walks through anything. It leaves once you've bought enough time.
- Fairness rules: double refill when nearly out, paused at doors and on routes, drains faster each act, overflow becomes money, bosses refill it as they lose health. Maybe: tougher enemies refill more.
- **Level-ups offer 1 of 3 choices** on screen, as in Megabonk. Mostly normal weapon upgrades of different rarities, and rarely a tome if there's an empty slot. To be tried before anything automatic. Everything pauses while you choose. All 15 normal upgrades from round 4 are in.
- **Luck** is one stat for level-ups, doors and stalls. It comes from level-ups, a perk, a cursed door that lends it, and The Cheat mask. No protection against bad streaks. Maybe: black cats.
- **Three acts, then the King.** Going on after him is described below.
- Health comes from aggression.
- **Doors show their reward.** Kinds: Part, Magazine, Inscription, Vault (money), Workbench, Double door (miniboss with two rewards), Cursed door, and Tome (new tomes if you have a slot, and tome upgrades). Maybe: Training, Gear upgrade.
- **Rarer means stranger,** not just bigger numbers. Applies across the game.
- A stall on the route sells tomes for money you would otherwise take home.

### After the King

A second parade, with ash falling. A normal run stays around 20 minutes, and only a build that deserves it goes further.

- No big clock. The candle burns twice as fast.
- Enemies get about 20% tougher every chamber and rewards about 25% bigger. Both add up on themselves.
- **An exit every three chambers.** Pass it and it closes behind you.
- The King drops a second Ash, so a second mutation is possible.
- No more Worn level-ups.
- Each exit you refuse gives all enemies the power of one of your masks.
- Every six chambers, two bosses return together.
- Haunted items get common, and two ex-votos exist nowhere else.
- The ash gets deeper and the colours leave, so you see how far you are.

### Weapon

- One per run.
- **First six:** whip (the default), shotgun, facão, gauntlets, war hammer, revolver. Each melee weapon has a way to hit at range. The facão is the katana with a new name and the same parts.
- **The whip:** a crack in a straight line, 8 metres long. The last metre does triple damage and it's weak up close. The second attack catches an enemy by the leg, and letting go trips them into whoever is behind. Cracking the floor while falling gives a small hop. It teaches distance.
- **Later:** nailgun, bow, saw launcher, throwing knives, chain scythe, minigun, flamethrower, cannon. Maybe: rocket launcher, railgun, disc.
- **Parts** are unique to one weapon, with rarities. **At most 3 per weapon.** The loadout can raise that, and so can a very rare item found in a run.
  - Each part fits a place on the weapon. The number of places, and of parts per place, is different for every weapon. Movement parts may exclude each other on one weapon and stack on another.
  - **Everyone has a sack** for 3 parts that don't fit. Swap them at a workbench and after each boss.
  - **Secret parts:** Thirteenth Shell, Second Mouth, Same Face, Nameless, Heavy Heart, Applause from Below, The Drum, Gallows. The book shows an outline and a hint.
  - **Pivot items,** at most one per run: Third Arm, Black Powder, The Understudy, Cut Strings, Crown of Teeth, Stage Fright, Rewound.
  - **Shotgun in:** Kickback, Reverse Choke, Long Tom, Both Barrels, Loose Screw, Widow Maker, Spur, Meat Grinder, Hair Trigger, Brass Horn, Nail Bag, Ejector Seat, Skid Plate. Maybe: Rubber Shot, Bruiser.
  - **Whip in** (handle 5, cord 6, tip 4; movement parts in handle and cord work together): Riding Crop, Spinning Top, Lamp Post, Drover's Cord, Three Tails, Skipping Rope, Tailwhip, Bell Cord, Wet Leather, Fish Hooks, Needle, Lasso, Faster Than Sound. Secret: The Endless Cord, Old Grudge. Maybe: Horse Breaker.
  - **Revolver:** still needs its parts.
  - **Facão in:** Crescent, Bone Saw, Falling Star, Return to Sender, Open Wound, Quiet Blade, Shadow Hand, Draw Cut, Headsman, Long Step, Pendulum, Red Thread, Wind Cutter, Paper Charm. Maybe: Needlepoint.
  - **Gauntlets in:** Bowling, Brass, Clap, Uppercut, Winch, Piston, Bare Bones, Too Many Hands, Pickpocket, Slingshot, Handstand, One-Two, Tug of War. Maybe: Grab, Borrowed Face.
  - **War hammer in:** Meteor, Church Bell, Tenderiser, Nail Head, Pole Vault, Long Handle, Homecoming, Unpaid Debt, Wrecking Swing, Hot Iron, Gravedirt, Weather Vane, Hollow Head. Maybe: Aftershock, Loose Neck.
- **Magazines** are a shape plus a load, and affect every shot.
  - Shared shapes: Drum, Stump (Stub), Garland (Belt), Twin. Only some families: Trumpet (shotgun), Crescendo and Streamer (automatics), Loaded Die (revolver), Dead Weight, Bandages and Open Hand (gauntlets), Anvil and Two-Faced (hammer), Knots (whip).
  - Shared loads: Cinder (Ember), Live Wire (Spark), Lodestone (Magnet), Thunder (Quake), Leech, Rot. Only some families: Confetti (shotgun), Rust (blades), Knell (blunt), Evil Eye (automatics).
  - Glass is now Thin Skin (blades): double damage, and you take 50% more from every hit.
  - Families don't have to match. Some weapons have exclusive types, and some have more types than others, as long as it's balanced.
- Every upgrade changes the physical model.
- **Mutations** are late-game and must feel very strong, because they cost 3 loadout points and only come near the end: find the recipe page, equip a Catalyst in the loadout, collect the parts, mutate at a bench. One can appear late in act 2, from the second boss on, for those who rush it. The recipe parts are absorbed, which frees their places.
  - In: Event Horizon and Brood Mother (shotgun), Constellation and Tax Collector (facão), Right of Way and Carousel (whip), Puppeteer and Applause (gauntlets), Cathedral and Sinkhole (hammer), all at the full strength described in round 4. Also Power Grid, Everywhere. Maybe: Helicopter, Full House.

### Tomes, which are masks

- They are masks you hang from your belt. They grow and get uglier as they level.
- They level up by doing the thing they are about.
- The base effect scales with the tome's level.
- Each also has 2 slots for rarer, random upgrades that have no levels and do more unusual things.
- **Everyone has one slot by default.** More are bought in the loadout, cheaper in bulk, and can start with a tome you choose. The rest come from tome doors, the stall and, rarely, level-ups.
- Carrying more tomes makes a specific upgrade less likely to appear. Carrying fewer makes it more likely and leaves points for other things. Zero tomes is a valid choice.
- **Ways past six:** Walking Shelf (wildcard), Binding (fuse two at the workbench), Cursed slot (costs max health), Seventh Seal (ex-voto).
- **A mask door reads your belt.** With an empty slot: two masks and one stitch. Without one: three stitches.
- **Graduation is between runs:** a finished mask hangs on the wall and gains a second face, with a different base effect to choose from.
- **In:** The Buzzard (Falcon), The Eel (Snake), The Fallen (Comet), The Toothless (Miser), The Cheat (Gambler), The Porcelain Bride (Glass Heart), The Butcher, The Beggar (Empty Hand), The Runaway (Tailwind). Maybe: Metronome, Undertaker, Mirror.

## Before a run: the loadout

The screen is called **The Fitting**.

- 10 points, and everything costs points: weapon, movement gear, perks, starting parts, tomes, bans and wildcards.
- Wildcards break a loadout rule.
- Upgrade packs decide what can appear in the run.
- Everyone has all 10 points from the start. Unspent points become rerolls.
- The heart of any build costs 6 points or less. Leaving a category empty gives something back. Points 11 and 12 come after winning, each with a handicap.
- **The line:** if it changes the rules of the run, you must bring it. If it makes you stronger, you can find it. If it would turn your build upside down, you can only find it.
- Point costs must never make a kind of build too hard to put together.
- **Perks in:** Not Yet (Second Wind), Soft Knees (Soft Landing), Magpie (Collector), Take a Bow (Showoff), First in Line (Early Bird), Swallowed Teeth (Insurance), Empty Pockets (Light Bag), Born on Tuesday (luck). Maybe: Window Shopper, Grudge.
- **Perks have a second level** for 2 more pins, each behind a lock that teaches the perk:

| Perk | Level 1 | Level 2 | Unlocked by |
|---|---|---|---|
| Born on Tuesday (1) | Start with 20 luck | Start with 45, and one level-up per act always has a Royal card | Seeing three Royal cards in one run |
| Not Yet (2) | The first time you'd die, 5 seconds to make a kill and live | Once per act | Saving yourself with it five times |
| Soft Knees (1) | More generous perfect landings. Off in time trials | Perfect landings also feed the candle a little | 100 perfect landings in one run |
| Magpie (2) | The first part of each act offers 5 choices | You take two of them | Filling your sack |
| Take a Bow (2) | Enemies drop no health. Perfect landings heal you | Healing past your maximum becomes a shield | Beating a boss healing only this way |
| First in Line (1) | The first door of each act has a second reward | So does the first door after each exit you refuse | Opening the first door of an act within 20 seconds |
| Swallowed Teeth (1) | Keep 20% more teeth when you die | Next run your old body has the rest | Dying with 500 teeth |
| Empty Pockets (1) | Faster the fewer teeth you carry | With none, no speed cap | Winning without a tooth |

- **Wildcards in:** Two Gears, Akimbo, Gunsmith, Deep Ink, All In, Walking Shelf, One Road, Origami, Short Candle, Loose Change, Familiar Face.
- **Unlocking:** playing makes something available, then money buys it. Order: gear (reach boss 1), perks (beat boss 1), tome slots (a tome at level 8), starting parts (fill a weapon), exit perks (leave with money), wildcards (now earned by winning with a costume), the book's mutation chapter (find a mutation bench), chosen difficulty (win).

### Costumes (late in the game)

- **There is one papangu, and what changes is the costume.** It changes the number of points and even what can be used.
- **Eleven:** The Bedsheet (10, the default, no special rules), The Frevo Costume (9, two gears, one mask slot), The Butcher's Apron (10, melee only, a fourth part), The Shared Sheet (8, two weapons), The Mask Maker's Coat (10, two strong masks), The King's Livery (12, double money, no exits), The Bear Suit (10, money is health, gauntlets only), No Costume (15, no masks, always hunted), The Penitent's Hood (14, one card per level-up), The Paper Costume (13, a third of the health), The Widow's Dress (14, half a candle).
- **Each costume teaches a wildcard.** Win with it and any costume can use that wildcard.
  - Frevo: Two Gears. Butcher's Apron: Gunsmith. Shared Sheet: Akimbo. Mask Maker's Coat: Deep Ink. King's Livery: All In.
  - Bear Suit: Loose Change (teeth heal a little). No Costume: Familiar Face (each room ignores you until your first attack).
  - Penitent's Hood: One Road (one card, never Worn). Paper Costume: Origami (2 s of double speed when hit). Widow's Dress: Short Candle (half the size, kills refill twice as much).
  - Walking Shelf comes from hanging your first finished mask instead.
- **Hidden.** Nothing hints that more exist. The first is found in a house that's already open, where someone talks to you. If it hasn't happened by run ten, it's guaranteed.
- The person asks a small favour, hands over their costume and moves into the workshop. A covered mirror there is where you change. After the first, the book opens a page for the others.

## Between runs

- **Money** feeds meta-progression. It unlocks options, not raw power.
- **Exit after each boss:** leave with everything, or push on. Dying keeps only part of it.
- **Weapon mastery:** some items unlock by doing specific things.
- **The book** is yours from the start and fills itself in: blanks you can see, reactions written down, pages you can pin, one useful line after each death. Its mutation chapter is an unlock. Found items can be tested in the workshop.
- **Ex-votos** (relics): rare finds that only count if you get out alive. They open maps and story. Their hint is a verse, and the workshop sells a plainer one. Near one, one drum plays off beat. First two: The Unwashed Bowl, The Dumb Bell. Maybe: The Spare Face.
- **Hub as a movement playground,** with time trials.
- Chosen difficulty after a win, and a daily run. Maybe: recurring characters.

## Enemies and bosses

- **Most enemies are normal.** Each room has one or two special types at most.
- **Normal enemies:** Reveller, Sprinter, Spitter, Big Head, Crawler, Stilt walker, Thrower, Knot (several people sharing one costume).
- **Special types in:** Shield, Flyer, Leech, Totem, Couple. Maybe: Sniper, Bomber.
- Each special type tests something about your movement and can be used to your advantage.
- Each boss changes a rule. **In:** The Judge, The Tide, The Thief, The Crowd, The Landlord. Maybe: The Twin.

## Technology

- **Rust and raylib.**
- **One set of rules, several frontends.** `crates/sim` holds every rule and knows nothing about windows. The raylib game is one frontend. The headless one is another: JSON in and out, many games side by side, as fast as the computer allows. See [docs/HEADLESS.md](docs/HEADLESS.md).
- **Everything that isn't a rule is data.** Weapons, enemies, maps and numbers are text files, and mods are folders laid on top. See [docs/DATA.md](docs/DATA.md).
- The rules run 120 times a second for everyone, and the same inputs always give the same game. Recordings and ghosts rely on that.
- **Minimum:** 60 fps at 720p on built-in graphics from around 2013. Under 300 MB.
- **Fast computers aren't held back:** no frame cap, the camera turns every frame without waiting for the rules, and the view goes up to 120 degrees.
- Maybe: 60 enemies at once, a single real shadow light.

## Rejected, don't propose again

- Score, multipliers, kill hands and style points
- Setting the order of individual rounds in the magazine
- Worlds: living weapons, debt casino, deadly TV show, dead god, strip crew, storm looters, lost property, burning library, twenty-minute spring, long fall
- Gear: Gravity flip, Trade places, Burrow, Freeze frame, Sled, Twin doors
- Worlds: drowned fair, wax procession, dark ride
- Gear: Blast tether, Paint tin, Passenger, Tightrope, Firecrackers, Pocket float
- Graduation, loose pages and the endless shelf as ways past six tomes
- Slow burn mode
- Doors: Course, Unmarked. Also skipping rooms
- The Loan perk, the Collector enemy, extra money for unused items
- The TV station, bad streak protection, the Bare Chest load
- Names for the game: Abre-Alas, Make Way, Relho, The Last Parade, Rewind the Parade, Keep the Drums Playing, Wick
- The Rented Suit costume, the Tamer part, and in the endless part the Neighbour that never leaves and curses for staying
- The tape as the story
- Looks: clean papier-mâché, woodcut and stage lights for the 3D world

## Not decided yet

- The name and the line under it. Leading: Figure of Death or Cinzas, with "Somebody has to bring Wednesday." or "Nobody dies tonight."
- Which camera, weapon and hit effects stay (feel lab report)
- Bosses, enemies and the first map in detail (round 6)
- The revolver's parts
- **Backlog:** a second level for other things you pin, not only perks. João likes the idea, but later

## Decision log

| Date | Decision |
|---|---|
| 2026-12-22 | First version, taken from João's original pitch |
| 2026-12-22 | Round 1: movement loop, loadout, tome structure, parts and magazines, doors, money and mastery agreed. Score system, ordered rounds and four themes rejected |
| 2026-12-22 | Round 2: dark carnival, crunchy retro look, kills buy time, shape plus load magazines, first four weapons, seven pieces of gear, exits after bosses agreed. Six worlds and six pieces of gear rejected |
| 2026-12-22 | Round 3: parade and tape joined as the world, two clocks, 3 parts per weapon, all 10 gear pieces, normal enemies, tome sources, 1-of-3 level-ups. Tome doors came back and automatic level-ups were set aside |
| 2026-12-22 | During round 4: papangus as the main theme, low poly but modern, discoverable without a wiki, lightweight, controllers in mind, hidden costumes for late game. Leaning to Rust and raylib |
| 2026-12-22 | Round 4: you are the papangu, eight costumes that teach wildcards, full retro look (the modern low poly idea lost), the Neighbour, candle on the weapon, the book, controls, luck, new parts, names, Rust and raylib. Tape on hold |
| 2026-12-22 | Round 5: three acts and then an endless ash parade, six first weapons with the whip as default, facão instead of katana, three more costumes, two-level perks, always Tuesday instead of the tape, fog at low candle, final retro settings. Data-driven and playable by agents became goals. Name left open |
| 2026-12-22 | While building the grey room: raylib is only one of the frontends, and the headless one speaks JSON |
