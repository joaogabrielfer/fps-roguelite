# Untitled FPS roguelite: what is set

Only things João has decided go in this file. Proposals live in [IDEAS.md](IDEAS.md) and on the board (`board/index.html`), and move here once agreed.

Last updated: 2026-12-23, after João's report on the plan and the list that came with it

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
- **Inspired by real carnival, not a copy of it.** Enemies and bosses can bend the traditions they come from.
- **A maracatu is seen, never fought.** Now and then one crosses the end of the street. The enemies step aside, and it's the one parade that isn't cursed.
- **The King of the parade** is the final boss. He is visible from minute one, on a float that is always a bit closer.
- **You knock on doors.** Reward doors are the front doors of houses.
- **The hub** is the costume workshop where floats are built. Unlocks fill it up.
- Blood and bodies stay for the whole run. Once a room is over they become part of the map's model.
- **Later maps:** the meat market, the string theatre, the fairground.
- Mostly serious (2 of 5), dark (2 of 5), filthy (4 of 5), chunky shapes (4 of 5), maximum gore (5 of 5), a medium amount of story (3 of 5).
- **Look: full retro low poly, and dirty.** Few lines, few levels of brightness with dithering, soot and stains on everything. Text, menus and the aim dot are drawn at full resolution.
- **The picture has its own options in the menu,** like the feel lab: size of the texture dots, dirt, number of lines, colours, screen effects and fonts. The fonts should feel retro, never like a default.
- **Nothing shakes or crawls when you move.** Dirt is part of the surface and stays where it is. Patterns never overlap. Lamps, the moon and shadows are worked out once per room.
- **At low candle the fog closes in,** until enemies appear at arm's length.
- One mask shape and colour per enemy type. Candle yellow only on things that help you. Blood in big flat shapes. The weapon gets the most detail. Enemies change pose 12 times a second, like puppets, but their position and the area you can hit move smoothly.
- Book, menus, map and loading screens are woodcuts, like cordel prints. They should look made by hand and with care, not like simple boxes.
- **Cover:** the mask by candlelight.
- **Gore is useful:** slippery blood, bodies that can be ground up, thrown or jumped from.
- **Damage numbers** pop up where you hit, for the joy of it. They look painted by hand, never like a default font. The lettering is an option.
- **Level-up cards are objects,** like the arcana in Balatro: they fall face down, turn over, tilt to the mouse, and rare ones shine. Each has its own scene.
- **The weather changes during a run,** with a good reason each time. About 75% of the time it's João's own picture settings. Otherwise the rain stops, the puddles grow or it rains more, and rarely there's a storm that makes everything dirty. It goes with where you are in the run, what's around you and the music. Never overdone.
- **The rain can be heard,** very faintly.
- **What you don't know yet shows a question mark,** like the door of someone new or of a costume.
- **Kills have a small sound of their own,** quiet and never tiring.
- **Sounds are real recordings,** mixed for the game. A band plays some streets away, louder with the crowd and slower when your candle goes.
- Camera and hit effects that other fast shooters have, such as tilting when you move sideways. The picks are under Feel.
- Maybe: frevo umbrella as the Kite, careta Latecomers, frevo that follows your speed.

## Scope

- **First version:** a single map and a single run.
- **Build order:** grey room (movement, whip and shotgun, no systems), then a candle test (Reveller, Latecomer and Fire-Eater in the Bandstand and the Clothesline Yard, with candle, level-ups and the Neighbour), then one full run. The candle test asks one thing: do you want one more go?
- **Photo mode, early,** to film the game while it's being made, and later for a trailer.
- **Many more maps, in a random order,** so every run feels like its own.
- **Later, a map editor,** so maps are quicker to make and there can be more of them, and more different ones.
- **What you carry, when you pause:** every perk, weapon and find of this run, next to a 3D model of your character. A first version is in the game, on Tab.
- **Later:** meta-progression across new maps, with Hades-style discovery, and more game modes: Boss night and Open fair, maybe One candle.
- **Later, one file to give away.** All the defaults and pictures are inside a small program. It asks where to put `data/` for those who want to change things.
- **Far away, only a note:** a mode that changes the core of the game, more strategy and deck building, closer to Balatro.
- **Portuguese** comes after the item cards, the hands, the messages and the pictures. Docs for modders after that.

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
- **A landing only pays for height you really fell.** Tapping slam on tiny hops gives nothing.
- **Slow enough to always know where you are.** The first speeds were too much.
- **No single best trick.** Slamming your own hop again and again wears off, down to about a third. Falling from somewhere higher, a real slide, an enemy or an awning makes it count in full again.
- **Speed comes from several places,** not only from slam and jump: long slides, jumping out of a slide, and kicking off walls (jump against one in the air, once per wall until you land).
- **Ram people.** Sliding or landing into them at speed knocks them into each other. Whoever flies hurts everyone they hit, and themselves, more the faster they go. Those they hit fly on. Kills like that feed the candle more.

### Feel

Picked in the feel lab. All of it can be changed in the menu.

| Strong | Light or simple | Off |
|---|---|---|
| Tilt when you move sideways, and when you turn | View widens a little with speed, light speed lines | Nod on jumps |
| Camera snaps down in a slide | Light head bob and light shaking | |
| Springy dip on landing | Weapon trails behind the camera, swings as you run, turns sideways in a slide | |
| Slam rattles the camera | Kick on both weapon and view | |
| Absurd amounts of blood | Whip drawn as a rope | |
| The game stops for an instant on kills | A cross when you hit, and enemies flash and flinch | |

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
- **First map:** a town on a hill. A chain of closed arenas joined by movement routes, with wide-open pockets. You enter by the water and the parade is at the top, with the King's float climbing the other side.
- **Handmade rooms in a new order.** Each act picks from its own rooms, and each room has a few variants, such as a blocked stair or no lamps. You learn rooms, not routes. It needs about six per act.
- **Four heights for every map:** 1.4 m is a normal jump, 2.8 m a jump out of a slide, 6.4 m a perfect slam and jump, 10.4 m two of them in a row.

| | Rooms |
|---|---|
| Low Town | The Bandstand (first room of the game), The Fish Quay, Clothesline Yard (awnings bounce you up, sheets hide enemies) |
| Open, after act 1 | The Cane Field, with the stall |
| The Slopes | The Long Stairs, The Church Roof (slam on the bell to stun everyone), Three Terraces |
| Open, after act 2 | Cemetery Hill, where the open house can be |
| The Avenue | The Float Shed, The Stands, The Club |

**Between rooms:** Rooftops, The big slope, The runaway cart, Awnings. Ten to fifteen seconds each, candle paused, nobody in the way.

## Inside a run

- You get stronger by **killing more**. Kills are not graded or worth different amounts.
- **Two clocks.** A small one that drains and that kills refill, and a big one of **about 20 minutes** that ends with the King. Winning removes the big one: that's **endless mode**.
- **The small clock is a candle on your weapon,** never a number to track. It visibly shrinks and grows, in a cage whose lowest quarter is red. In that quarter its light drops a lot and beats like a heart.
- **It burns with the crowd:** the more enemies are alive, the faster. An empty street hardly costs anything. Rooms get more enemies as you go.
- **The Neighbour costs health** and then leaves for a while, instead of ending the run at once. Candle and health should both matter.
- **New things are explained the first time,** and the game waits while you read. It can be turned off.
- **At zero, the Neighbour comes for you:** the only bare face in the game, who can't be killed and walks through anything. It leaves once you've bought enough time.
- Fairness rules: double refill when nearly out, paused at doors and on routes, drains faster each act, overflow becomes money, bosses refill it as they lose health. Maybe: tougher enemies refill more.
- **The candle matters more than it did.** A tiny bit harder, never annoying. Light from the people you kill flies into it, brighter while kills follow each other, and a streak feeds it a little more. More ways to use it are being chosen, see [Not decided yet](#not-decided-yet).
- **Longer runs are wanted:** 25 to 30 minutes as you get better, through difficulties and handicaps you open in a tree, each adding some minutes. More enemies, tougher bosses, maybe more acts. The end of the game is harder.
- **Rooms with a miniboss are optional** and pay better.
- **Level-ups offer 1 of 3 choices** on screen, as in Megabonk. Mostly normal weapon upgrades of different rarities, and rarely a tome if there's an empty slot. To be tried before anything automatic. Everything pauses while you choose. All 15 normal upgrades from round 4 are in.
- **Luck** is one stat for level-ups, doors and stalls. It comes from level-ups, a perk, a cursed door that lends it, and The Cheat mask. No protection against bad streaks. Maybe: black cats.
- **As many rooms as you manage.** Bosses come at set minutes and the King at 20, so being fast earns more doors. Enemies get tougher per room, never per minute.
- **A room is over when everyone is dead.** The last three walk to you, so you never search.
- **Three acts, then the King.** Going on after him is described below.
- Health comes from aggression.
- **Doors show their reward.** Kinds: Part, Magazine, Inscription, Vault (money), Workbench, Double door (miniboss with two rewards), Cursed door, and Tome (new tomes if you have a slot, and tome upgrades). Maybe: Training, Gear upgrade.
- **Item cards** come up among the level-ups, about one time in six. They look like family but clearly another kind. You can have any number, and never the same one twice. First ones: Firecracker String, Church Key, Paper Umbrella, Loose Tooth, Candle Stub, Marching Drum, Rooster, Rum Cake, Rope Belt. The sugar cane juice (caldo de cana) and things like it are items too.
- **Not too many kinds of powerups.** Before a new kind is added, it has to fit one that exists. Pivot items may become rare special items, next to ex-votos.
- **What a door costs you** is shown in red, with its picture, before you go in, when it starts and while it lasts.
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
- **The whip:** a crack in a straight line, 9 metres long. The last three metres hurt two and a half times as much and also hurt everyone next to the one you hit, and the crosshair shows when someone is in them. It's weak up close. The second attack catches an enemy. How fast they fly afterwards decides how much it hurts them and whoever they hit, so speed takes out a row and standing still doesn't kill. What you do with them is still being tried, see [Not decided yet](#not-decided-yet). Cracking the floor while falling gives a small hop. It teaches distance.
- **Second attacks that stay:** all three of the whip (*swing* them through the crowd and let go, *yank* so you fly at each other, *throw*), and only the *kick* of the shotgun. The firework and the shove with the stock go.
  - The whip starts with the *throw*. It's more than a weak swing.
  - **Parts and item cards bring another one.** An item brings the plain version, a part brings a better one with something extra. Agreed: Flail Grip (swing), Fisherman's Reel (yank), Wrecking Ball, and for the shotgun Coat Hook, Both Feet and Stomp.
  - Which one is on can always be seen, small.
- **Later:** nailgun, bow, saw launcher, throwing knives, chain scythe, minigun, flamethrower, cannon. Maybe: rocket launcher, railgun, disc.
- **Parts** are unique to one weapon, with rarities. **At most 3 per weapon.** The loadout can raise that, and so can a very rare item found in a run.
  - Each part fits a place on the weapon. The number of places, and of parts per place, is different for every weapon. Movement parts may exclude each other on one weapon and stack on another.
  - **Everyone has a sack** for 3 parts. A new part goes straight on if its place is empty. If something is already there, it goes into the sack, and only the weaponsmith swaps them. You see the sack while you choose, and what would fall out of it.
  - **The weaponsmith stands in the shop.** There's no room with only a weaponsmith. He also buys parts.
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
- They level up by doing the thing they are about. Each other mask you wear makes them a little slower, not much.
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
- **The hub is the menu, not a place you walk around in.** It's a real 3D room, the workshop, seen by fixed cameras. You only control the menu, and each part of it has its own camera and puts your character somewhere else, like at the bench for the weapon. The menu is what matters, the room shows off around it.
- **The first time you open the game you run to the workshop.** That run is the tutorial. When you arrive, the hub begins.
- **Time trials.** They were going to be in the hub. Where they go now is open.
- Chosen difficulty after a win, and a daily run. Maybe: recurring characters.

## Enemies and bosses

- **Most enemies are normal.** Each room has one or two special types at most.
- Each special type tests something about your movement and can be used to your advantage.

### Normal enemies

| Enemy | What they do | What you can do with it |
|---|---|---|
| Reveller | Walks at you and claws. More than half of any room | Anything. It falls apart where you hit it |
| Latecomer | Runs in a straight line, no brakes | They come in rows. Step aside and they hit each other |
| Fire-Eater | Takes a breath you can hear, then blows a slow ball of fire in a high curve | Hit them during the breath and they burst |
| Big Head | Slow, headbutts | The best thing to bounce on. Three slams and the head comes off, to throw |
| Underfoot | Low, grabs your ankle and ends your slide | Slide over it for a little speed |
| Stilt Walker | Stabs from above, steps over walls | Trip it. It falls the way you pull and crushes whoever is there |
| Good Arm | Throws wax balls, bottles, then its own arm | Hit everything back. Out of arms, it runs |
| Huddle | Three people in one costume, hits in threes | Splits into three: more kills, more candle |

### Special types

| Type | What they do | What you can do with it |
|---|---|---|
| Front Door | Carries a door that stops everything | Land on it and it's a ramp |
| Paper Bird | Circles, and dives when you stand still | Bounce on it to get your gear back |
| Hugger | Jumps on your back and drinks the candle | Slam to get it off: a big refill |
| Standard-Bearer | Nobody near the banner can die | Pull it down and everyone near gets faster, you too |
| The Newlyweds | Joined by a veil that cuts. Kill both within 2 s | Drag one and the veil does the work |
| The Balcony | Aims from a window | Its shots go through others. The window is a way in |
| Short Fuse | Runs in covered in firecrackers | Kick it back into the crowd |
| The Trombone | Everyone attacks on its beat, and faster | You know exactly when |
| The Sweeper | Cleans up blood, bodies and teeth | Kill it and everything comes back out |

### Rules for every enemy

- One sound and one pose before every attack, at least half a second before.
- At most three attack at once.
- They cut you off: they run and aim at where you'll be if you keep going like that, circles too. Changing what you do after the warning is what saves you.
- Whatever hurts you is red or pink. Yellow only helps.
- Health comes in whole hits. A damage bonus should save a hit on somebody.
- Tougher means dressed up: each act adds a layer, and each layer does something new.

### Bosses

Two on the way, then the King.

| Boss | The rule it changes | How you win | Drops |
|---|---|---|---|
| The Judges | Three signs, each forbids something | Kill one and their rule is gone. The last holds two | A sign that forbids one enemy attack |
| The Entrudo | The street floods, one height at a time | Hit its wax balls back to lower the water | A cork: once per room, blood comes back as health |
| La Ursa | Asks for money, or steals a part and wears it | Bear and handler, joined by a rope | Your part, one rarity higher |
| The Doll | Repeats what you did five seconds ago, four metres tall | Trick it into hurting itself | A small copy that repeats one attack per room |
| The Block | Three hundred people inside one closing rope | Every kill makes it smaller and faster | The rope: kills hold the next enemy |
| The Colonel's House | Pushes walls and doors out of the ground | Make it step on them, climb in, break the stove | A key: the next locked or cursed door is free |
| The King | While the drums play, nobody dies, him included | Break the four drum carts, then he can bleed | The second Ash, and the key |

- **The silence is the heart of the King's fight.** When the last cart breaks, there's only your steps, his breathing and the candle, and the street stops to watch.
- Posters show who's next.
- The first boss is the Judges, La Ursa or the Block. The second is the Entrudo, the House or the Doll.
- A few normal enemies keep coming, for the candle and for builds that live from kills.
- 90 seconds with a good build, about three minutes with a bad one.
- After you've beaten one three times, it learns one new trick.
- Each has a drop nobody else has.
- Every weapon must be able to win with no parts. The headless players check it.

## Technology

- **Rust and raylib.**
- **One set of rules, several frontends.** `crates/sim` holds every rule and knows nothing about windows. The raylib game is one frontend. The headless one is another: JSON in and out, many games side by side, as fast as the computer allows. See [docs/HEADLESS.md](docs/HEADLESS.md).
- **Everything that isn't a rule is data.** Weapons, enemies, maps and numbers are text files, and mods are folders laid on top. See [docs/DATA.md](docs/DATA.md).
- The rules run 120 times a second for everyone, and the same inputs always give the same game. Recordings and ghosts rely on that.
- **Minimum:** 60 fps at 720p on built-in graphics from around 2013. Under 300 MB.
- **Fast computers aren't held back:** no frame cap, the camera turns every frame without waiting for the rules, and the view goes up to 120 degrees.
- Maybe: 60 enemies at once, a single real shadow light.

## Rejected, don't propose again

- The Wet Boots item card: too close to how blood already works
- A room with only a weaponsmith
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
- Enemies that scatter when you slam. The Bell drop route
- Corners that wobble in the 3D picture
- Looks: clean papier-mâché, woodcut and stage lights for the 3D world

## Not decided yet

- **How everything you can get looks.** João on the first full run: the doors with pictures are far from the quality this needs, and you can't tell a mask from a part from a level-up. It has to be as cohesive as Hades and as polished as Black Jacket, where cards, sound and menus feel like one thing. The first proposals are in `board/concepts/`
- **Builds that move less** are exceptions, a small part of all builds. João said about 5% and isn't sure how much that is. For later: things that pay you for staying put, like a lot of damage up front that shrinks the more you move
- The name and the line under it. Leading: Figure of Death or Cinzas, with "Somebody has to bring Wednesday." or "Nobody dies tonight."
- **Bosses that pass by.** João's idea: someone like the Homem da Meia-Noite crosses a normal room. Shoot, and it's a fight with good rewards. Leave them alone, and they walk on. Who they are and what they give is open
- All numbers of a run. The candle, health, level-ups and damage are second guesses, fitted to João's own runs. Teeth, prices, how often each door comes up, and what masks and parts do in numbers are first guesses
- **What the first full run has so far, waiting for João's verdict:** two acts of four fights with the Cane Field and its stall between them, all nine masks with three stitches each, 10 parts for the whip and 11 for the shotgun, and six kinds of doors. Magazines, inscriptions, minibosses and the third act are still missing
- The revolver's parts
- **What else the candle can do.** João's ideas: candle as a reward, places you only see with enough light, burning it faster for a while to be stronger (a button or a piece of gear), light and speed that depend on each other, builds that let it swing wildly and builds that save it up, items that use it
- **The difficulty tree:** what's in it, how many minutes each step adds
- **How each kind of thing looks,** from the loadout to the street
- **The menus, waiting for João's verdict.** The main menu is cordel booklets hanging on strings, and the end of a run is a printed sheet
- **Backlog, if speed should matter even more:** your own speed adds damage to every hit, and small flames on roofs and ledges that burn for a short while and refill the candle, as reasons to go places. João likes both, but later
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
| 2026-12-22 | Round 6: all seven bosses, all enemies and special types, eleven rooms, four routes, the silence for the King, as many rooms as you manage, rooms end when everyone is dead, maracatu never fought. Slam fear and the bell drop cut |
| 2026-12-22 | First grey room report: moving is fun, but too fast. Lower speeds, longer strong part on the whip, 19 feel picks. The picture stopped wobbling, and surfaces got calmer |
| 2026-12-22 | While building the grey room: raylib is only one of the frontends, and the headless one speaks JSON |
| 2026-12-22 | First pictures of the candle test: too clean. The dirt comes back without the shaking, with better models, picture options and font options in the menu, and menus that look designed |
| 2026-12-23 | João played the candle test. In: the picture and feel as they left them, a candle that burns with the crowd and can be read at a glance, explanations that stop the game, less slam and jump spam but more speed from other places, a whip that grabs and throws, damage numbers, cards with polish, real sounds, photo mode. Planned: a map editor, and an inventory with your character when you pause |
| 2026-12-23 | Movement in fights: ram people into each other, and enemies who cut you off. Damage from speed and flames on roofs go to the backlog. The whip's throw hurts by how fast they fly. The feel and picture settings in the game are the ones João likes most |
| 2026-12-23 | On a controller, cards are chosen by moving to one and pressing A. New second attacks for the whip and the shotgun are being tried. Next is the full run |
| 2026-12-23 | João saw the full run. Doors and item cards are rejected as they are: too little cohesion. The hub becomes a 3D showcase with fixed cameras behind the menu, and the tutorial is the first run to it. Backlog: builds that move less |
| 2026-12-23 | Second attacks: all three of the whip stay, only the kick of the shotgun. Being able to switch them in a run is wanted, how is open |
| 2026-12-23 | João's report on the plan: parts and item cards bring second attacks, the whip starts with the throw, nine first item cards, question marks for the unknown, not too many kinds of powerups. Then the second list: weather that changes, light into the candle, longer runs with a difficulty tree, more maps in random order, no room with only a weaponsmith, one small file to download |
| 2026-12-23 | Notes for far away: a strategy mode closer to Balatro, and optional rooms with a miniboss that pay better |
