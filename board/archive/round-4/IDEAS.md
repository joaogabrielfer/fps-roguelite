# Idea board, round 4

Generated from `board/data.js`. Edit that file, then run `node board/build.mjs`.

Nothing here is decided. Agreed things are in [DESIGN.md](DESIGN.md). ★ marks my pick. Names and numbers are placeholders.

## Papangus

Papangus are the masked revellers of Pernambuco's carnival, best known from Bezerros. Nobody may find out who's under the mask. The older story is darker: they walked ahead of the Ash Wednesday procession with a long whip, hitting whoever blocked the way. In 1831 Recife banned them from Lent processions as "figures of death and of tyrant". So in this town carnival never ended, because the one who comes to end it was banned. That's you.

### Where the tradition fits

| The real thing | In the game |
|---|---|
| They cleared the way for the procession | Your job on every map. You walk ahead, and whoever is in front of you gets hit. |
| Ash Wednesday ends carnival | The end of a run. Kill the King and it's finally Wednesday. |
| The mayor hands Rei Momo the key to the city, and gets it back on Ash Wednesday | The King is Rei Momo, and he never gave the key back. It hangs from his hand, and it's why every door is locked. |
| If someone recognises you, you lose | What happens when the candle goes out. See the choice below. |
| Neighbours feed papangus angu, a corn porridge | The stall is a kitchen window. They serve you as long as they don't know who you are. |
| The first costumes were old sheets, curtains and tablecloths | You start in a bedsheet. What you pick up gets sewn onto your sleeves, so you see your build on your own arms. |
| Masks of clay, cloth and papier-mâché | Your tomes, and the face of every enemy. Papier-mâché already looks low poly. |

### Ideas that come from it

- **PG1 La Ursa is the Thief** ★: A carnival bear and its handler, who go around asking for money. The chant says whoever doesn't pay is a cheapskate. As the Thief boss, the bear takes your money and you beat it back out of him.
- **PG2 The Hook is the whip** ★: The papangu's own tool. It catches a ledge or a neck and pulls you there.
- **PG3 The Kite is a frevo umbrella** ★: The small bright umbrella frevo dancers carry. You glide under it.
- **PG4 Caretas are the Sprinters** ★: Masked men from Triunfo with whips and bells. You hear the bells before you see them, which makes a fast enemy fair.
- **PG5 You knock on doors** ★: Reward doors are the front doors of houses. What hangs on each one tells you what's inside.
- **PG6 Frevo that follows your speed** ★: The music is frevo, slowed down and rotten. The faster you move, the closer it gets to its real tempo. Master the movement and you hear the actual song.
- **PG7 The Knot is a shared costume** ★: Several people under one sheet, with too many arms. The Big Head is a giant puppet head, and the Stilt walker is already a carnival stilt walker.
- **PG8 One meal per act**: At the kitchen window you choose one bowl of angu, and it gives a small bonus until the next boss.
- **PG9 A whip as a later weapon**: Very long reach, and the damage is at the tip. If you like this, the Hook should stay a hook.

### Handle with care

| What | Why |
|---|---|
| Invent the town | Inspired by Bezerros, but not Bezerros. Then the horror belongs to nobody's real street. |
| Leave some figures out | The caboclo de lança and the calungas, Homem da Meia-Noite included, have religious meaning. I wouldn't make them monsters. |
| Work with people from there | Mask makers, woodcut artists and frevo musicians from the region would make it better, and it's fair to them. |

### A name for the game

A quick search found no game called Papangu, but there's a progressive rock band from Paraíba with that name. None of these has had a proper check.

- **TL7 Papangu** ★: Short, strange and easy to say in any language. It also means a fool or someone badly dressed, which suits a hero in a bedsheet. "Nobody dies tonight" could be the line under it.
- **TL1 Nobody Dies Tonight**: The deal, a threat and a joke about roguelites.
- **TL8 Abre-Alas**: The part of a parade that goes first and opens the way. Exactly what you do.
- **TL11 Make Way**: The same idea in English. Sounds like an order.
- **TL9 Cinzas**: Ashes. The Wednesday that never comes.
- **TL3 Ash Wednesday**: The day after carnival. Dark, short, serious.
- **TL12 Carne Vale**: Farewell to meat, the popular explanation of the word carnival. For a game this bloody it's a good joke.
- **TL13 Quem é Tu?**: "Who are you?", what everyone shouts at someone in a mask.
- **TL14 Figure of Death**: From the 1831 ban. In Portuguese, Figura de Morte.
- **TL10 Relho**: The papangu's whip. Short, but hard to say in English.
- **TL2 The Last Parade**: Direct, and says what the place is.
- **TL4 Rewind the Parade**: Puts the tape first.
- **TL5 Keep the Drums Playing**: What the city wants. You want the opposite.
- **TL6 Wick**: Very short, and about the thing you stare at all run.

### Cover ideas (pick one)

Rough sketches, drawn from the same models as the looks below. Try other names on them.

- **CV1 The mask by candlelight** ★: One face, lit from below by your candle. It still reads as a tiny store icon, and nothing else on the shelf looks like it.
- **CV2 Clearing the way**: You in front with the whip, the King and his key behind. Tells the whole game in one picture.
- **CV3 One bare face**: Hundreds of masks and one person without. Unsettling, and it hides a story.
- **CV4 The cordel**: A cheap printed booklet in woodcut on pink paper. The most Pernambuco of the four, and also good for the soundtrack or a special edition.

## Costumes

Your ideas, joined. There's only ever one papangu, and what changes is the costume, which rewrites the rules of the loadout. Costumes come from people you find in hidden rooms, and the game never says they exist. What we've designed so far is the default bedsheet. It's all for late in the game, but the loadout's limits should be written as data from day one, so a costume is only a new set of numbers.

### Different people, or one papangu? (pick one)

- **CO1 One papangu, many costumes** ★: Fits best. The hub is already a costume workshop, nobody ever learns who's under the mask, and there's one hero to write and animate. The people you meet still exist: each one gives you theirs.
- **CO2 Different characters**: Each with their own voice and story. Stronger personalities, but several times the writing, and the mystery of who you are gets weaker.

### What happens to the wildcards? (pick one)

- **WX1 Each costume teaches you one** ★: Every wildcard starts as a costume's rule. Win a run wearing it and anyone can equip it. Nothing you liked is lost, and new players meet each rule by playing it, not by reading it.
- **WX2 Costumes replace them**: Wildcards disappear, and to break a rule you change clothes. Simplest to understand, but you can't mix two rules.
- **WX3 Two separate systems**: Both exist from the middle of the game. The most combinations, and the hardest to balance.

### The costumes

The wildcard each one comes from is next to its ID. Points are what you get to spend in the loadout.

| ID | Name | Points | What's different | What you give up |
|---|---|---|---|---|
| PC1 | **The Bedsheet** ★ (default) | 10 | Nothing. This is the game as designed so far. | Nothing. Always the most flexible, so it never becomes the beginner's choice. |
| PC2 | **The Frevo Costume** ★ (Two Gears) | 9 | Two pieces of movement gear, and the second is free. | One mask slot, and no way to get more. |
| PC3 | **The Butcher's Apron** ★ (Gunsmith) | 10 | Melee weapons only, with a fourth part from the start. | Every gun, and any mask slot past the third. |
| PC4 | **The Shared Sheet** ★ (Akimbo) | 8 | Someone else is under there with you. Two weapons, one on each attack button, sharing 3 part slots. | Second attacks and starting parts. |
| PC5 | **The Mask Maker's Coat** ★ (Deep Ink) | 10 | Masks hold 3 inscriptions, and both start already grown. | Any mask past the second. |
| PC6 | **The King's Livery** ★ (All In) | 12 | Double money. | The exits. The King's servants don't leave the parade. |
| PC7 | **The Bear Suit** ★ (new) | 10 | Your money is your health. Coins heal you, and getting hit makes you drop them. | Every weapon except the gauntlets. Buying anything hurts. |
| PC8 | **No Costume** ★ (new, found last) | 15 | Your own face. The crowd ignores you until you attack. | All masks. And whatever comes when the candle goes out is after you from the first minute. |

### How do you find the first person? (pick one)

- **HC1 A house that's already open** ★: Every door in the game waits for a knock. One night, one is ajar with a light on. Nobody attacks. Someone is sitting there with their costume folded on the table, and they talk to you. It has no reward, so it isn't the unmarked door you cut.
- **HC2 A voice in the workshop**: Someone is living behind a wall of your own hub. Easy to stage, but you'd find them outside the action.
- **HC3 One who doesn't fight**: Someone in the crowd stops dancing and watches you. Most players will shoot first, which is either a problem or a great story.

### Keeping it a surprise

- **SR1 No sign that there's more** ★: No empty wardrobe and no "1 of 8". Achievements stay hidden, and the store page doesn't mention it.
- **SR2 But everybody gets there** ★: If you haven't met anyone by run ten, the next run has the open house. A surprise most players miss is wasted work, and it would send people to a wiki.
- **SR3 The covered mirror** ★: It stands in the workshop from the first day, under a cloth. After the first meeting you pull the cloth off, and that's where you change clothes.
- **SR4 A favour first** ★: Before giving you the costume they ask for something small, and it teaches how it plays. The butcher wants a room cleared without a shot. The dancer wants you to reach the street before the song ends.
- **SR5 A new chapter in the book** ★: Once you've met one person, the book opens a page for the others, each with a verse. From then on you're searching, not guessing.
- **SR6 They move in** ★: Everyone you meet stays in the workshop, talks to the others and comments on what you wore. It fills up like the Hades house does.

## Look

Few triangles, big flat colours and good light. The old-tape look doesn't have to go: the picture can be sharp and clean while your candle is full, and turn into crunchy late 90s tape as it burns down. Then retro is a warning, not a filter.

### The same street, four ways (pick one)

- **AD1 Painted papier-mâché** ★: Flat facets, matte paint, coloured fog and warm bulbs. The easiest to read at speed, and cheap to draw because it hardly needs textures. Near: Ashen, Neon White.
- **AD2 Woodcut**: Black ink, paper and one red, as if carved. The most original, but tiring for 20 minutes at high speed. Near: J. Borges's prints, Return of the Obra Dinn, MadWorld.
- **AD3 Stage lights**: A black world with pools of colour. Very dramatic, but enemies can hide outside the light. Near: Kentucky Route Zero, Ape Out.
- **AD4 Full retro**: What we had: low resolution, dithering, noisy textures. Good, but many shooters look like this now. Near: Dusk, Ultrakill.

### Rules for the look

- **LR1 Clean when you're winning** ★: Sharp picture with a full candle. Low resolution, dithering and tape damage arrive as it runs down. This keeps the look we agreed, as a mechanic.
- **LR2 One mask per enemy type** ★: Each type has its own mask shape and main colour, so you know what's coming from its outline alone.
- **LR3 Candle yellow means help** ★: Only things that are good for you glow yellow: doors, pickups, enemies about to drop something.
- **LR4 Woodcut for everything flat** ★: The second look isn't lost: the book, menus, map and loading screens are cordel prints.
- **LR5 Your weapon gets the detail** ★: It's on screen all run and every part shows on it, so it gets far more triangles than an enemy.
- **LR6 Blood in flat shapes** ★: Big solid patches that stay, like spilled paint. Easy to see, cheap, and still very bloody.
- **LR7 Puppet animation**: Enemies move in steps, about 12 poses a second, while you move smoothly. Creepy and cheap, but it may make attacks harder to read.

### What to look at

| Reference | What to take from it |
|---|---|
| Papangu masks from Bezerros | Proportions, huge noses, colour pairs. Photos of the Sunday parade are the best moodboard there is. |
| J. Borges, woodcut artist from Bezerros | How to draw a crowd with two colours, for menus and the book. |
| Ashen | Characters without faces that still have personality. Low poly with soft modern light. |
| Superhot | How few colours a shooter needs to be readable. |
| Neon White | Clean, bright levels that show you the route at full speed. |
| Kentucky Route Zero | Flat shapes made beautiful by theatre lighting. |
| Mullet Madjack | Brazilian, and a shooter with a tape look and a kill timer. Study it closely, and don't end up too near it. |
| Devil Daggers | Enemies you can identify by outline and sound alone. |

## The book

One test for every feature: could someone find everything with the internet unplugged? The recipe book grows into a cordel, the printed booklet sold hanging from a string. You carry it from minute one, and it writes itself as you play.

### How much the game tells you

| What | Before you find it | After |
|---|---|---|
| Normal items, perks, gear | Name and where it can be found | Exact numbers, always |
| Parts and magazines | Outline and where it can be found | Exact effect, and every reaction you've seen with it |
| Mutations | The recipe with blank spaces | Each space fills in when you hold that part once |
| Secret parts | Outline and a clear hint | How you earned it |
| Enemies and bosses | Nothing | What killed you and what works against it |
| Relics | A verse | The story behind it |

### How it works

- **DS1 The book is yours from the start** ★: This changes something we agreed. The book as a whole stops being an unlock, and only its mutation chapter opens later.
- **DS2 Ask about anything** ★: One button on any item, door or enemy shows what it does, and how it would change what you're holding.
- **DS3 Blanks you can see** ★: Pages have empty spaces with an outline, so you always know something is missing and roughly where to look.
- **DS4 Pin a page** ★: Pin a recipe or verse and the run marks anything it needs, on doors too.
- **DS5 Reactions get written down** ★: When two of your things work together for the first time, the drums hit and the book notes it with real numbers.
- **DS6 Test it in the workshop** ★: Any item you've found can be tried in the hub on dummies.
- **DS7 A death page** ★: After dying, the book adds one useful line about whatever got you.
- **DS8 The drums know**: Near a relic, one drum plays off beat. No icon, no message.
- **DS9 A few rare items speak in verse too**: The build-changing items get a verse like relics do. Only until you find them once.

### Relic verses

Three examples, with the answer beside them so you can judge if the hint is fair.

| ID | Name | What the player reads | What it means |
|---|---|---|---|
| RV1 | **The Unwashed Bowl** ★ | "Three windows offered me their bread, and I was hungry, and I lied. The fourth had nothing on the sill. I knocked. It opened from inside." | Refuse three kitchen windows in one run, then knock on one with no light. |
| RV2 | **The Dumb Bell** ★ | "There hangs a bell that never rang, above the tallest dancer's head. Don't strike it with your hands, my friend. Come down, and strike the man instead." | Find the silent bell and slam a Stilt walker underneath it. |
| RV3 | **The Spare Face** ★ | "One in the crowd forgot his mask. He'll wave. Don't run, and spare the gun. Walk him to where the street goes dark, and take the face he has. Just one." | An unmasked dancer won't attack. Lead him to an exit without hurting him. |

### What if someone never solves a verse? (pick one)

- **HN1 It gets clearer as you get close** ★: Each time you do one step right, the matching line is underlined in red. Nobody is stuck forever, and nobody is told the answer.
- **HN2 A second verse for sale**: The workshop sells a plainer one for a lot of money.
- **HN3 Nothing**: It stays a mystery. The most magical, but it's what sends people to a wiki.

## Controls

Seven of the ten gear pieces need no new button: they change what jump and slide do. Only Hook, Dash and Ghost step use the Gear button. So on a controller the whole game fits without taking your thumbs off the sticks.

### Default buttons

Controller names are Xbox ones.

| Action | Keyboard and mouse | Controller |
|---|---|---|
| Move, look | WASD, mouse | Sticks |
| Attack | Left click | RT |
| Second attack | Right click | LT |
| Jump | Space | RB, and A too |
| Slide on the ground, slam in the air | Left Ctrl | LB |
| Gear | Left Shift | L3, and B too |
| Second gear, only with Two Gears | Q | B, which stops being a copy of L3 |
| Reload | R | X |
| Take, knock | E | X when you're next to it |
| Ask what this is | F | Y |
| The book | Tab | View |
| Choose a level-up | 1, 2, 3 | D-pad left, up, right |

### What each gear piece adds

| Gear | New button? | How you use it |
|---|---|---|
| Hook | Gear | Hold to pull, let go to keep the speed. On a controller it accepts a slightly wider aim. |
| Dash | Gear | Tap. It goes where you're moving, or forward. |
| Ghost step | Gear | Tap to go through enemies. During a slide it lasts longer. |
| Double jump | None | Jump in the air. |
| Wall claws | None | Jump into a wall to kick off it. Keep holding Jump to hang for a second. |
| Kite | None | Hold Jump while falling. Slide closes it into a slam. |
| Pogo | None | Hold Jump as you land and you keep bouncing. |
| Skates | None | Always on. Hold Slide to dig in and turn hard. |
| Stilts | None | You can't slide, so Slide on the ground becomes a stomp. |
| Crowd surf | None | Land on enemies still holding Slide and they carry you. Jump to get off. |

### Controller layout (pick one)

- **PL1 Triggers hurt, bumpers move** ★: The table above. You aim, jump and slide at the same time, and slide and jump sit on different hands because you use them together.
- **PL2 Classic**: A jumps, B slides, bumpers do gear and second attack. Familiar, but you stop aiming every time you jump. Good as an alternative preset.
- **PL3 Gear first**: Gear on RB, jump only on A. For people who live on Dash and Hook.

### Making a controller feel good

- **CT1 Shared inputs never clash** ★: If two pieces want the same input, such as Pogo and Kite, the second one moves to the Gear button.
- **CT2 A finger can leave for a moment** ★: Attack and slide stay held for about 0.15 s after you let go, so one finger can go from RT to RB and back without breaking anything.
- **CT3 Aim that slows, never snaps** ★: The camera slows a little when it passes an enemy. Three of the first four weapons are melee, so aiming matters less than usual.
- **CT4 You feel perfect landings** ★: A short, sharp rumble on a perfect landing and none on a bad one. It teaches the timing through your hands.
- **CT5 Same timing for everyone** ★: Landing windows are equal on both, so time trials stay fair. Only aiming gets help.
- **CT6 Back buttons and gyro** ★: Through Steam's own controller settings, so it costs us little.
- **CT7 Everything can be changed** ★: Every button, plus hold or toggle for slide.

## World

In 1899 a city made a deal: while the drums play, nobody dies. Then it banned papangus, so nobody could bring Ash Wednesday. In 1989 somebody filmed the parade, still going. The tape is all that's left of the place, and whoever watches it wakes up inside.

### How the two worlds become one

| In the game | What it is in the story |
|---|---|
| The hub | A costume workshop under the avenue. It's the only place the camera never pointed at. |
| Your small clock | A candle lit by the last person who died properly. A kill sets a dancer free, and their flame joins yours. |
| The picture rotting | The candle is what keeps the tape readable. When it's low, the recording starts to lose you. |
| The 20 minutes | The length of the recording. The King's float gets closer the whole time. |
| Exits | Side streets where the picture is clean. |
| Dying | The tape rewinds to the start. What you left in the workshop stays. |
| Winning | The King dies and the sun comes up. Then the tape keeps recording: that's endless. |
| The crowd | People who should have died ninety years ago. Most of them ask you to hurry. |

### Who are you? (pick one)

- **WY4 The papangu** ★: Ash Wednesday's man, come to end the party. The player never sees who is under the mask, and neither do you. The next answer can still be the secret underneath.
- **WY1 The one who filmed it**: You don't remember going there, but it's your voice behind the camera. Every run you find more of what you did that night.
- **WY2 A dancer whose mask fell off**: You were in the crowd for ninety years. Now you have a face again, and everyone notices.
- **WY3 The tailor's child**: Your family sewed the costumes, and knew what they were for.

### What comes when the candle goes out? (pick one)

You chose something you can't kill. It leaves once your candle is half full again.

- **ZH4 The Neighbour** ★: The only bare face in the game. They walk slowly towards you, through anything, saying they know who you are. If they reach you, the mask comes off. Papangus lose when they're recognised, so you do too.
- **ZH1 The Cameraman**: He walks slowly through walls, filming. Wherever he points, the picture falls apart. If you filmed the tape, he is you, from the first time.
- **ZH2 The hands**: Hands come up through the street and grab anyone on the ground. To survive, stay in the air and keep killing. The purest movement test of the three.
- **ZH3 The Drum Major**: He marches in and every enemy near him moves in time, twice as fast.

### Later maps, from your maybes

- **LM1 The meat market** ★: Farewell to Meat as a district of the same city. Butchers as priests, ribs as walls.
- **LM2 The string theatre** ★: Where the parade's puppets are made. Very vertical, with catwalks and strings to swing on.
- **LM3 The fairground** ★: The open map for Open fair mode, with rides as landmarks.
- **LM4 The TV station**: Where someone tried to cut the tape. Rooms repeat with small differences.

## Candle

Your note was right: two timers are too much to track. So neither is a number any more. The small one is a candle that drains and fills. The big one is the King's float, small on the horizon at first and huge by the end.

### How do you see the small clock? (pick one)

- **CB1 A candle on your weapon** ★: It melts as you wait and grows as you kill. It's where you're already looking, so it needs no bar at all.
- **CB2 A burning fuse**: A bar along the bottom of the screen. The clearest, and the most like a normal game.
- **CB3 One bar for everything**: The candle is your health. Waiting and getting hit drain the same bar. The simplest, but one bad moment costs you twice.
- **CB4 Only the picture**: Nothing on screen. The tape rotting is the only warning. Beautiful, and probably unfair.

## Level-ups

Try it below. Level-ups give the steady, simple upgrades, and doors give the big strange ones. That keeps doors exciting even with a choice on screen every minute.

### What happens to the fight while you choose? (pick one)

- **LU1 The tape pauses** ★: Everything freezes, candle included, with a PAUSE on the screen. About 25 choices per run, so around two minutes of pausing in total.
- **LU2 Slow motion**: The world drops to 10% speed. You choose with 1, 2 or 3 while still falling through the air.
- **LU3 Open it when you want**: Levels wait in a corner until you press a key. No interruptions, but easy to forget.

### Should there be a luck stat? (pick one)

- **LK1 Yes, one stat for everything** ★: Luck raises the chance of rare and legendary items in level-ups, doors and stalls. Easy to understand, and it makes a luck build possible.
- **LK2 Yes, but only for level-ups**: Doors stay predictable. Less risk of breaking the balance.
- **LK3 No, only protection**: No stat. The game just makes sure you don't go too long without something rare.

### Where luck comes from

- **LS1 Level-ups** ★: Luck is one of the normal upgrades. Taking it means giving up power now.
- **LS2 Bad streak protection** ★: Each level-up with nothing rare adds 4 luck until the next rare one. Always on, for everyone.
- **LS3 A lucky perk** ★: 1 point: start with 20 luck.
- **LS4 Borrowed luck** ★: From a cursed door: +60 luck until the next boss, then -30 for the rest of the run.
- **LS5 The Gambler mask**: One of its rare upgrades turns every 10% critical chance into 5 luck.
- **LS6 Black cats**: One hides in each act. Find it without shooting it.

### The normal upgrades

Following your rule that rarer means stranger, legendary versions add something new.

| ID | Name | Common | Rare | Legendary |
|---|---|---|---|---|
| TN1 | **Damage** | +8% | +14% | +20%, and the first hit on each enemy counts twice |
| TN2 | **Attack speed** | +6% | +11% | +16%, doubled for 2 s after a perfect landing |
| TN3 | **Handling** | +8% reload and recovery | +15% | +25%, and sliding reloads instantly |
| TN4 | **Critical chance** | +4% | +7% | +10%, and critical kills splash damage around them |
| TN5 | **Critical damage** | +12% | +22% | +35%, and after a critical kill the next hit is critical too |
| TN6 | **Reach** | +8% range | +15% | +22%, and hits at full range pull enemies in |
| TN7 | **Capacity** | +10% ammo or combo length | +18% | +30%, and one hit in ten is free |
| TN8 | **Shove** | +12% knockback | +20% | +30%, and shoved enemies hurt whoever they hit |
| TN9 | **Slam** | +10% slam damage | +18% | +30%, and a second slam follows |
| TN10 | **Speed** | +2% base speed | +4% | +6%, and kills lift the speed cap for 3 s |
| TN11 | **Health** | +6 max health | +12 | +20, and healing past your maximum becomes a shield |
| TN12 | **Wax** | +5% candle per kill | +9% | +14%, and the candle holds a quarter more |
| TN13 | **Potency** | +8% fire, lightning, rot and so on | +15% | +25%, and effects last twice as long |
| TN14 | **Area** | +6% size of everything that explodes | +11% | +18%, and explosions pull before they push |
| TN15 | **Luck** | +5 luck | +9 | +15, and the next level-up offers five choices |

## Weapons

Every weapon now has its own number of places, and each place its own number of parts. Movement parts clash on some weapons and stack on others.

### Where parts fit

| Weapon | Places | What makes it different |
|---|---|---|
| Shotgun | Muzzle 3, Barrel 4, Trigger 2, Stock 3, Underside 3 | Kickback and Reverse Choke still exclude each other, but Ejector Seat and Skid Plate go with either. |
| Katana | Blade 4, Hilt 5, Sheath 3, Charm 3 | Charm holds two parts at once. All four movement parts sit in different places, so you can combine three. |
| Gauntlets | Fists 10, Arms 5 | Left and right fist each hold a part, so your hands do different things. |
| War hammer | Head 6, Handle 6, Pommel 3 | Few places, big effects. Its movement is mostly in the handle, so you choose one kind. |

### What happens to a part that doesn't fit? (pick one)

- **ST1 Everyone has a sack** ★: You can carry 3 spare parts. Swap them at a workbench door and in the calm after each boss. Mistakes can be undone, and you can start saving for a mutation early.
- **ST2 The sack is a perk**: Costs 1 point. Without it, a part that doesn't fit replaces the old one or is left behind.
- **ST3 Keep everything, swap anywhere**: No limit. The most freedom, and the most time in menus.

### New parts

Five more for each weapon, with extra attention to movement.

| ID | Name | Fits | What it does |
|---|---|---|---|
| SG11 | **Hair Trigger** [Common] (Shotgun) | Trigger | Every shot in a row comes out faster than the last. |
| SG12 | **Brass Horn** [Rare] (Shotgun) | Muzzle | Each shot is also a blast of sound that shoves everyone and sends shots back. |
| SG13 | **Nail Bag** [Common] (Shotgun) | Barrel | Pellets stay inside enemies. Slam and they all burst. |
| SG14 | **Ejector Seat** [Rare] (Shotgun, movement) | Stock | Reloading in the air throws you upward. |
| SG15 | **Skid Plate** [Common] (Shotgun, movement) | Underside | Firing during a slide keeps it going. |
| KT11 | **Long Step** [Common] (Katana, movement) | Sheath | Go a second without cutting and you get a burst of speed. |
| KT12 | **Pendulum** [Rare] (Katana, movement) | Hilt | Cuts in the air swing you around the target and keep your height. |
| KT13 | **Red Thread** [Rare] (Katana) | Charm | Enemies you cut are sewn together. Hurt one and the rest feel half. |
| KT14 | **Wind Cutter** [Common] (Katana, movement) | Charm | Cutting while you fall slows the fall. |
| KT15 | **Paper Charm** [Rare] (Katana) | Charm | Once per act, a hit that would kill you is cut in half. |
| GT11 | **Slingshot** [Common] (Gauntlets, movement) | Arms | Punch a wall and you're thrown off it. |
| GT12 | **Handstand** [Rare] (Gauntlets, movement) | Fists | You land slams on your hands, and can jump again at once, higher. |
| GT13 | **One-Two** [Common] (Gauntlets) | Fists | Alternating left and right makes you faster until you break the rhythm. |
| GT14 | **Tug of War** [Rare] (Gauntlets) | Arms | Punching two enemies chains them. They slam together a moment later. |
| GT15 | **Borrowed Face** [Legendary] (Gauntlets) | Fists | Punch the mask off a special enemy and use its power for 10 s. |
| HM11 | **Wrecking Swing** [Common] (Hammer, movement) | Handle | Swinging during a slide spins you onward without losing speed. |
| HM12 | **Hot Iron** [Rare] (Hammer) | Head | The longer you fall, the hotter it gets. It lands as an explosion. |
| HM13 | **Gravedirt** [Common] (Hammer) | Pommel | Slams throw up a wall of earth. It blocks shots, and you can jump off it. |
| HM14 | **Weather Vane** [Rare] (Hammer, movement) | Pommel | In the air, the hammer pulls you towards the biggest crowd. |
| HM15 | **Hollow Head** [Rare] (Hammer) | Head | Swallows a weak enemy, then spits it out with the next swing. |

### Secret parts

They fit in any place. The game shows only a silhouette and a hint until you've earned them.

| ID | Name | What it does | How you earn it |
|---|---|---|---|
| SG16 | **Thirteenth Shell** [Secret] (Shotgun) | Every 13th shot is fired by someone else, from behind whatever you're aiming at. | Finish off the King with a melee bash. |
| SG17 | **Second Mouth** [Secret] (Shotgun) | The gun eats what's on the floor and picks its own load each reload, always one you don't own. | Feed 1,000 bodies to the Meat Grinder. |
| KT16 | **Same Face** [Secret] (Katana) | A cut on one enemy lands on every enemy of the same type in the room, much weaker. | Kill 100 Revellers in one run without a single critical. |
| KT17 | **Nameless** [Secret] (Katana) | The blade disappears. Everyone you pass falls apart when you stop moving. | Win with no parts on the katana. |
| GT16 | **Heavy Heart** [Secret] (Gauntlets) | Your fists beat like a heart and hit everything near you. The lower the candle, the faster they beat. | Survive a full minute with your candle out. |
| GT17 | **Applause from Below** [Secret] (Gauntlets) | Hands rise wherever you've slammed and hold the crowd still. | Kill 50 enemies without touching the ground. |
| HM16 | **The Drum** [Secret] (Hammer) | Hitting the floor throws every enemy into the air, where they take triple damage. | Beat the Judges without being hit. |
| HM17 | **Gallows** [Secret] (Hammer) | The hammer hangs in the sky and falls where you look. | Stay in the air for 60 seconds. |

### Pivot items

The rare, great finds you asked for. At most one appears per run, behind a double or cursed door, and it should make you rethink everything.

- **PV1 Third Arm** ★: A fourth part, in any place, even one that's taken.
- **PV2 Black Powder** ★: Your weapon carries two loads at once.
- **PV3 The Understudy** ★: A second weapon you don't choose appears on your back. It has no parts, but it uses your load.
- **PV4 Cut Strings** ★: Jump as many times as you like in the air. Your candle burns 50% faster.
- **PV5 Crown of Teeth**: Your damage grows with the money you carry, and exits no longer open for you.
- **PV6 Stage Fright**: Special enemies become normal ones, and every tenth normal one becomes special.
- **PV7 Rewound**: The last three doors open again, all at once.

### Glass, without the breaking

- **MS15 Thin Skin** ★ [Rare]: Blades. Double damage, and you take 50% more from every hit.
- **MS16 Bare Chest** [Rare]: Blades. Damage rises the longer you go without being hit, up to triple. One hit resets it.

### Mutations at full strength

The bar I used: a mutated weapon clears a normal act 3 room in about 15 seconds. You paid 3 points, found the recipe and survived to act 3, so it should feel like winning.

- **MZ0 The recipe parts are absorbed** ★: Mutating frees the places those parts used, so you can fill them again. This applies to every mutation.
- **MZ1 Event Horizon** (Reverse Choke + Magnet): One shell. Everything in the arena is dragged to one point and crushed. Bosses are held for 3 s.
- **MZ2 Brood Mother** (Meat Grinder + Rot): No more ammo. The gun eats bodies and lays up to 40 crawling shells that hunt, burst and lay more.
- **MZ3 Constellation** (Falling Star + Twin): Unlimited dashes in the air. Every kill leaves a star, and landing cuts along every line between them, across the whole arena.
- **MZ4 Tax Collector** (Headsman + Thin Skin): Up to 30 severed heads orbit you, cutting and blocking shots. Let them all go at once and they come back.
- **MZ5 Puppeteer** (Winch + Too Many Hands): Your punches put enemies on strings, up to 20. They fight for you, and you can swing them all at once.
- **MZ6 Applause** (Clap + Open Hand): Two hands the size of houses follow yours. One clap kills every normal enemy between them.
- **MZ7 Cathedral** (Church Bell + Anvil): The hammer grows with every kill while you're in the air. When you land, it rings, and the ring reaches the whole arena.
- **MZ8 Sinkhole** (Aftershock + Meteor): Slams remove the floor for good. The crowd falls, you bounce off the edges, and the hole keeps growing.

## Masks

Two things you asked for: a version of Graduation that belongs to meta-progression, and a clear line between what must be brought and what can be found.

### What mask slots cost now

Everyone starts with one, so the bulk price begins from there.

| Slots in total | Points |
|---|---|
| 1 | Free |
| 2 | 1 |
| 4 | 2 |
| 6 | 4 |
| 9, with Walking Shelf | 5, and one part slot. It was two, back when weapons had five |

### What does a mask door offer? (pick one)

- **MD1 It reads your belt** ★: With an empty slot, three choices: two masks and one rare upgrade for a mask you wear. With no empty slot, three upgrades. The door is never wasted.
- **MD2 You choose at the door**: It asks first: new mask, or upgrade?
- **MD3 Two kinds of door**: One for masks, one for upgrades. Clearer, but more doors that don't help you.

### Graduation, moved to between runs (pick one)

Bring a mask to level 8 with both rare upgrades, and leave alive. Then what?

- **GR1 It hangs on the wall and changes** ★: The mask gets a second face: a different base effect you can choose from then on. Every mask becomes two, and you unlock the variety by mastering each one.
- **GR2 It becomes a small perk**: You can bring its level 1 effect as a 1-point perk without using a mask slot.
- **GR3 It teaches the others**: Every three finished masks, new masks start one level higher.

### The line

If it changes the rules of the run, you must bring it. If it makes you stronger, you can find it. If it would turn your build upside down, you can only find it.

| Only in the loadout | Both | Only in the run |
|---|---|---|
| Your weapon | Common and rare parts | Legendary parts |
| Your movement gear | Shapes and loads | Cursed items |
| The Catalyst for mutations | Masks | Pivot items |
| Wildcards, bans and packs | Mask slots, through curses and binding | Rare mask upgrades |
| Perks | Luck | Recipe pages and relics |

### Is the line in the right place? (pick one)

- **LN1 Yes** ★: The loadout sets the rules, and the run brings the power and the surprises.
- **LN2 Let more be found**: Perks and a second piece of gear could also appear in runs, rarely.
- **LN3 Lock more away**: Some rare parts and masks only appear if you brought their pack.

## Names

Each word has three candidates: one from the costume workshop, one from the body and one from the tape. You can mix them, or type your own. The text below rewrites itself with your choices.

### Words of the game

| ID | What | Workshop | Body | Tape | My pick |
|---|---|---|---|---|---|
| WD1 | Magazine load | Powder | Blood | Footage | Powder |
| WD2 | Magazine shape | Rig | Gut | Reel | Rig |
| WD3 | Weapon part | Prop | Bone | Splice | Bone |
| WD4 | Tome | Mask | Face | Role | Mask |
| WD5 | Rare mask upgrade | Stitch | Scar | Line | Scar |
| WD6 | Movement gear | Footwork | Legs | Jump cut | Footwork |
| WD7 | Perk | Ribbon | Nerve | Note | Ribbon |
| WD8 | Wildcard | Fool | Tumour | Outtake | Fool |
| WD9 | Loadout | Costume | Body | Casting | Costume |
| WD10 | Loadout point | Pin | Rib | Frame | Pin |
| WD11 | Upgrade pack | Trunk | Organ | Cassette | Trunk |
| WD12 | Money | Sequins | Gold teeth | Clean footage | Gold teeth |
| WD13 | Luck | Favour | Gut feeling | Glitch | Favour |
| WD14 | Candle, the small clock | Wick | Pulse | Tracking | Wick |
| WD15 | Catalyst | Ash | Heart | Master copy | Ash |
| WD16 | Mutation | Unmasking | Rebirth | Director's cut | Unmasking |
| WD17 | Workbench | The Seamstress | The Surgeon | The Editor | The Seamstress |
| WD18 | Vault door | The Jeweller | The Dentist | The Archive | The Dentist |
| WD19 | Relic | Keepsake | Remains | Lost reel | Keepsake |
| WD20 | Rarities | Worn, Fine, Royal, Haunted | Raw, Rare, Prime, Rotten | Copy, Broadcast, Master, Corrupted | Worn, Fine, Royal, Haunted |

### Items

| ID | What | New name | Old name | My pick |
|---|---|---|---|---|
| NA1 | Mask | The Buzzard | Falcon | The Buzzard |
| NA2 | Mask | The Eel | Snake | The Eel |
| NA3 | Mask | The Fallen | Comet | The Fallen |
| NA4 | Mask | The Toothless | Miser | The Toothless |
| NA5 | Mask | The Cheat | Gambler | The Cheat |
| NA6 | Mask | The Porcelain Bride | Glass Heart | The Porcelain Bride |
| NA7 | Mask | The Butcher | Butcher | The Butcher |
| NA8 | Mask | The Beggar | Empty Hand | The Beggar |
| NA9 | Mask | The Runaway | Tailwind | The Runaway |
| NA10 | Movement | Meat Hook | Hook | Meat Hook |
| NA11 | Movement | False Step | Dash | False Step |
| NA12 | Movement | Dead Man's Leap | Double jump | Dead Man's Leap |
| NA13 | Movement | Greased Soles | Skates | Greased Soles |
| NA14 | Movement | Cat Nails | Wall claws | Cat Nails |
| NA15 | Movement | Thin Blood | Ghost step | Thin Blood |
| NA16 | Movement | Coffin Springs | Pogo | Coffin Springs |
| NA17 | Movement | Flayed Kite | Kite | Flayed Kite |
| NA18 | Movement | Bone Stilts | Stilts | Bone Stilts |
| NA19 | Movement | Pallbearers | Crowd surf | Pallbearers |
| NA20 | Load | Cinder | Ember | Cinder |
| NA21 | Load | Live Wire | Spark | Live Wire |
| NA22 | Load | Lodestone | Magnet | Lodestone |
| NA23 | Load | Thunder | Quake | Thunder |
| NA24 | Load | Knell | Bell | Knell |
| NA25 | Load | Evil Eye | Tracer | Evil Eye |
| NA26 | Shape | Stump | Stub | Stump |
| NA27 | Shape | Garland | Belt | Garland |
| NA28 | Shape | Trumpet | Tube | Trumpet |
| NA29 | Shape | Crescendo | Ramp | Crescendo |
| NA30 | Shape | Streamer | Helix | Streamer |
| NA31 | Shape | Dead Weight | Lead | Dead Weight |
| NA32 | Shape | Bandages | Wraps | Bandages |
| NA33 | Shape | Two-Faced | Twin Head | Two-Faced |
| NA34 | Perk | Not Yet | Second Wind | Not Yet |
| NA35 | Perk | Soft Knees | Soft Landing | Soft Knees |
| NA36 | Perk | Magpie | Collector | Magpie |
| NA37 | Perk | Take a Bow | Showoff | Take a Bow |
| NA38 | Perk | First in Line | Early Bird | First in Line |
| NA39 | Perk | Swallowed Teeth | Insurance | Swallowed Teeth |
| NA40 | Perk | Empty Pockets | Light Bag | Empty Pockets |

## Build it

Most of the big questions are answered. What we can't answer on paper is whether moving feels good, so I think the next step is a grey room you can run around in.

### The first prototype, and what stays out

|  | Grey room | Clock test | First full run |
|---|---|---|---|
| Movement | Slide, jump, slam, slopes | Plus Dash | Plus three more |
| Weapons | Shotgun, no parts | Shotgun and katana, 3 parts each | All four, about 8 parts each |
| Enemies | Dummies to bounce on | Reveller, Sprinter, Spitter | All eight, plus two special types |
| Systems | None | Candle and level-ups | Doors, masks, one boss, one exit |
| Look | Grey, with the retro filter | Same | First pass of the avenue |
| The question | Is moving fun by itself? | Do you want one more go? | Do two runs feel different? |

### What next? (pick one)

- **NX1 Build the grey room** ★: I start on the movement prototype, and we tune it together by playing.
- **NX2 One more design round**: We finish the open questions first.
- **NX3 Both**: I build the grey room while you answer a smaller round five.

### Which engine? (pick one)

- **GE5 Rust and raylib** ★: Your idea, and my new pick. You already use raylib 6 from Rust, the look needs little from an engine, and the movement has to be hand-made anyway. The price is in the table below.
- **GE1 Godot**: The plan B. Free and open source, light, and works well on Linux, which you use. A retro look suits it, and its files are plain text, so I can work on them directly.
- **GE2 Unity**: More ready-made assets and tutorials for shooters. Heavier, with a licence to keep an eye on.
- **GE3 Unreal**: The best shooting tools out of the box, but heavy, and made for a very different look.
- **GE4 Your own, in another language**: Go, for example, which you've also used with raylib. Its pauses to clean up memory are a small risk in a game about timing.

### What Rust and raylib leaves to us

| Piece | How hard, and the plan |
|---|---|
| Movement and collision | Medium. We'd write it in any engine, because the feel is the game. |
| Levels | Medium. Build them in TrenchBroom, a free editor for Quake-style maps that runs on Linux, and write a loader. |
| Menus | The real cost. The loadout, book, level-ups and stalls are a lot of screens, and raylib gives almost nothing for them. |
| Shadows, particles, blood | Medium. A few small shaders. Flat colours help a lot. |
| Animation | Easy. raylib 6 can blend two animations, and stiff papier-mâché limbs hide the rest. |
| Tuning | Easy, and do it first. Speeds and timings live in a file the game reloads while running, because Rust takes a while to rebuild. |
| Rumble | Easy, but raylib's default desktop build ignores it. Its SDL version supports it. |
| Consoles | Hard. There's no ready-made path. Fine if PC and Steam Deck are the goal. |

### Light enough for old computers

Goals, not measurements. The grey room is where we find out.

- **TG1 An old laptop is the minimum** ★: 60 frames a second at 720p on built-in graphics from around 2013.
- **TG2 Under 300 MB** ★: Flat colours need few textures, so most of it would be music.
- **TG3 60 enemies at once** ★: About 500 triangles each. Enough for a crowd, and the crowd further away can be fake.
- **TG4 Same game at any frame rate** ★: The simulation always runs 120 times a second, so a perfect landing is equally hard on a slow computer.
- **TG5 Old bodies join the street** ★: Bodies and blood stay for the whole run, which could get heavy. Once a room is over they become part of the map's model.
- **TG6 One real shadow light** ★: Everything else gets a simple blob underneath.
- **TG7 The rules don't know about raylib** ★: Movement, items and runs live in their own Rust package with no drawing code. It's easy to test, and it could move to another engine if raylib becomes a problem.
- **TG8 Automatic resolution**: The picture gets less sharp for a moment instead of slowing down.
