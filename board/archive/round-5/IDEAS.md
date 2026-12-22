# Idea board, round 5

Generated from `board/data.js`. Edit that file, then run `node board/build.mjs`.

Nothing here is decided. Agreed things are in [DESIGN.md](DESIGN.md). ★ marks my pick. Names and numbers are placeholders.

## Pitch

With my picks where something is still open.

**Cinzas.** Nobody dies tonight.

In 1899 a town made a deal: while the drums play, nobody dies. So carnival never ended. It's always Tuesday, and hardly anyone notices. You're the papangu, the masked figure who once cleared the way for Ash Wednesday, and you've come to finish the party.

Pick one of five weapons, from the papangu's own whip to a facão. Slide, slam and throw yourself across the parade. Every kill feeds the candle on your weapon. When it burns low the fog closes in, and when it goes out the Neighbour comes: the only person here without a mask, and they know who you are.

About 20 minutes in, the King of the parade arrives. Beat him and ash starts to fall on a second parade, one that lasts as long as you do.

- **Ultrakill, Doom:** Movement that's easy to pick up and takes a long time to master. Height becomes speed, and speed becomes height.
- **Balatro, Megabonk, Vampire Survivors:** Strange parts, masks that grow as you use them, and mutations that turn a weapon into something else.
- **Black Ops 2's Pick 10:** Ten pins to spend before each run in the Fitting. Any mix is allowed.
- **Hades:** A workshop that fills up between runs, and ex-votos that only count if you get out alive.
- **Dusk, and the carnival of Pernambuco:** Chunky low poly, papier-mâché faces and woodcut menus. Light enough for an old laptop, and no wiki needed.

Short: You're the masked papangu, sent to end a carnival that won't stop. A fast retro FPS roguelite where every kill feeds your candle, and nobody may find out who you are.

## After the King

In Olinda there's a parade on Ash Wednesday, started by a waiter in 1962 for the people who had to work through carnival. In this game that's you. The King dies, the big clock stops, ash starts to fall, and a second parade begins. This is your endless idea, with the numbers open so we can iterate.

### How far would you get?

Interactive, only on the board.

### Where does the higher ceiling come from? (pick one)

Your note had two options, and they aren't the same. More acts make every run longer. Going on after the King only makes the good ones longer.

- **AC1 Three acts, then ash** ★: A normal run stays around 20 minutes. Only a build that deserves it goes further, and it goes as far as it can.
- **AC2 A fourth act after your first win**: The King moves back one act and a harder boss takes his place. More handmade content, and every run gets longer.
- **AC3 You choose when he comes**: From act 3 on, a bell in each chamber calls the King. Ring it early, or keep growing while the big clock runs.

### When can a mutation arrive? (pick one)

You asked for more room for mutated runs. If the weapon only mutates at the very end, there's little left to do with it.

- **ME1 Late in act 2, if you rush it** ★: A mutation bench can appear from the second boss on. Chasing the recipe means weaker choices early, and a whole act with the mutated weapon as the prize.
- **ME2 Act 3, as now**: Rare and late. Going on after the King becomes the place to enjoy it.
- **ME3 Whenever you have the parts**: No bench needed. Most exciting, but it could trivialise acts 2 and 3.

### When can you leave with everything? (pick one)

- **XT1 Every three chambers** ★: The door is lit from the start, so you always know how far it is. Pass it and it closes behind you.
- **XT2 Every five**: Fewer, heavier decisions.
- **XT3 Every chamber, for a price**: There's always a way out, but it costs a share of your teeth. The share falls the deeper you go.

### Rules of the ash

- **AH1 No big clock, double candle** ★: Your rule. The King is dead, so nothing is coming at minute 20, but the candle burns twice as fast.
- **AH2 Everything climbs faster** ★: Your rule. Enemies get about 20% tougher every chamber and rewards about 25% bigger. Both add up on themselves.
- **AH3 A second mutation** ★: The King drops a second Catalyst. Mutating already frees the places its parts used, so you can fill them and mutate again. In the model it adds about nine chambers.
- **AH4 No more Worn level-ups** ★: Every card is Fine or better. Fewer, bigger choices.
- **AH5 The crowd wears your masks** ★: Each time you refuse an exit, all enemies gain the power of one mask you know. With the Eel they start sliding. It's hard in a way you can read.
- **AH6 Bosses in pairs** ★: Every six chambers two bosses return together, so two rules change at once.
- **AH7 Things you only find here** ★: Haunted items get common, and two relics exist nowhere else.
- **AH8 The ash gets deeper** ★: The street slowly turns grey and the colours leave. You can see how far you are without a number.
- **AH9 The Neighbour stops leaving**: From chamber 10 they're always somewhere behind you, candle or no candle.
- **AH10 A price for staying**: Refusing an exit also makes you pick one of three curses, each paying extra teeth.

## The whip

Yes, it should be the default weapon: it's the papangu's own tool. That settles a clash, too. You kept both "the Hook is the whip" and "the whip as a weapon", but you also named the gear Meat Hook, so I'd make the whip a weapon and leave the hook a hook.

### How it plays

|  | The whip |
|---|---|
| Attack | A crack in a straight line, 8 metres long. The last metre does triple damage, and up close it's weak. |
| Second attack | Catches an enemy by the leg. Let go of the button to trip them into whoever is behind. |
| Movement | Cracking the floor while you fall gives a small hop. |
| What you learn | Distance. Every other melee weapon wants you closer, and this one wants you exactly far enough. |
| Places for parts | Handle 5, Cord 6, Tip 4. A movement part in the handle and another in the cord work together. |

### What happens to the first weapons? (pick one)

- **RO1 Five: the whip joins the four** ★: At 8 metres the whip sits between melee and ranged, so the set stays balanced without cutting anything you've already filled with parts. The grey room starts with only whip and shotgun.
- **RO2 The whip replaces the katana**: They overlap the most: fast, long, precise. Saves work, but every katana part you kept would wait.
- **RO3 Six: whip and revolver**: Two proper guns. The best variety, and about 20 more parts to design, model and balance.

### Should the katana become a facão? (pick one)

With papangus in front, a Japanese sword stands out. A facão is the long machete of the region.

- **KF1 Facão** ★: Same weapon and same parts. It even has a leather sheath, so everything about drawing it still works.
- **KF2 Keep the katana**: It's instantly understood, and carnival costumes can be anything.

### Whip parts

As many as the other weapons have.

| ID | Name | Fits | What it does |
|---|---|---|---|
| WP1 | **Riding Crop** [Worn] | Handle | Half the reach, twice the speed, and no weak zone up close. |
| WP2 | **Spinning Top** [Worn] (movement) | Handle | Hold attack in the air to spin. You fall slowly and hit everything around you. |
| WP3 | **Lamp Post** [Fine] (movement) | Handle | Catch a post, a beam or a tall enemy and swing around it. |
| WP4 | **Horse Breaker** [Fine] | Handle | Crack beside an enemy without touching it and it panics, attacking its own side for 3 s. |
| WP5 | **Tamer** [Royal] | Handle | Special enemies you leave almost dead kneel, then fight for you until the room is over. |
| WP6 | **Drover's Cord** [Worn] | Cord | A third longer. The strong metre moves out with it. |
| WP7 | **Three Tails** [Fine] | Cord | Three cords in a fan. Each hits less, and each can catch someone. |
| WP8 | **Skipping Rope** [Worn] (movement) | Cord | Crack the floor just as you land and you're in the air again, higher. |
| WP9 | **Tailwhip** [Fine] (movement) | Cord | The faster you move, the longer and harder it hits. |
| WP10 | **Bell Cord** [Worn] | Cord | Sewn with careta bells. Every hit in a row rings louder and shoves further, until you miss. |
| WP11 | **Wet Leather** [Fine] | Cord | Blood on the floor soaks in. The more you've dragged it through, the heavier the next crack. |
| WP12 | **Fish Hooks** [Worn] | Tip | The hit sticks. Pull back and it tears out. |
| WP13 | **Needle** [Fine] | Tip | The strong metre goes through everyone behind it. |
| WP14 | **Lasso** [Fine] | Tip | Catch someone, swing them around you like a hammer, let go. |
| WP15 | **Faster Than Sound** [Royal] | Tip | Crack at top speed and the bang stops the whole room for a second. |
| WP16 | **The Endless Cord** [Secret] | Any | It has no end. It goes through walls and everyone in line. Earned by winning with nothing pinned to the Bedsheet. |
| WP17 | **Old Grudge** [Secret] | Any | The whip moves by itself and hits whoever hurt you last. Earned with 1,831 kills using only the tip. |

### Its mutations, and one rig

- **WM1 Right of Way** ★ (Needle + Thunder): One crack opens a road through the whole arena. Everyone on it is thrown aside, nobody can step onto it for 5 s, and you move twice as fast along it. What the old papangus did, turned into a weapon.
- **WM2 Carousel** ★ (Lasso + Garland): Up to 12 enemies hang from the whip and spin around you. The faster you move, the harder they hit. Let go and they all fly.
- **MS17 Knots** ★ (rig, whip only): Every hit ties a knot in the cord. At five knots the next crack hits five times.

## Costumes

You asked three things here. The people: you still meet people, but you never play as them. They wore the costume before you, hand it over and move into the workshop. The word: a costume is what you wear, and it comes with a number of pins. Each thing you bring is pinned to it. The wildcards: they aren't gone, they just arrive later, one per costume.

### So what do we call the loadout screen? (pick one)

- **LO1 The Fitting** ★: What a tailor does before the costume is ready. "Ten pins for tonight's fitting" makes sense without an explanation.
- **LO2 Loadout**: Everyone knows the word already, like the plain names you kept for perks and parts.
- **LO3 The Mirror**: You change clothes and pin things in the same place. But it's covered at first, so new players would need something else.

### The costume with more pins

The two that already give more are the King's Livery with 12 and No Costume with 15. Keep one of these, or several.

| ID | Name | Pins | What you give up | The wildcard it teaches |
|---|---|---|---|---|
| PC9 | **The Penitent's Hood** ★ | 14 | Level-ups offer one card instead of three. You choose everything before the run and nothing during it. | One Road: level-ups offer one card, but never a Worn one. |
| PC10 | **The Rented Suit** ★ | 16 | After each boss, two things you brought are taken back. You see which ones before the run, so you can plan around it. | Late Fee: start with a Fine part that disappears after the first boss. |
| PC11 | **The Paper Costume** | 13 | A third of the normal health, and it never goes up. | Origami: getting hit gives you 2 s of double speed. |
| PC12 | **The Widow's Dress** | 14 | Half a candle. | Short Candle: half the size, and kills refill twice as much. |

### Which costume teaches which wildcard

| Win with | And you can always use |
|---|---|
| The Bedsheet | Nothing. It's where you use the others. |
| The Frevo Costume | Two Gears |
| The Butcher's Apron | Gunsmith |
| The Shared Sheet | Akimbo |
| The Mask Maker's Coat | Deep Ink |
| The King's Livery | All In |
| Not a costume: hang your first finished mask on the wall | Walking Shelf |

### Two costumes had no wildcard

- **WI1 Loose Change** ★ (from the Bear Suit): Picking up teeth heals you a little.
- **WI2 Familiar Face** ★ (from No Costume): In each room the crowd ignores you until your first attack.

## Perks

Your idea, kept simple. Level 2 always costs 2 more pins and always sits behind a lock, and the lock teaches the perk. It also has to do something new, in line with your rule that rarer means stranger.

### The eight perks

| ID | Name | Level 1 | Level 2, for 2 more pins | How you unlock it |
|---|---|---|---|---|
| PK1 | **Born on Tuesday** ★ (the luck perk, 1 pin) | Start with 20 luck. | Start with 45, and one level-up per act always has a Royal card. | See three Royal cards in one run. |
| PK2 | **Not Yet** ★ (2 pins) | The first time you'd die, 5 seconds to make a kill and live. | Once per act instead of once per run. | Save yourself with it five times. |
| PK3 | **Soft Knees** ★ (1 pin) | More generous perfect landings. Off in time trials. | Perfect landings also feed the candle a little. | 100 perfect landings in one run. |
| PK4 | **Magpie** ★ (2 pins) | The first part of each act offers 5 choices. | And you take two of them. | Fill your sack. |
| PK5 | **Take a Bow** ★ (2 pins) | Enemies drop no health. Perfect landings heal you. | Healing past your maximum becomes a shield. | Beat a boss healing only this way. |
| PK6 | **First in Line** ★ (1 pin) | The first door of each act has a second reward. | So does the first door after each boss exit you refuse. | Open the first door of an act within 20 seconds. |
| PK7 | **Swallowed Teeth** ★ (1 pin) | Keep 20% more teeth when you die. | Next run, your old body lies where you fell. Reach it and take the rest. | Die carrying 500 teeth. |
| PK8 | **Empty Pockets** ★ (1 pin) | Move faster the fewer teeth you carry. | With none at all, the speed cap disappears. | Win a run without a single tooth. |

### Can other things have a second level? (pick one)

- **PX1 Perks only** ★: Gear and weapons already grow through practice, parts and doors. One place for this idea keeps it clear.
- **PX2 Gear too**: Three pieces with a stronger version for 2 more pins. Good for people who build around movement.
- **PX3 Everything you can pin**: The most freedom, and the hardest to keep free of one best build.

## Look

You picked the retro street, and you put the tape on hold. So this separates them: chunky pixels and dithering, with no tape at all. Mix it until it feels right, and your settings go into the report.

### The retro mixer

Interactive, only on the board.

### Without the tape, how does the street show a low candle? (pick one)

The same moment with the candle almost out.

- **LC1 The fog closes in** ★: You see less and less, until enemies appear at arm's length. Fog is also the most retro thing there is, and makes the game cheaper to draw.
- **LC2 Only your candle lights it**: The street goes black except around you. The scariest, but you can lose track of where the walls are.
- **LC3 Colours leave, red stays**: Everything goes grey except blood and danger. You still see far, so it's the fairest.
- **LC4 Bad tape after all**: Tearing and colour bleeding, just as an effect and with no story behind it.

### Without the tape, why does every run start over? (pick one)

The tape explained that. These don't need it.

- **LP1 It's always Tuesday** ★: Ash Wednesday never came, so the last day of carnival repeats. You die, and it's Tuesday morning again. Everyone in town forgets except the people in your workshop.
- **LP2 Another papangu gets up**: Nobody knows who's under the sheet, so nobody notices it's someone new each time. Dying is final, just not for the papangu.
- **LP3 Keep the tape as a secret**: Nothing on the surface. Very late, you find a camera in the workshop, and it's been recording.
- **LP4 Leave it open**: We decide after there's a game to play.

### High frame rates on good computers

The old laptop stays the minimum, and nothing holds a fast one back. The rules run 120 times a second for everyone, and the picture is drawn in between as often as your screen allows.

- **FP1 No frame cap** ★: 144, 240 or more. With pixels this big the graphics card has little to do. I'd aim for 240 on a card like yours, and the grey room will show if that's real.
- **FP2 The camera never waits** ★: Mouse and stick turn the view every frame, without waiting for the next rules step. This is most of what makes a fast shooter feel good.
- **FP3 Puppets pose, but don't stutter** ★: Enemies change pose 12 times a second, but their position and the area you can hit move smoothly. The style never costs you a hit.
- **FP4 Wide view, up to 120 degrees** ★: With separate settings for the weapon and for how much speed widens it.
- **FP5 Sharp text over chunky pixels** ★: Menus, the book and the aim dot are drawn at full resolution. Only the world is low-res.

## Name

The three you kept, plus Papangu from your maybes, on the cover you chose. Searching each one on Steam's store today returned nothing. That isn't a trademark check, so do one before you announce anything.

### The name (pick one)

- **FN1 Cinzas** ★: Ashes. It's what you're trying to reach, what falls when the King dies, and what the endless parade is made of. Six letters, and it looks good big.
- **FN2 Carne Vale**: Farewell to meat. The best joke of the four. Steam does have CARNEVALE: Blades in the Crowd, so people could mix them up in a search.
- **FN3 Figure of Death**: From the 1831 ban. Everyone understands it, but it sounds the most like other games.
- **FN4 Papangu**: Says exactly what it is, and nobody will forget it. You had it as a maybe.

### The line under it (pick one)

- **TA1 Nobody dies tonight.** ★: One of your maybes for the name. As a line it's the deal, a threat and a joke about roguelites.
- **TA2 Somebody has to bring Wednesday.**: Odd enough to make you ask what's wrong with Wednesday.
- **TA3 Carnival ends when you do.**: The most like a slogan, and it hints at the endless part.
- **TA4 Quem é tu?**: "Who are you?", also from your maybes. Works even for people who can't read it.

### You wrote "Cade" for the candle (pick one)

- **CN1 Candle** ★: I read it as a typo, and I'm using Candle for now.
- **CN2 Cadê**: "Where is it?", if you meant that. A funny name for something that keeps disappearing.

### A second look at Keepsake (pick one)

Hades already uses that word for its own system, and people will compare the two games.

- **KP1 Ex-voto** ★: Objects people leave at a church to thank for a promise kept, often carved in wood. Relics only count if you get out alive, so the meaning fits exactly.
- **KP2 Keepsake**: Understood by everyone. The overlap with Hades is only a word.
- **KP3 Relic**: Plain, like your other choices.

## Plan

Nothing in this round blocks the first one. The grey room only needs movement, a whip, a shotgun and things to hit.

### What goes in each

|  | Grey room | Candle test | First full run |
|---|---|---|---|
| Movement | Slide, jump, slam, slopes | Plus False Step | Plus Dead Man's Leap, Meat Hook and Flayed Kite |
| Weapons | Whip and shotgun, no parts | The same, 3 parts each | All five, about 8 parts each |
| Enemies | Dummies to bounce on | Reveller, Sprinter, Spitter | All eight, plus two special types |
| Systems | None | Candle, level-ups, the Neighbour | Doors, masks, one boss, one exit |
| Look | Grey blocks with your mixer settings | The same, with fog | The first real street |
| The question | Is moving fun by itself? | Do you want one more go? | Do two runs feel different? |

### In the grey room from the first day

- **GY1 Numbers you can change while playing** ★: Every speed and timing sits in a text file. Save it and the game changes without restarting.
- **GY2 A small overlay** ★: Speed, height and how early or late your last landing was, in milliseconds. Turn it off to just play.
- **GY3 Controller and keyboard** ★: Both from the start, with the buttons you approved.
- **GY4 Your own ghost** ★: It records your best lap and races you. The time trials start here.
- **GY5 The crowd test** ★: A key that adds 20 dummies at a time and shows the frame rate. It tells us if 60 enemies on an old laptop is realistic.
- **GY6 A sketch of the street**: One real street corner beside the grey blocks, to see the look in motion early.

### What next? (pick one)

- **NR1 Build the grey room** ★: The big questions are answered. How it feels to move is the one that paper can't answer, and everything else depends on it.
- **NR2 One more design round**: Bosses, enemies and the first map in detail.
- **NR3 Both**: I build the grey room while you answer a round about bosses and the first map.
