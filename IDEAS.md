# Idea board, round 6

Generated from `board/data.js`. Edit that file, then run `node board/build.mjs`.

Nothing here is decided. Agreed things are in [DESIGN.md](DESIGN.md). ★ marks my pick. Names and numbers are placeholders.

## Grey room

The grey room runs. Open the project folder and type: cargo run --release -p game. Ten minutes in it are worth more than the rest of this page. The menu has a feel lab with 23 effects, such as the tilt you asked for, each in several versions. Mark them there, press Copy report, and paste that next to this one.

### Is moving fun by itself? (pick one)

- **MV1 Yes**: I kept going after I'd seen everything.
- **MV2 Almost**: Something is in the way. Say what in the notes.
- **MV3 Not yet**: Then nothing else on this page matters as much, and I work on this first.

### How is the speed? (pick one)

- **SP1 I want more**: Even good landings feel slow.
- **SP2 Right**: Slow when I play badly, fast when I play well.
- **SP3 Too much**: I lose track of where I am.

### And the whip as the first weapon? (pick one)

- **WH1 I look for the last metre**: Keeping the distance is a game of its own.
- **WH2 Good, but too fussy**: Longer strong part, or a clearer sign of where it is.
- **WH3 I went back to the shotgun**: It isn't ready to be the default.

### Decided while building, for you to confirm

- **GB1 A landing only pays for height you really fell** ★: The headless player found that tapping slam at the end of tiny hops reached 35 m/s on flat ground in 4 seconds. Now a small hop gives a small landing.
- **GB2 Four heights for every map** ★: 1.4 m is a normal jump, 2.8 m a jump out of a slide, 6.4 m a perfect slam and jump, 10.4 m two of them in a row. If every map uses only these, you learn to read them.

### Should I send agents into the grey room? (pick one)

Simple scripted players have done over 100 hours of play and found nothing broken since that fix. Agents think, so they notice what's unfair or boring, but they use up your plan.

- **AG1 Five, once** ★: One each for speed, first time playing, breaking out of the map, only whip and only shotgun. Enough to see if the idea is worth it.
- **AG2 A crowd, overnight**: Dozens of players. Better once there are parts and enemies to combine.
- **AG3 Not yet**: Keep the scripted ones, which cost nothing.

## 20 minutes

The big clock ends with the King, but we never said what happens to the rooms. If a run has a fixed number, a fast player finishes early and a slow one never gets there. If rooms just keep coming, speed buys you more of them.

### Three players, the same evening

Interactive, only on the board.

### So which one? (pick one)

- **TI1 As many rooms as you manage** ★: Bosses come at set minutes, and the King at 20. Being fast gives you more doors, so more parts. That's your rule about killing more, applied to the whole run. Enemies get tougher per room, not per minute, so slow players aren't punished twice.
- **TI2 A fixed number of rooms**: Everybody gets the same amount of build, and fast players get a short run. Easier to balance, but playing well earns you less game.
- **TI3 Fixed, but the King catches up**: His float follows you through town. Be slow and he arrives before your last rooms. The most dramatic, and the harshest on beginners.

## Bosses

You already chose what each boss does. This gives them a body and a fight. You meet two on the way and then the King, so with six in the bag most runs feel different. Each picture is from a player's height.

### Seven of them

#### BB1 The Judges ★, was The Judge

A panel of three, on a stand above the avenue. They've been scoring the same parade for over a century.

- **Changes the rules:** Each holds up a sign that forbids one thing: staying on the ground, reloading, standing still. Break a rule and all three attack.
- **The fight:** Kill one and their rule is gone, so you choose which one you can't live with. The last one holds up two signs.
- **If you move well:** The stand is 6.4 m up. Slam and jump to reach it, or break its legs and bring them down.
- **Leaves you:** A sign. Nail it to your weapon to forbid one enemy attack for the rest of the run.

#### BB2 The Entrudo ★, was The Tide

The carnival before carnival, when people threw water, flour and wax balls full of worse things at each other. The authorities spent the 1800s trying to stamp it out. It's a barrel now, and it holds a grudge.

- **Changes the rules:** The street floods. Every 20 seconds the water rises to the next of the four heights, and it hurts.
- **The fight:** It throws wax balls you can hit back. Each one that breaks on its hoops lowers the water one step.
- **If you move well:** You're always looking for the next height. Landings on water still count, if you jump straight out.
- **Leaves you:** A cork. Once per room, all blood on the floor comes back to you as health.

#### BB3 La Ursa ★, was The Thief

The bear, and the handler who holds the rope. The children's song says she wants money, and whoever won't pay is a cheapskate.

- **Changes the rules:** She asks first. Pay, and she fights fair. Refuse, and she takes one of your parts and wears it.
- **The fight:** Two targets. Kill the handler and she goes wild, faster and stronger. Kill the bear first and he picks up the part himself.
- **If you move well:** The rope between them trips you if you run into it, and swings you if you jump on it.
- **Leaves you:** Your part back, one rarity higher.

#### BB4 The Doll, was The Twin

Towns here make giant dolls of famous people. This year they made one of you, four metres tall, and it learned to walk.

- **Changes the rules:** It repeats everything you did five seconds ago, with your weapon at its size.
- **The fight:** It's only as dangerous as you are. Trick it into cracking its own feet, or into slamming where the floor is about to break.
- **If you move well:** The better you move, the harder it is to hit. Playing simply for five seconds is a trap you set.
- **Leaves you:** A small copy of you that repeats your last attack once per room.

#### BB5 The Block ★, was The Crowd

A bloco: three hundred people dancing inside one rope, behind one banner. Nobody has let go of the rope since 1899.

- **Changes the rules:** It's one body. The rope is its skin, and it closes around you.
- **The fight:** Every kill makes it smaller and faster. Under fifty it breaks into a sprint. If the banner falls, everyone stops to pick it up.
- **If you move well:** Over the heads is the safest road. Being caught inside the rope is where kills are fastest, if you can get out again.
- **Leaves you:** The rope. Your kills hold the next enemy for a moment.

#### BB6 The Colonel's House ★, was The Landlord

In towns like this one family owned everything. The Colonel is long gone. The house stood up without him, put on his hat and kept collecting.

- **Changes the rules:** It owns the street. It pushes walls and doors out of the ground to box you in.
- **The fight:** Every wall it makes is also one it can lose. Lure it into stepping on them, then climb in through a window and break the stove inside.
- **If you move well:** Its walls come in the four heights, so a trap for a slow player is a staircase for a fast one.
- **Leaves you:** A key. The next locked or cursed door has no price.

#### BB7 The King ★, was The King of the parade

In Brazil the mayor hands the carnival king the key to the city. This one never gave it back.

- **Changes the rules:** While the drums play, nobody dies. That includes him.
- **The fight:** Four drum carts circle his float. Break them and the music stops, for the first time in the game. Then he can bleed.
- **If you move well:** The float has three decks at the heights you know, and it keeps moving down the avenue with you on it.
- **Leaves you:** The second Ash, and the key.

### What's the heart of the King's fight? (pick one)

All three could be a stage of it. This is about the one people remember.

- **KI1 The silence** ★: The drums have been playing since the menu. When the last cart breaks there's only your steps, his breathing and the candle. Everybody in the street stops dancing and watches.
- **KI2 The climb**: You fight your way up a moving float, deck by deck, and get thrown off a lot. The biggest test of movement.
- **KI3 Your own masks**: He wears the masks you've been carrying and uses their powers. Different in every run, and the hardest to make fair.

### Rules for every boss

- **BF1 Posters tell you who's next** ★: The walls of the act show the coming boss, so your last doors can prepare for it.
- **BF2 Easier ones first** ★: The first boss is the Judges, La Ursa or the Block. The second is the Entrudo, the House or the Doll.
- **BF3 The crowd keeps coming** ★: A few normal enemies at all times, so builds that live from kills still work and the candle has a second source.
- **BF4 90 seconds with a good build** ★: About three minutes with a bad one. Never a wall of health.
- **BF5 They change after you've beaten them three times** ★: One new trick each, like the Judges bringing a fourth chair. The book writes it down.
- **BF6 One drop nobody else has** ★: The ones listed above. Small, strange and only for that run.
- **BF7 Every weapon must be able to win** ★: Before a boss is done, the headless players beat it with each weapon and no parts. If one can't, the boss changes.

## Enemies

Health is counted in whip cracks: with the middle of the whip, then with the last metre. All of it is without parts. I also gave them names like you asked for the items. Two needed one anyway, because Knot is now a whip rig and Leech is a magazine load.

### The eight normal ones

| ID | Name | What they do | What you can do with it | Cracks, middle / tip |
|---|---|---|---|---|
| EE1 | **Reveller** ★ | Walks at you and claws. More than half of any room. | Anything. It falls apart where you hit it. | 2 / 1 |
| EE2 | **Latecomer** ★ (was Sprinter) | Still running to catch the parade. Straight line, no brakes. | They come in rows, so one crack takes them all. Step aside and they hit each other. | 1 / 1 |
| EE3 | **Fire-Eater** ★ (was Spitter) | Stands still, takes a breath you can hear, blows a slow ball of fire in a high curve. | Crack them during the breath and they swallow it and burst. | 2 / 1 |
| EE4 | **Big Head** ★ | Slow, under a giant papier-mâché head. Headbutts. | The best thing to bounce on. Slam three times and the head breaks off, so you can throw it. | 9 / 3 |
| EE5 | **Underfoot** ★ (was Crawler) | Half a body. Low, quiet, grabs your ankle and ends your slide. | Slide over it and it's gone, with a little speed for you. | 1 / 1 |
| EE6 | **Stilt Walker** ★ | Tall and thin, stabs from above, steps over walls. | Trip it with the second attack. It falls the way you pull and crushes whoever is there. | 5 / 2 |
| EE7 | **Good Arm** ★ (was Thrower) | Throws wax balls, then bottles, then its own arm. | Everything it throws can be hit back. Out of arms, it runs away. | 3 / 1 |
| EE8 | **Huddle** ★ (was Knot) | Three people sharing one costume. Heavy, hits in threes. | Splits into three when it dies: more kills, more candle. Best saved for when you're almost out. | 6 / 2 |

### Special types, one or two per room

| ID | Name | What they do | What you can do with it |
|---|---|---|---|
| EV1 | **Front Door** ★ (was Shield) | Carries a house door in front. Nothing gets through. | Drop onto the door from above and it's a ramp. Knock on it and the owner looks out. |
| EV2 | **Paper Bird** ★ (was Flyer) | Circles above and dives at you when you stand still. | Bounce on it to get your gear back in the air. |
| EV3 | **Hugger** ★ (was Leech) | Jumps on your back and drinks the candle. | Only a slam gets it off. It bursts into wax: a big refill. |
| EV4 | **Standard-Bearer** ★ (was Totem) | Nobody near the banner can die. | Pull the banner down and everyone near gets faster, you included. |
| EV5 | **The Newlyweds** ★ (was Couple) | Joined by a long veil that cuts. Kill both within 2 seconds, or the other stands up again. | Drag one through the crowd with the whip and the veil does the work. |
| EV6 | **The Balcony** (was Sniper, a maybe) | Aims from a window. The shutters open before every shot. | Its shots go through other enemies. Jump in through the window for a door of its own. |
| EV7 | **Short Fuse** (was Bomber, a maybe) | Runs in covered in firecrackers, crackling louder and louder. | Kick or throw it back into the crowd. |
| EV8 | **The Trombone** ★ (new) | While it plays, every enemy attacks on the beat, and faster. | That also means you know exactly when. Leave it for last if you can dance. |
| EV9 | **The Sweeper** ★ (new) | Cleans up the street for Wednesday: blood, bodies and dropped teeth. | It takes away what makes you slide. Kill it and everything it swept comes out at once. |

### Rules for every enemy

- **ER1 One sound and one pose before every attack** ★: Always the same for that type, at least half a second before. You can play with your back to them.
- **ER2 At most three attack at once** ★: The others move, block and threaten. A room of 60 stays readable, and it's one number in a file.
- **ER3 Whatever hurts you is red or pink** ★: Yellow is only ever for things that help, as you decided.
- **ER4 Health comes in whole hits** ★: Damage upgrades matter because they save one hit on somebody. A bonus that never changes a number of hits is a wasted card.
- **ER5 Tougher means dressed up** ★: In act 2 they wear more, and in act 3 more still. Each layer is something new they do, and you see it from far away.
- **ER6 They're afraid of a slam**: Normal enemies near your shadow scatter while you fall. Looks great, but makes slams hit fewer of them.

### When is a room over? (pick one)

Hunting the last enemy is the worst minute of many shooters.

- **RE1 When four in five are dead** ★: The doors light up and the rest lose heart. You can stay and farm them, but the candle keeps burning.
- **RE2 When everyone is dead**: Clean and final. The last three walk to you, so you never have to search.
- **RE3 Whenever you like**: The doors are open from the start, and every kill makes the reward behind them better. The most freedom, and the easiest to break.

### Where's the line with real traditions? (pick one)

The papangu, the bear and the dolls are street play, made to be laughed with. The lancers of maracatu and its court are also people's faith. You may know this far better than I do.

- **CR1 Seen, never fought** ★: Now and then a maracatu crosses the end of the street. The enemies step aside for it, and it's the one parade that isn't cursed.
- **CR2 Leave them out**: The safest, and the game loses one of the strongest images of the place.
- **CR3 Anything can be an enemy**: I'd advise against it.

## First map

You enter from the low side, by the water, and the parade is at the top. Going up costs effort, and every time you come back down you're the fastest thing in town. The King's float climbs the other side the whole time, so you always see how long you have.

### Three acts

|  | Low Town | The Slopes | The Avenue |
|---|---|---|---|
| The place | Docks, alleys, clothes on lines | Steep streets, stairs, church roofs | Grandstands, float sheds, lights |
| What it teaches | Slide, jump, distance | Slam, slopes, height | Everything at once, at full speed |
| New enemies | Reveller, Latecomer, Fire-Eater, Underfoot | Stilt Walker, Good Arm, Big Head | Huddle, and two special types per room |
| The light | Lamps on the water, dusk | Fires on the hill, night | Too many lights, red sky |
| Ends with | The Judges, La Ursa or the Block | The Entrudo, the House or the Doll | The King |

### How is it put together? (pick one)

- **MA1 Handmade rooms in a new order** ★: Each act picks from its own rooms, and each room has a few variants: a blocked stair, high water, no lamps. You learn rooms, not routes. A fast player would see about 19 rooms in a run, so it needs around six per act. The eleven below are the first half.
- **MA2 One fixed town**: Always the same streets. You master every corner, and only doors and enemies change. The least work, and it gets old first.
- **MA3 Built by the computer**: Endless, but rooms where movement flows are hard enough to make by hand.

### Rooms, from above

The plans are on the board.

- **RM1 The Bandstand** ★ (Low Town): A square with a stage in the middle. The first room of the game: everything you need to know about height is one jump away.
- **RM2 The Fish Quay** ★ (Low Town): Boats that rock as you land on them, posts to swing from, and water that costs you candle.
- **RM3 Clothesline Yard** ★ (Low Town): Small, two floors, sheets that hide who's behind them. Awnings bounce you to the upper floor.
- **RM4 The Cane Field** ★ (Open pocket, after act 1): Wide, flat, and the cane is taller than you. Enemies show only as moving leaves. The stall is here, and good farming.
- **RM5 The Long Stairs** ★ (The Slopes): You arrive at the bottom and they hold the top. Fighting up is work. Then you turn around, and the ramps on both sides are the reward.
- **RM6 The Church Roof** ★ (The Slopes): Two sloping roofs and a tower. Slam on the bell and everyone in the room is stunned for a second.
- **RM7 Three Terraces** ★ (The Slopes): Gardens stacked down the hill. Jump from one to the next and every fall is speed for the one below.
- **RM8 Cemetery Hill** ★ (Open pocket, after act 2): One long slope with tombs as jumps. Somewhere in the fence there's a house with its door already open.
- **RM9 The Float Shed** ★ (The Avenue): Half-built floats on rails. Push one with a hammer or a slam and it flattens whatever is in the way.
- **RM10 The Stands** ★ (The Avenue): Grandstands on both sides, so the whole room is a half-pipe. The best place in the game to show what you can do.
- **RM11 The Club** ★ (The Avenue): A ballroom that burned down and kept dancing. A balcony all around, a chandelier to drop, and a floor that gets slipperier as you work.

### The ways between rooms

Ten to fifteen seconds each, with the candle paused and nobody in the way. They're for enjoying what you've learned.

- **RT1 Rooftops** ★: Gaps that need more speed the higher you go. The low road is always possible and always slower.
- **RT2 The big slope** ★: Straight down through the middle of town, full of flags and corners. You arrive in the next room at full speed.
- **RT3 The runaway cart** ★: Jump on, ride, and jump off in time.
- **RT4 Awnings** ★: Bounce from shop to shop. Your best time leaves a ghost, as in the grey room.
- **RT5 The bell drop**: A long fall down the inside of a tower. All of it becomes speed if you land it.

## Next

Your grey room reports come first either way, since every later room depends on how it feels.

### After that? (pick one)

- **NS1 The candle test** ★: Revellers, Latecomers and Fire-Eaters in the Bandstand and the Clothesline Yard. The candle, level-ups with three cards, and the Neighbour. It answers whether you want one more go.
- **NS2 More grey room**: Stay on movement and the two weapons until you can't put it down.
- **NS3 Another design round**: The revolver's 20 or so parts, money and prices, and what's in the workshop.
