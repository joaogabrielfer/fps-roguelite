# Untitled FPS roguelite: what is set

Only things João has decided go in this file. Proposals live on the pages in `board/` and move here once agreed. Two files keep the details: [board/said.md](board/said.md) has every message in João's own words, and [board/agreed.md](board/agreed.md) has the full text of every item João said yes to, where this file only has the name.

Last updated: 2026-12-23, after the relics report

## The game in one paragraph

A single-player FPS with roguelite and deckbuilder elements. Fights feel like Ultrakill and Doom. Power inside a run grows like Megabonk, Vampire Survivors and Balatro. Progress between runs works like Hades, with a loadout built like Black Ops 2's Pick 10.

## Goals

- Runs are quick and full of dopamine.
- Movement is easy to get OK at and hard to master. Players who master it fly through the maps.
- Every run's weapon feels different, even when you pick the same one twice.
- No clear-cut meta. Items carry small extra bonuses to balance them against each other.
- New players are never overwhelmed. Things unlock gradually.
- **Nobody needs a wiki.** Almost everything can be discovered inside the game, partly through the recipe book. The exceptions are relics, and maybe some other rare finds, which get an enigmatic hint on how to find them.
- **Lightweight,** so a lot of computers can run it, and **high frame rates** on the ones that can, since it's a fast FPS.
- **Controllers in mind** from the start, even with all the movement options.
- **Data-driven,** so adding items is easy and people can make mods.
- **Agents can play all of it without a window,** so lots of them can test every part of the game.

## Words

| Word | Meaning |
|---|---|
| Papangu | Who you play |
| Costume | What you wear. It decides how many pins you get, and it can change the rules |
| Pin | A point of the Pick 10. You spend pins on everything you bring. A pin is **not** a perk |
| Perk | A small lasting advantage you bring. It costs 1 or 2 pins |
| Wildcard | Breaks one rule of the Fitting. It costs 1 pin |
| Item, relic, one-of-a-kind item | The three kinds of item, see [Items](#items) |
| Candle | The small clock |
| Mask | A tome |
| Stitch | A mask's rare upgrade |
| Powder, Rig | A magazine's load, and its shape |
| Ash | The Catalyst for mutations |
| Gold teeth | Money |
| The Dentist | The vault door |
| Relic | A rare item. For a while they were called ex-votos, and João prefers relic |
| Second attack | What the right button does. Each weapon has several, one at a time |
| The Fitting | The loadout screen |
| Worn, Fine, Royal, Haunted | Common, rare, legendary, cursed |

These stay plain: part, movement gear (or just gear), perk, wildcard, luck, mutation. All 40 new item names from round 4 are in.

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
- **More for the weather, agreed:** splashes on the ground when it rains harder (small flat pictures), clouds in front of the moon in a storm, soft lightning far away, dirty water running down walls, and longer slides on wet ground. How often it changes stays as it is.
- **What you don't know yet shows a question mark.** In menus: a black shape once you've seen it, only a question mark before.
- **A red question mark over a door** is a room you know nothing about. It is only for special things, so a small boss never waits there any more. The first use is the person with a costume, and the same room can hold other things later, such as ash for a mutation. João has seen it and it's good.
- **Every kind of thing is made of one material:** masks are carved wood, stitches thread on cloth, parts metal and leather on a leather roll, level-ups printed paper, gear iron and rope, magazines tins with a painted lid, mutations ash, money gold teeth, what hurts you a strip of red cloth, perks shiny metal badges. Money and the candle never are a card.
- **Kills have a small sound of their own,** quiet and never tiring.
- **Sounds are real recordings,** mixed for the game. A band plays some streets away, louder with the crowd and slower when your candle goes.
- Camera and hit effects that other fast shooters have, such as tilting when you move sideways. The picks are under Feel.
- **The music** has the quick, rewarding sounds of a survivors-like, the quality of Hades and a faint memory of frevo. It reacts to how you play.
- **Every song has a calm version:** the same tune played again by three or four people, half as busy. It plays in a cleared street, in the shop and while you choose cards, and turns into the full song on the next bar.
- **What the band reacts to:** burning your candle brings a wild solo of the saxophone or trumpet. Kills in a row without being hit bring one more player each, and a hit sends one home. With the candle nearly out there's only the bass and one voice. **Each act has its own song.**
- **More music, and it follows the night.** João wants more different and better songs and sounds. Reacting means above all that **the intensity changes**: calm, people come, hot, the candle nearly out, silence, everything back. The clip of a whole night was the closest to it so far.
  - **Our own style comes first.** Frevo, maracatu and other real styles only colour it.
  - **Every song has its own melody,** not only its own beat.
  - **Two songs to work with:** a heavy one, half as fast, and a fast one in sevens.
  - **Intensity like in Hades:** in a fight the drums come in, after it they stop and a part of the band goes on, each time another one. **Songs get bigger towards the boss,** and the boss gets all of it.
  - **Both songs are full ones** of more than two minutes, as a showcase. The game uses parts of them. The fast one is good as it is.
  - **The heavy one has more saxophones and several solos of them, and may be weirder,** like the music of Hades 2. Its first half gets something different, because masking it didn't help. Synths are fine if they stay subtle, and some parts get dirtier with heavier drums.
  - **The sounds of a fight play along with the song.** Kills in a row play its tune, the last kill of a room ends the phrase, and the bell of a kill follows the chord: all three on, and a little subtle. Four more can be turned on: shots push only the guitars aside, the brass every fifth kill, more takes of the same sound, a warning instrument for each kind of enemy. All of them are switches in the menu, and turning one on there plays it.
  - The music is made the way a musician would: with research and interesting ideas.
- Maybe: frevo umbrella as the Kite, careta Latecomers, frevo that follows your speed.

## Scope

- **First version:** a single map and a single run.
- **Build order:** grey room (movement, whip and shotgun, no systems), then a candle test (Reveller, Latecomer and Fire-Eater in the Bandstand and the Clothesline Yard, with candle, level-ups and the Neighbour), then one full run. The candle test asks one thing: do you want one more go?
- **Photo mode, early,** to film the game while it's being made, and later for a trailer.
- **Many more maps, in a random order,** so every run feels like its own. First by hand, then variants of each. The same map may come twice in a run if it looks different the second time. **The next one is Cemetery Hill.**
- **Later, a map editor,** so maps are quicker to make and there can be more of them, and more different ones.
- **What you carry, when you pause:** every perk, weapon and find of this run, next to a 3D model of your character. A first version is in the game, on Tab. All your numbers are a paper tucked away at the edge of the screen, with only pictures and percentages. The paper is a thin strip that covers basically the whole height of the screen. Point at it, go right past the masks or press a button, and it's like bringing the paper over, with a nice sound. The short numbers of the strip must not stay next to the full sheet as an odd column: they go away, or become part of it.
- **What to build next,** in this order: 1. the small screens and the weather, 2. items and the parts that bring second attacks, 3. the candle, 4. the revolver, 5. nights at their full length, by far the largest, 6. the Fitting, with the workshop as the menu, then costumes. João said to start building on 23 December.
- **Later:** meta-progression across new maps, with Hades-style discovery, and more game modes: Boss night and Open fair, maybe One candle.
- **Maybe later, one file to give away.** All the defaults and pictures are inside a small program. It asks where to put `data/` for those who want to change things.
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

- **The 10 launch pieces:** Meat Hook (Hook), False Step (Dash), Dead Man's Leap (Double jump), Greased Soles (Skates. Hard to stop, and hard to steer on the ground. You mostly move with them in the air), Cat Nails (Wall claws), Thin Blood (Ghost step), Coffin Springs (Pogo), Flayed Kite (Kite), Bone Stilts (tall, can't slide, slams twice as hard) and Pallbearers (Crowd surf, enemies carry you).
- **Ballast is in:** you're heavy. Nothing pushes you, slams break weak floors, 20% more health. **It felt weak (message 219): a slam also sends out a shockwave, and you're a bit slower than before.**
- **Coffin Springs need a rework,** because jumping again and again is faster today. One idea from João: a slam throws you twice as high.
- **False Step:** a longer dash, and it grows with your speed, or there's no reason to dash when you're fast.
- **All seven missing pieces get built** as on `board/sprint-3.html`. First Meat Hook, Dead Man's Leap, Cat Nails and Thin Blood. **Flayed Kite has to be balanced: never full free flight.**
- **A button to see yourself from outside for as long as you hold it.**
- **Three pieces get better while the candle burns:** Greased Soles leave a trail of fire. False Step leaves a burning copy of you behind, and everyone runs at that one for two seconds. Coffin Springs bounce twice as high, and each landing throws a ring of fire.
- **Comet Tail, the eleventh piece,** is made for burning: every press of C throws you the way you're going, and each press in a row throws harder.
- Maybe later: Bone rail, Heart in a jar.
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
| Second gear | F | B |
| Reload | R | X |
| Take, knock | E | X |
| Burn the candle | C | Y |
| Book | Tab | View |
| Level-up cards | 1, 2, 3 | D-pad left, up, right |

- Only Meat Hook, False Step and Thin Blood use the Gear button. The other seven change what jump and slide do.
- If two pieces want the same input, the second moves to the Gear button.
- Attack and slide stay held for about 0.15 s after letting go.
- Aim slows near enemies and never snaps. Landing timing is the same on every device. Perfect landings rumble.
- Back buttons and gyro through Steam. Every button can be changed.
- The mouse speed uses Fortnite's scale, so a number from there works here.

## Maps

- Ultrakill-style levels, mixed with more open segments and maybe some fully open maps later.
- **First map:** a town on a hill. A chain of closed arenas joined by movement routes, with wide-open pockets. You enter by the water and the parade is at the top, with the King's float climbing the other side.
- **Handmade rooms in a new order.** Each act picks from its own rooms, and each room has a few variants, such as a blocked stair or no lamps. You learn rooms, not routes. It needs about six per act.
- **Four heights for every map:** 1.4 m is a normal jump, 2.8 m a jump out of a slide, 6.4 m a perfect slam and jump, 10.4 m two of them in a row.

**The three acts are three different worlds:**

| Act | Light and place | Who comes | How they're dressed | Song |
|---|---|---|---|---|
| Low Town, the water | As now: night, sea, orange lamps. Low, flat, narrow | Reveller, Latecomer, Underfoot | Paper: one hit and it tears | The heavy one |
| The Slopes, the procession | No lamps, hundreds of candles, violet cloth, bells, rain running down the stairs. Every room is one long hill to slide down | Reveller, Fire-Eater, Stilt Walker, Paper Bird | Wax: the first hit only cracks the shell | A new slow one: old organ, bells, low voices, in our style |
| The Avenue, the parade | Bright, red and gold, big lamps, confetti, a crowd that shouts. Floats drive through the room, you can ride on them or be run over. Wide and long | Reveller, Huddle, Big Head, Standard-Bearer, Trombone | Gold: harder to kill, drops more teeth | The fast one |

The Slopes come first, beginning with the Long Stairs. The ways between acts (rooftops, the big slope, the runaway cart) come with the acts.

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
- **Two clocks.** A small one that drains and that kills refill, and a big one of **about 20 minutes** that ends with the King. Winning removes the big one: that's **endless mode**, and every normal run has it.
- **The small clock is a candle on your weapon,** never a number to track. It visibly shrinks and grows, in a cage whose lowest quarter is red. In that quarter its light drops a lot and beats like a heart.
- **It burns with the crowd:** the more enemies are alive, the faster. An empty street hardly costs anything. Rooms get more enemies as you go.
- **The Neighbour costs health** and then leaves for a while, instead of ending the run at once. Candle and health should both matter.
- **New things are explained the first time,** and the game waits while you read. It can be turned off.
- **At zero, the Neighbour comes for you:** the only bare face in the game, who can't be killed and walks through anything. It is pretty hard to deal with:
  - You can keep killing, and once the candle is over 15% it goes away. Each time it comes back you need a little more, up to 45%. After that it only leaves when you leave the room.
  - It comes out of the closest door, it's faster each time, and you can't burn the candle until it's gone.
- Fairness rules: double refill when nearly out, paused at doors and on routes, drains faster each act, overflow becomes money, bosses refill it as they lose health. Maybe: tougher enemies refill more.
- **The candle matters more than it did.** A tiny bit harder, never annoying. Light from the people you kill flies into it, brighter while kills follow each other, and a streak feeds it a little more.
- **The candle is speed.** The more of it you have, the higher your top speed. 36 with a full candle to start with, because 41 is faster than any street was built for, and running speed with an empty one.
- **Burning it on purpose.** Everyone has a button for it. One press burns for a short while, one second, and you can press it again and again to burn longer, up to five. Every press makes a sound and shows on your hands. Burning until you press again, for a fixed time, and holding the button are kept as options. While it burns the candle goes down much faster, and you run and speed up faster. It doesn't make you hit faster. You see clearly that it burns. The button is C, or Y on a controller. It works in the grey room too.
  - To be tried like this: you run half again as fast, pick up speed at once, and your top speed is the one of a full candle. It burns four times as fast. It stops by itself at the red quarter.
  - **How it looks:** the flame of the candle reaches out, gets warmer colours and wraps your arms and hands. Strong and bright, real flames and not strings. It leaves a trail behind you. Wax flies off, there are sparks where your feet touch the ground, and the candle drips a lot.
  - The view gets wider while you burn, never narrower. Wax drops stay on the ground as small flames, and the band plays faster.
  - Wildcards and costumes that change the candle can block it, and block the gear for it. Akimbo blocks burning, Comet Tail and anything that makes the candle taller. Second Wick makes the button do nothing. Bone Stilts and Greased Soles never go together. The Widow's Dress and Short Candle can still burn, it just ends sooner. In the Fitting the blocked thing is grey and says why.
- **Some things you only see with enough light.** Only extras, never the way forward.
- **Wax can be a reward** behind a door: a taller candle for the rest of the run.
- **Things to find for it:** Bellows (ramming someone makes the flame flare and burns everyone close), Second Wick (burns twice as fast, everything you do is a third stronger), Snuffer (put it out for 3 seconds: nobody sees you, and lighting it again hits everyone near).
- **Two ways to play with it:** one where it goes up and down a lot and you gain from that, one that saves up as much as it can.
- It never hides enemies, never blocks the way forward, and never burns in shops, at doors or while you choose.
- **A run takes 20 minutes from the very first one.** Longer nights come after winning, see [After the first win](#after-the-first-win).
- **Rooms with a miniboss are optional** and pay better. At most one in each act.
- **A boss may just walk by** in a normal room, like the Homem da Meia-Noite. Hit them and it's a fight with good rewards. Leave them alone and they walk on.
- **Level-ups offer 1 of 3 choices** on screen, as in Megabonk. Mostly normal weapon upgrades of different rarities, and rarely a mask if there's an empty hook. To be tried before anything automatic. Everything pauses while you choose. All 15 normal upgrades from round 4 are in.
- **Luck** is one stat for level-ups, doors and stalls. It comes from level-ups, a perk, a cursed door that lends it, and The Cheat mask. No protection against bad streaks. Maybe: black cats.
- **As many rooms as you manage.** Bosses come at set minutes and the King at 20, so being fast earns more doors. The clock stands still once everyone in a room is dead, until you're in the next one. Enemies get tougher per room, never per minute.
- **A room is over when everyone is dead.** The last three walk to you, so you never search.
- **Three acts, then the King.** Going on after him is described below.
- Health comes from aggression.
- **Doors show their reward.** Kinds: Part, Magazine, Stitch, Vault (money), Double door (miniboss with two rewards), Cursed door, Shop and smith, and Mask (new masks if you have a hook free, and mask upgrades). Maybe: Training, Gear upgrade.
- **Bosses show on the doors.** A small skull means a small boss is behind it. A big skull means the next room is a boss.
- **Difficulty is one of the level-ups,** as in Megabonk: more enemies come.
- **What a door costs you** is shown on a red strip, with its picture, before you go in and while you choose. When the choice closes, the strip turns into a small red patch with only the picture. The full text is in the inventory. The patch is as big as the mask signs and sits in a row above them.
- **Rarer means stranger,** not just bigger numbers. Applies across the game.
- A stall on the route sells masks for money you would otherwise take home.

### Items

There are three kinds, and all of them are items. No other new kinds of powerups: something new has to fit one that exists.

- **Item.** Comes up among the level-ups, about one time in six, and at the stall. It does one thing you can say in a sentence without a percentage. You can have any number, never the same twice. First ones: Firecracker String, Church Key, Paper Umbrella, Loose Tooth, Candle Stub, Marching Drum, Rooster, Rum Cake, Rope Belt. The sugar cane juice (caldo de cana), another hook and things like them are items too.
- **Relic,** the rare item. You find about one in every one and a half runs. Never among the level-ups. There are two sorts with one name:
  - Some only count if you get out alive, and open maps and story, with a verse as their hint. They have a small house stamped into the corner.
  - Others are strong in the run itself:
    - **Lead Sash:** you hit twice as hard. Every metre you make faster than running takes a bit of it away, and it comes back while you walk
    - **The Good Hand:** when your second attack kills somebody, you can use it again at once
    - **Wedding Rings:** the two people closest to each other share every wound
    - **Letter to Yourself:** where you died last time lies one of the things you had on you
    - **Black Wick:** in the red quarter of the candle you're as fast as with a full one
    - **Drowned Rosary:** every tenth kill, the whole room kneels for a second
    - **The Thirteenth Chair:** there's a small boss in every act, and what they leave is always Royal
- **One-of-a-kind item.** Turns a run upside down. **Only about once in 15 to 20 runs,** and stronger than what's written here, because it's that rare. At most one per run, only behind a double door, a red one or a small boss:
  - **Third Arm:** one more part than usual, in any place
  - **Black Powder:** two loads at once
  - **The Understudy:** a second weapon you don't choose
  - **Cut Strings:** jump in the air as often as you like, but the candle burns 50% faster
  - **Crown of Teeth:** the teeth you carry make you stronger, but no exit opens for you
  - **Stage Fright:** special enemies become normal, and every tenth normal one special
  - **Rewound:** the last three doors open again, all at once

**How they look:** an item is a printed card on its side, and the real thing hangs from its bottom right corner like a charm on a keyring, as a 3D model. That fits in with the level-ups, where it looks good.

- **A relic is on a metal card.** A one-of-a-kind item has no card, only its name on metal.
- **The models are cut in flat planes and painted by hand.** The first ones looked generated. Only the items change, masks, parts and gear stay as they are.

### The tents

One smith does it all, in four tents on one square. The ones you can use have a light on.

- **The stall:** items, masks and wax for teeth. Somebody else sells there, as now.
- **The bench:** swap your parts, or sell them. You always see it, also with nothing in your sack.
- **The needle:** two finished masks become one, for a single hook.
- **The black tent:** your weapon and its parts go into the fire with the ash.

Ash you find in a run and don't use stays with you for the next one.

### After the first win

Longer and harder nights are for people who have already won, like heat in Hades.

- A night is **20 minutes, then 25, then 30.** The long night and the longest night have to be won in that order. Enemies and the last boss get stronger with them, so the end is harder even though you had more time.
- After those, it opens into a tree of handicaps, with some parts that go straight. Which ones you choose decides how the end gets harder: another half for bosses, stronger enemies, and so on.
- The tree has four arms:
  - **The crowd:** Fuller Streets (more people from the second act on), Special Ones Early (from the first act on), Well Dressed (everyone wears what they'd wear one act later)
  - **The bosses:** they know their extra trick, they get up once more, two at the end of act 2
  - **The candle:** a third shorter, the Neighbour stays longer, no extra wax when it's nearly out
  - **You:** two parts, no shop, only red doors
- **Three ready-made nights** for those who don't want to put their own together: Fat Tuesday (everything from the crowd), Command Performance (everything from the bosses), Blackout (everything from the candle).
- **The daily run:** everyone gets the same night, made from the date, so it works without internet. Try as often as you like, the first one counts. What counts is how far you got, then your time.
- **What a harder night pays: things to wear, songs, teeth, and a page of the story.** Never extra pins.
- **Trims** are what looks different, and never change a number: your sleeves and gloves, paint and ribbons on the weapon, the candle and its cage, songs for the band, things that stand in the workshop. A costume keeps its own shape, a trim only changes cloth and colour. **Not a priority,** João on 24 December.

### After the King

**Every normal run has this,** also the first ones. When the King falls you ring the bell and go home with everything, or walk on into the ash. A harder night keeps what you had switched on. A second parade, with ash falling. A normal run stays around 20 minutes, and only a build that deserves it goes further.

- No big clock. The candle burns twice as fast.
- Enemies get about 20% tougher every chamber and rewards about 25% bigger. Both add up on themselves.
- **An exit every three chambers.** Pass it and it closes behind you.
- The King drops a second Ash, so a second mutation is possible.
- No more Worn level-ups.
- Each exit you refuse gives all enemies the power of one of your masks.
- Every six chambers, two bosses return together.
- Haunted items get common, and two relics exist nowhere else.
- The ash gets deeper and the colours leave, so you see how far you are.

### Weapon

- One per run.
- **First six:** whip (the default), shotgun, facão, gauntlets, war hammer, revolver. Each melee weapon has a way to hit at range. The facão is the katana with a new name and the same parts.
  - **How the gauntlets hit.** One blow after the other, never the same twice: right, left, a hook, and at last both hands down on the head, which is much heavier. A bit slower and heavier than at first, with more impact. Lift is an uppercut with the right hand and throws people high. Whoever it hits always goes higher than you are, also when you're in the air. Heavy ones go up less. You can hit whoever you threw into the air: a punch jumps up to them. They should feel a bit like the gauntlets in Hades. Some of their parts play with the row.
- **The whip:** a crack in a straight line, 9 metres long. The last three metres hurt two and a half times as much and also hurt everyone next to the one you hit, and the crosshair shows when someone is in them. It's weak up close. The second attack catches an enemy. How fast they fly afterwards decides how much it hurts them and whoever they hit, so speed takes out a row and standing still doesn't kill. What you do with them is still being tried, see [Not decided yet](#not-decided-yet). Cracking the floor while falling gives a small hop. It teaches distance.
- **Second attacks that stay:** all three of the whip (*swing* them through the crowd and let go, *yank* so you fly at each other, *throw*), and only the *kick* of the shotgun. The firework and the shove with the stock go.
  - The whip starts with the *throw*. It's more than a weak swing.
  - **Parts and item cards bring another one.** An item brings the plain version, a part brings a better one with something extra. Agreed: Flail Grip (swing), Fisherman's Reel (yank), Wrecking Ball, and for the shotgun Coat Hook, Both Feet and Stomp.
  - Which one is on can always be seen, small.
  - **Items bring the plain version, parts the better one.** There should be normal items that change only the second attack.
  - **For any second attack** (items): Left Glove (kills with it feed the candle twice), Loose Button (the first normal hit after it is critical), Spare Spring (use it twice before you have to wait), Dancing Shoe (in the air you don't fall for a moment), Rope Belt.
  - With two weapons there is no second attack, so parts that bring one never come up.
- **Later:** nailgun, bow, saw launcher, throwing knives, chain scythe, minigun, flamethrower, cannon. Maybe: rocket launcher, railgun, disc.
- **Parts** are unique to one weapon, with rarities. **At most 4 on a weapon** (message 219. It was 3). The loadout can raise that, and so can a very rare item found in a run.
  - Each part fits a place on the weapon. The number of places, and of parts per place, is different for every weapon. Movement parts may exclude each other on one weapon and stack on another.
  - **Everyone has a sack** for 3 parts. A new part goes straight on if its place is empty. If something is already there, it goes into the sack, and only the weaponsmith swaps them. You see the sack while you choose, and what would fall out of it. A sewn patch of a sack with an arrow says where the part goes, not a sentence, and it moves and sounds nice when the part goes in.
  - With 4 parts on, a fifth one goes into the sack even if its place is empty.
  - **The weaponsmith stands in the shop.** There's no room with only a weaponsmith. He also buys parts.
  - **Secret parts:** Thirteenth Shell, Second Mouth, Same Face, Nameless, Heavy Heart, Applause from Below, The Drum, Gallows. The book shows an outline and a hint.
  - **Shotgun in:** Kickback, Reverse Choke, Long Tom, Both Barrels, Loose Screw, Widow Maker, Spur, Meat Grinder, Hair Trigger, Brass Horn, Nail Bag, Ejector Seat, Skid Plate. Maybe: Rubber Shot, Bruiser.
  - **The aim of Both Barrels:** two circles side by side, open towards each other, with nothing filled in the middle.
  - **For slow builds:** Ball and Chain (whip, **tip**, Royal: you run a third slower, and an iron ball on a chain hangs on the end of the cord. It sweeps wide and stops for nobody).
  - **Whip in** (handle, cord, tip, and a new place, the wrist): Spinning Top, Lamp Post, Drover's Cord, Riding Crop (a cord, so it never goes with the one that makes the whip longer), Three Tails, Skipping Rope, Tailwhip, Bell Cord, Wet Leather, Fish Hooks, Needle, Lasso, Faster Than Sound. Secret: The Endless Cord, Old Grudge. Maybe: Horse Breaker.
  - **Revolver:** eight heavy exact shots, twice the damage to the head. While you slide there's no spread and no kick. Reloading takes a while, but shells you didn't fire stay in. Its first second attack is Fan the Hammer: the rest of the cylinder in a second, for as long as you hold the button. Let go and it stops. Every shot is wilder than the one before, so holding it all the time has a bad side.
    - Held Breath (item): hold to look closer, the mouse gets slower and time a third slower, for a second and a half, then it needs a while (it was five seconds, João wants less). Dead Eye is the better version
    - Glass Eye (grip, Fine): every shot you aim while in the air is critical
    - Sure Shot (item): hold for a quarter of a second, and the shot finds whoever is closest to where you look. No wait after it. Whatever would make a second attack ready sooner makes the quarter of a second shorter. It should feel like the second shot of the old revolver in CS:GO
    - High Noon (hammer, Royal), the better Sure Shot: in the air it picks one more person every third of a second, up to six. Land or let go, and all are hit at once
  - **Revolver in:**
    - Cylinder: Ninth Chamber (one more shot, always critical and half again as hard. It was called Seventh Chamber when there were six shots), Lazy Susan (in the air a shell comes back every half second), Merry-Go-Round (holds twelve, can't be reloaded, kills put two bullets back, a hit on the head one, and Fan the Hammer stays exact with it for as long as you hold it)
    - Barrel: Long Nose (harder the further away they are), Trick Shot (a miss bounces off the wall to somebody), Needle's Eye (goes through everyone in a line, stronger with each)
    - Hammer: Cold Thumb (hold to load up a shot. It has to be stronger than clicking as fast as you can: up to five times the damage after 0.7 seconds, and faster with fire rate), Dead Eye (half speed while you slide and aim, two seconds at most), Echo (every shot again half a second later, from where you were)
    - Grip: Twirl (hold reload in the air: you fall slower and it's loaded when you land), Hot Foot (shoot the ground and you go up), Dead Man's Hand (five kills without a miss, and the next shot kills anyone who isn't a boss)
  - **Facão in:** Crescent, Bone Saw, Falling Star, Return to Sender, Open Wound, Quiet Blade, Shadow Hand, Draw Cut, Headsman, Long Step, Pendulum, Red Thread, Wind Cutter, Paper Charm. Maybe: Needlepoint.
    - **Second attacks:** it starts with Turn Aside (half a second in which hits bounce off, and the next cut is critical. Return to Sender is the better version). Lunge (dash up to 7 metres and cut through, a kill gives it back) is too strong to start with, and is an item or a part. Come Back (tip, Fine: throw it and it flies back to you), One Line (sheath, Royal: up to 15 metres, you're at its end)
  - **Gauntlets in:** Bowling, Brass, Clap, Uppercut, Winch, Piston, Bare Bones, Too Many Hands, Pickpocket, Slingshot, Handstand, One-Two, Tug of War. Maybe: Grab, Borrowed Face.
  - **What each gauntlet part does to the row of blows is agreed as on `board/sprint.html`,** except Piston. Bowling: both fists almost together, into the chest. First come Clap, One-Two, Too Many Hands, Handstand and the new Piston.
  - **The fists have four places, and it's closed:** both fists, right arm, left arm, and the cuffs. An arm part fits either arm, and the same part never goes on both. The cuffs were called masks, João wanted another name so nobody mixes them up with the masks on your belt ("Cuffs" is a proposal). The full list of parts is on `board/sprint-3.html`. **New ones that are in:** Grindstone, Balloon Man (arms) and Loud Mouth (cuffs). Borrowed Face wasn't chosen.
  - **Clap really claps** the two cymbals on your palms together (message 220, "clap with the drums things", our reading). **One-Two makes your attack speed faster, never your running.** The blows of Too Many Hands look a bit weird and need another look.
  - **Piston is pressure:** every hit builds up steam, and at the whistle your next Lift is a launch. It has nothing to do with where you are in the row.
  - **Attacks should move like real ones,** less like a cartoon.
  - **New effects, agreed as on `board/sprint-2.html`:** Bell Cord (rings the song, and still hurts more with every hit), Tailwhip, Fish Hooks, Wrecking Ball (a claw, no ball), Loose Screw, Glass Eye. **Dead Man's Hand is being worked on:** every critical hit gives you a card, and you can see the cards. With five of them your next shot is special: bigger, or more shots, or something like that. More damage alone is too weak. The black ace is turned down, too close to the Ninth Chamber. All new looks are good.
  - **Range on the revolver makes the bullets thicker.** More parts for every weapon are wanted, maybe more places too.
  - **New parts that are in** (texts on `board/sprint-3.html`):
    - Whip: Second Snake, Sleeve Knife and Let Go (wrist), Lamp Post (handle), Wet Leather (cord). Puppet Strings wasn't chosen
    - Revolver, a new place, the sight: Night Light, Upside Down. João wants more ideas for it in the next round. Watchdog and Two Rings weren't chosen
    - Shotgun: Room for One More (underside, instead of the Meat Grinder), Black Stitches (stock), Nail Bag and Church Organ (barrel), Trip Wire (lock, Cursed)
  - **Every part sits where it makes sense, by how it works and by how it looks.** Two parts that pull against each other share one place. Nothing in one place hides or changes another place. The shotgun's place "trigger" is called lock now.
  - **Tailwhip:** holding the button leaves the tail out, and you beat people with it by turning.
    - **Second attacks:** they start with Lift (hits somebody up into the air. Uppercut is the better version). Grab (item: hold somebody weak as a shield, then throw them), Winch and Piston (parts)
  - **War hammer in:** Meteor, Church Bell, Tenderiser, Nail Head, Pole Vault, Long Handle, Homecoming, Unpaid Debt, Wrecking Swing, Hot Iron, Gravedirt, Weather Vane, Hollow Head. Maybe: Aftershock, Loose Neck.
    - **Second attacks:** it starts with a blow straight down, slower and harder. Upswing (knocks somebody straight up) is too close to the gauntlets to start with. Merry Widow (item: hold and you turn, faster with every round, then one last blow. Maybe seen from behind). Homecoming (part). One that hits the ground in front of you without aiming, with a shockwave that throws you up, and a wait after it. Pole Vault stays a part for the normal attack: hit the floor, or slam, and it pushes you back up
- **Magazines** are a shape plus a load, and affect every shot.
  - Shared shapes: Drum, Stump (Stub), Garland (Belt), Twin. Only some families: Trumpet (shotgun), Crescendo and Streamer (automatics), Loaded Die (revolver), Dead Weight, Bandages and Open Hand (gauntlets), Anvil and Two-Faced (hammer), Knots (whip).
  - Shared loads: Cinder (Ember), Live Wire (Spark), Lodestone (Magnet), Thunder (Quake), Leech, Rot. Only some families: Confetti (shotgun), Rust (blades), Knell (blunt), Evil Eye (automatics).
  - Glass is now Thin Skin (blades): double damage, and you take 50% more from every hit.
  - Families don't have to match. Some weapons have exclusive types, and some have more types than others, as long as it's balanced.
- Every upgrade changes the physical model.
- **A weapon part has to feel different and look different.** Not a pin strapped to the gun, not a slightly different stock, nothing that doesn't alter much. João is very strict about this. Which of the 42 parts pass is being judged on `board/parts.html`.
- **Short Goodbye takes the Widow Maker's place** (Royal, **barrel**): the barrel is short and as wide as a pot. One huge shell that clears everything in front of you and throws you back. No reload: a kick that hits somebody loads it. The Hearse doesn't come.
- **A redone part replaces its piece and changes the outline of the whole weapon.** João went through all 42: which ones get a new look, a new effect or stay is in `board/todo.md`, message 133. Crits are almost useless on people who die from one shot anyway, so parts that only give crits get something better. The whip doesn't get two heavy metal balls.
- **Some attacks are seen from outside** (third person): second attacks and maybe weapons with certain parts, with a cool animation on the way back into your own eyes. Which ones is being tried. **It is only a picture: while the camera goes out and back you can shoot as always.** João also wanted it for Merry Widow (hammer), for the Paper Umbrella while you fall slowly, and for your own death. Sliding from outside needs its own good movement.
- **Guns get better idle animations,** for when you aren't shooting, next to the reloads.
- **One press is one shot with the revolver,** also with the Merry-Go-Round. That part only makes the second attack better and gives its special bullets.
- **Wrecking Ball** goes on for as long as you hold the button. Fisherman's Reel has a faint sound of a fishing reel.
- **The revolver is weaker than the others at first, on purpose, and has a higher ceiling.** With skill and good loot it is better than the shotgun and the whip. João's example: Merry-Go-Round with Fan the Hammer, and Needle's Eye if you like, makes it almost an automatic gun. Its good parts may be better than the whip.
- **No card ever gives the revolver more bullets.** It has eight, and only a part changes that.
- **Mutations** are late-game and must feel very strong, because they cost 3 pins and only come near the end: find the recipe page, bring ash to the run, collect the parts, and have the smith do it. The smith has different tents for the different jobs, see [The tents](#the-tents). One can appear late in act 2, from the second boss on, for those who rush it. The recipe parts are absorbed, which frees their places.
  - In: Event Horizon and Brood Mother (shotgun), Constellation and Tax Collector (facão), Right of Way and Carousel (whip), Puppeteer and Applause (gauntlets), Cathedral and Sinkhole (hammer), all at the full strength described in round 4. Also Power Grid, Everywhere. Maybe: Helicopter, Full House.

### Critical hits

- **A critical hit is something you do, not luck.** Always critical: the tip of the whip, the shotgun closer than 3 metres, the head with the revolver, the last blow of the fists. It does twice the damage. The 5% everybody had are gone, and the head isn't counted twice.
- **One card:** critical damage, 12, 22 or 35%. Its Royal: critical kills hurt everybody around them. There is no card for the chance.
- **The Cheat** lets normal hits be critical, 10% of them, up to 35% when it's grown. It grows with critical hits, and its three stitches stay.
- Things that say they're critical (Ninth Chamber's last shell and the like) stay always critical. Luck never touches critical hits.

### Level-ups

- **For everybody:** Damage, Attack speed, Critical damage, Shove, Speed, Health, Wax, Luck, Difficulty, Reach (thicker bullets for the revolver), Second attack, Burning.
- **Only melee:** Width, Step in, Weight, Nerve. **Only guns:** Handling, Capacity (never the revolver), Fresh Load, Steady. Numbers and Royals as on `board/sprint-3.html`.

### Masks

- They are masks you hang from your belt. They grow and get uglier as they level.
- **They grow to level 10.**
- They level up by doing the thing they are about. Each other mask you wear makes them a little slower, not much.
- The base effect scales with the mask's level.
- Each also has 2 stitches for rarer, random upgrades that have no levels and do more unusual things.
- **Everyone has one hook by default.** More are bought in the Fitting, cheaper in bulk, and can start with a mask you choose. The rest come from mask doors, the stall and, rarely, level-ups.
- Carrying more masks makes a specific upgrade less likely to appear. Carrying fewer makes it more likely and leaves pins for other things. No masks is a valid choice.
- **Ways past six:** Walking Shelf (wildcard), Binding (fuse two, at the smith), Cursed hook (costs max health), Seventh Seal (relic).
- **A mask door reads your belt.** With an empty hook: two masks and one stitch. Without one: three stitches.
- **Graduation is between runs:** a finished mask hangs on the wall and gains a second face, with a different base effect to choose from.
- **In:** The Buzzard (Falcon), The Eel (Snake), The Fallen (Comet), The Toothless (Miser), The Cheat (Gambler), The Porcelain Bride (Glass Heart), The Butcher, The Beggar (Empty Hand), The Runaway (Tailwind), and The Penitent for slow builds (grows with kills at walking speed, people close to you move slower. It could have something to do with the second attack). Maybe: Metronome, Undertaker, Mirror.

## Before a run: the Fitting

Black Ops 2's Pick 10, at a tailor's. **You wear a costume. The costume gives you pins. Everything you bring is pinned to it and uses up pins.** Any mix is allowed.

- **It comes after "Go out" in the main menu,** in the workshop, and everything you choose is really on you.
- **The first version:** weapon, gear, the first level of all nine perks, mask hooks, a mask or a part to start with, and bans. Costumes, wildcards, ash and second levels come later. Everything is open for now, how the game opens up gets its own round.
- **Quick way out:** the game remembers what you took with each weapon. **Three hangers** keep loadouts you like.
- **Gear can be found too:** if you bring none, a boss can leave you one. If you bring one, you never find another.
- **There's too little to spend pins on.** Perks have to get better, so you really want them. Ideas come in the next round.
- The default costume, the Bedsheet, gives **10 pins,** and everyone has all 10 from the start.
- A pin you don't spend becomes a reroll in the run.
- The heart of any build costs 6 pins or less, so 4 are always free. Point costs must never make a kind of build too hard to put together.
- Leaving a category empty gives something back. Without gear: 10% more running speed. Without perks: one free ban.
- **The line:** if it changes the rules of the run, you must bring it. If it makes you stronger, you can find it. If it would turn your build upside down, you can only find it.
- No extra pins on top for winning. More than 10 pins only come from a costume.
- New things open one after the other, so it never overwhelms.
- **If two things don't feel right together, one can block the other.** This goes for the whole game.

### What pins buy

| What | Pins | What it is |
|---|---|---|
| Weapon | 1 | One per run |
| Movement gear | 1 to 3 | One piece. A second one needs Two Gears. **3:** Meat Hook (maybe too much, to watch. It can also get better instead). **2:** False Step, Dead Man's Leap, Flayed Kite, Cat Nails, Greased Soles, Comet Tail. **1:** Thin Blood, Coffin Springs, Bone Stilts, Pallbearers, Ballast |
| Perk | 1 or 2 | A small lasting advantage. Its second level costs 2 more |
| Mask hooks | 2 hooks 1, 4 hooks 2, 6 hooks 4 | Everyone has one hook for free |
| A hook that starts with a mask you choose | 1 more | |
| Starting part | 2 | A part you've found before is on the weapon from the start |
| Wildcard | 1 | Breaks one rule of the Fitting |
| Ash | 3 | The sure way to a mutation. It can also be found in a run, very rarely |
| Ban | 1 | One thing never comes up in this run |
| Seventh hook | 2 | Only after bringing home the relic Seventh Seal |

João has gone through all of this and it's right.

**Set aside, may come back:** trunks, packs that decide what can come up in a run. It may be too much to choose, and bans are enough.

### Perks

Nine are in. Each has a second level for 2 more pins, behind a lock that teaches the perk. Maybe: Window Shopper (doors also show what the next room offers), Grudge (who killed you last gives double experience). A second level for other things you bring is on the backlog.

| Perk | Pins | Level 1 | Level 2, 2 more pins | Unlocked by |
|---|---|---|---|---|
| Born on Tuesday | 1 | Start with 20 luck | Start with 45, and one level-up per act always has a Royal card | Seeing three Royal cards in one run |
| Not Yet | 2 | The first time you'd die, 5 seconds to make a kill and live | Once per act | Saving yourself with it five times |
| Soft Knees | 1 | More generous perfect landings. Off in time trials | Perfect landings also feed the candle a little | 100 perfect landings in one run |
| Magpie | 2 | The first part of each act offers 5 choices | You take two of them | Filling your sack |
| Take a Bow | 2 | Enemies drop no health. Perfect landings heal you | Healing past your maximum becomes a shield | Beating a boss healing only this way |
| First in Line | 1 | The first door of each act has a second reward | So does the first door after each exit you refuse | Opening the first door of an act within 20 seconds |
| Swallowed Teeth | 1 | Keep 20% more teeth when you die | Next run your old body has the rest | Dying with 500 teeth |
| Empty Pockets | 1 | Faster the fewer teeth you carry | With none, no speed cap | Winning without a tooth |
| Needle and Thread | 1 | Between two fights, swap parts with your sack without a smith | Also during a fight, once in each room | Changing ten parts at the smith in one run |

### Costumes (late in the game)

**The Shared Sheet, up close:** you see your weapon and your candle as always, and a third hand comes from the other person. It points at the Neighbour before you see them, it takes something at the stall and puts it back, and it holds on to your arm when you're low on health. In mirrors and puddles there are two faces. A bit of their face shows only two or three times in a whole run.

**There is one papangu, and what changes is the costume.** It changes the number of pins and even what can be used. Wildcards didn't go away: **win with a costume, and any costume can use the wildcard it teaches.**

| Costume | Pins | What's different | What you give up | Teaches |
|---|---|---|---|---|
| The Bedsheet | 10 | The default | Nothing | Nothing. It's where you use the others |
| The Frevo Costume | 9 | Two pieces of gear, the cheaper one is free | One mask hook, and no way to get more | Two Gears |
| The Butcher's Apron | 10 | A fifth part from the start | Every gun, and any hook past the third | Gunsmith |
| The Shared Sheet | 8 | Someone else is under there. Two weapons, one on each attack button, sharing 3 parts | Second attacks and starting parts | Akimbo |
| The Mask Maker's Coat | 10 | Masks hold 3 stitches, and both start already grown | Any mask past the second | Deep Ink |
| The King's Livery | 12 | Double money | The exits | All In |
| The Bear Suit | 10 | Your money is your health. Teeth heal you, and getting hit makes you drop them | Every weapon except the gauntlets. Buying hurts | Loose Change |
| No Costume, found last | 15 | Your own face. The crowd ignores you until you attack | All masks. The Neighbour is after you from the first minute | Familiar Face |
| The Penitent's Hood | 14 | You choose everything before the run | Level-ups offer one card, not three | One Road |
| The Paper Costume | 13 | | You only have a third of the normal health, and it never goes up | Origami |
| The Widow's Dress | 14 | | You only have half a candle | Short Candle |

- **Hidden.** Nothing hints that more exist. The first is found in a house that's already open, where someone talks to you. If it hasn't happened by run ten, it's guaranteed. Its door has a red question mark, like any other room you know nothing about.
- The person asks a small favour that teaches how the costume plays, hands it over and moves into the workshop. A covered mirror there is where you change. After the first, the book opens a page for the others.

### Wildcards

Each costs 1 pin.

| Wildcard | What it does | Comes from winning with |
|---|---|---|
| Two Gears | A second piece of movement gear | The Frevo Costume |
| Gunsmith | A fifth part, but only 3 mask hooks at most | The Butcher's Apron |
| Akimbo | Two weapons that share 3 parts. The candle is tied to your arm: you can't burn it, and it never gets taller. Kills still feed it, and wax behind doors turns into teeth | The Shared Sheet |
| Deep Ink | Masks take 3 stitches, but you can wear only 2 | The Mask Maker's Coat |
| All In | No exits, double money | The King's Livery |
| Loose Change | Picking up teeth heals you a little | The Bear Suit |
| Familiar Face | In each room the crowd ignores you until your first attack | No Costume |
| One Road | Level-ups offer one card, but never a Worn one | The Penitent's Hood |
| Origami | Getting hit gives you 2 seconds of double speed | The Paper Costume |
| Short Candle | Half the size, and kills refill twice as much | The Widow's Dress |
| Walking Shelf | Three more hooks, up to nine, for one place of a part | Not a costume: hang your first finished mask on the wall |

### How it opens up

Playing makes something available, then money buys it. Gear: reach the first boss. Perks: beat the first boss. Mask hooks: grow a mask to its last level. Starting parts: fill a weapon. Swallowed Teeth and Empty Pockets: leave through an exit with money. Wildcards: win with a costume. The book's chapter on mutations, then ash: find a place to mutate. Longer nights and handicaps: win once.

## Between runs

- **The end of a night:** something simple, better than today. Think of Megabonk, with a better screen. The animation is fine now. It tells you what killed you, how far you got compared to your best, and which part or mask did the most. One press skips everything, the next starts a new night with the same loadout.
- **Money** feeds meta-progression. It unlocks options, not raw power.
- **Exit after each boss:** leave with everything, or push on. Dying keeps only part of it.
- **Weapon mastery:** some items unlock by doing specific things.
- **The book** is yours from the start and fills itself in: blanks you can see, reactions written down, pages you can pin, one useful line after each death. Its mutation chapter is an unlock. Found items can be tested in the workshop.
- **Relics that open things:** they only count if you get out alive. They open maps and story. Their hint is a verse, and the workshop sells a plainer one. Near one, one drum plays off beat. First two: The Unwashed Bowl, The Dumb Bell. Maybe: The Spare Face.
- **The hub is the menu, not a place you walk around in.** It's a real 3D room, the workshop, seen by fixed cameras. You only control the menu, and each part of it has its own camera and puts your character somewhere else, like at the bench for the weapon. The menu is what matters, the room shows off around it. A first version is in the game since 27 December. It won't be the final one.
- **The first time you open the game you run to the workshop.** That run is the tutorial. When you arrive, the hub begins.
- **Time trials** are an entry on the menu, and can still be tied into the workshop somehow.
- Chosen difficulty after a win (see [After the first win](#after-the-first-win)), and daily challenges. Maybe: recurring characters.

## Enemies and bosses

- **Most enemies are normal.** Each room has three special types at most.
- **Fewer people in a room, and a few with much more health** (200 to 300), from the first rooms on. Then critical hits are worth something, and so is a weapon that is good against one person.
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

- **Every boss and every small boss has its own set of attacks,** so each one is a different fight that you have to think about, like in Hades.
- **Big enemies don't fall from one hit.** They stumble, and only several blows in a row bring them down.
- **One boss plays with the music,** even more than the Sirens in Hades II.
- **When the Gentleman walks by, the fight stops for him.** Your camera turns to him, his name comes up, the music changes, and the pictures are crooked.
- After a boss there are never two shops in a row.
- **The Judges come down.** The one whose rule you break jumps down to you and stays on the ground for about ten seconds, where every weapon reaches it. **The legs of their chairs can be broken too:** that's harder, and it has to be clear at a glance that they break. Each judge attacks in its own way. The third sign isn't about missing any more, it's **"No second attack"**.
- **Every boss is balanced for every type of weapon.** That goes for all of them, also the ones nobody has talked about yet.
- **A boss fights in three rounds, a small boss in two.** In one round it can lose only its share of its life. Then it breaks free and changes how it fights.
- **Every boss comes within reach of a fist by itself at least every ten seconds.** Whoever stays more than 20 metres away gets thrown at more. A few normal people keep coming.
- **A boss should take about 60 seconds, a small one 25,** for somebody who plays well with a good build.
- **The Entrudo:** open, it drifts to the edge you stand on and stays four seconds. Round two: two barrels, one is real. Round three: the water comes up to the roofs.
- **The King:** round one the drum carts, low enough for every weapon. Round two the float drives, he hits with his staff, and you can ride on it. Then the silence, and in round three he climbs down and comes on foot.
- **The intros are agreed as on `board/sprint-2.html`, and they always play.**
- **Every boss and small boss gets a short intro,** as in Hades: the camera goes a bit closer, and they do something. Only the Gentleman's comes in the middle of a fight.
- **The Big Mouth, the Godmother, the Triplets and the Gentleman fight as described on `board/sprint.html`.** The Gentleman is built first. He comes to 15% of the rooms, and once in a night at most.
- **The boss that plays with the music is the Block, and it is the band.** The Conductor is agreed too, for later. The sound truck isn't.

## Technology

- **Rust and raylib.**
- **One set of rules, several frontends.** `crates/sim` holds every rule and knows nothing about windows. The raylib game is one frontend. The headless one is another: JSON in and out, many games side by side, as fast as the computer allows. See [docs/HEADLESS.md](docs/HEADLESS.md).
- **Everything that isn't a rule is data.** Weapons, enemies, maps and numbers are text files, and mods are folders laid on top. See [docs/DATA.md](docs/DATA.md).
- The rules run 120 times a second for everyone, and the same inputs always give the same game. Recordings and ghosts rely on that.
- **Minimum:** 60 fps at 720p on built-in graphics from around 2013. Under 300 MB.
- **Fast computers aren't held back:** no frame cap, the camera turns every frame without waiting for the rules, and the view goes up to 120 degrees.
- Maybe: 60 enemies at once, a single real shadow light.

## Rejected, don't propose again

- Sounds that change with the ground you stand on, kills that sound different in different places, sounds for under water (24 December)
- Borrowed Saint (relic), Juggler (revolver)
- Extra pins for winning, on top of the 10
- A button that explains what you look at. Pointing at things explains enough
- The Wet Boots item card: too close to how blood already works
- A room with only a weaponsmith
- Street lamps that you light with your candle, and fire from a candle that's too full
- Things that reward standing still. A slow build still has to move
- Burning the candle to hit faster (it's speed instead)
- A person with a sack over their head as the sign for somebody unknown
- Score, multipliers, kill hands and style points
- Setting the order of individual rounds in the magazine
- Worlds: living weapons, debt casino, deadly TV show, dead god, strip crew, storm looters, lost property, burning library, twenty-minute spring, long fall
- Gear: Gravity flip, Trade places, Burrow, Freeze frame, Sled, Twin doors
- Worlds: drowned fair, wax procession, dark ride
- Gear: Blast tether, Paint tin, Passenger, Tightrope, Firecrackers, Pocket float
- Graduation, loose pages and the endless shelf as ways past six masks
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

- Coming home: a whole scene at the bench with everything you brought back as the end of a night (message 219, "no need for complex thing")
- The black ace for Dead Man's Hand

## Not decided yet

- **How everything you can get looks.** João on the first full run: the doors with pictures are far from the quality this needs, and you can't tell a mask from a part from a level-up. It has to be as cohesive as Hades and as polished as Black Jacket, where cards, sound and menus feel like one thing. The first proposals are in `board/concepts/`
- **Builds that move less** are about 5 of 100 possible builds. They're slower, but they still move. What does it is open
- The name and the line under it. Leading: Figure of Death or Cinzas, with "Somebody has to bring Wednesday." or "Nobody dies tonight."
- **Who walks by** as a boss, and what they give
- All numbers of a run. The candle, health, level-ups and damage are second guesses, fitted to João's own runs. Teeth, prices, how often each door comes up, and what masks and parts do in numbers are first guesses
- **What the first full run has so far, waiting for João's verdict:** two acts of four fights with the Cane Field and its stall between them, all nine masks with three stitches each, 10 parts for the whip and 11 for the shotgun, and six kinds of doors. Magazines, inscriptions, minibosses and the third act are still missing
- **How the one-of-a-kind items get stronger**
- **Things to ask, from the relics report:**
  - Juggler was turned down, and it was the revolver's second attack that moves you. João wanted one like that. For now Hot Foot is the only part that does
  - Whether Lunge is an item or a part
  - The Penitent and the second attack: João meant something like the wrecking ball that fits the whip's swing. That sounds like Ball and Chain. The Penitent stays without a second attack
  - Whether the hammer's straight blow and the one that hits the ground are two attacks. Written down as two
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
| 2026-12-23 | Looks report: three kinds of items, each a card with the real thing hanging from it. The candle is speed, with a button to burn it. 20 minutes from the first run, then +5, +10 and a tree. Red question marks, red patches, numbers tucked away, shiny perks. Next: item cards, candle, revolver, full length. Everything about pins, perks and costumes written out again, and every message kept in `board/said.md` |
| 2026-12-23 | Fitting report: pins, perks and costumes are right as written. Relic is the name again, trunks are set aside, gear costs 1 to 3, Needle and Thread is the ninth perk. The revolver has twelve parts, and four things for slow builds are in. Candle from 41 to 8, burned with F or Y, and the Neighbour goes at about 10%. The endless part belongs to every run, nights of 20, 25 and 30 minutes, daily challenges. The smith does everything, in different tents. Masks grow to 10. The best items need another look than paper cards, and models that don't look generated |
| 2026-12-23 | Relics report: **start building.** Items cut in flat planes and painted, relics on metal cards, one-of-a-kind items only a name on metal, stronger and once in 15 to 20 runs. Six more relics. Second attacks for all six weapons, items for any of them. The Neighbour leaves at 15%, more each time, up to 45%. 36 as top speed. Comet Tail. Harder nights pay in looks and teeth, never pins. Four tents |
| 2026-12-23 | João tried burning and the gear: burning is on Left Shift, gear on Q and F. The flames were like string, now they are strong, warm and wrap arms and hands. Greased Soles were too easy to stop |
| 2026-12-24 | João tried the revolver and the soles: Fan the Hammer only goes on while you hold it. Looking closer waits less. Sure Shot takes a quarter of a second and has no wait afterwards, and what makes second attacks ready sooner makes that quarter shorter. Greased Soles hardly steer on the ground, the air is where you move with them. Burning works in the grey room. C slides too |
| 2026-12-24 | Things to wear are not a priority. Sound and music get their own round later: more different, better, and reacting strongly to where you are. João wants to hear examples first |
| 2026-12-24 | João heard the first clips. The songs are good in general, the whole night is close to what João wants. Each song needs its own melody, our style comes first and the real styles stay behind it. Reacting means intensity. Sounds don't change with the ground, kills sound the same everywhere, nothing for under water. The Fitting waits, only the music for now, in small rounds |
| 2026-12-24 | The heavy song and the fast song are the ones to work with. The heavy one was out of tune in its first half, the silence in the fast one felt wrong: both mended. Intensity as in Hades |
| 2026-12-24 | Songs get bigger towards the boss. João wants songs that are real songs, and at least one full one of two minutes to show |
| 2026-12-24 | The fast song is good as a whole, also its guitar solo, but the acoustic guitar repeats too much. The heavy song becomes a whole song too, with more saxophones and solos of them, and it may be weirder, like the music of Hades 2. Its first half stays, but masked, because it still sounds a bit odd |
| 2026-12-24 | The fast song is good now. The rest of the heavy one is liked very much, but its first half gets something different instead of a mask: weirder is fine, synths too if they stay subtle. Some parts of it dirtier, with heavier drums |
| 2026-12-24 | The street drums in the middle of the heavy song sound a bit weird. They get more synths, almost in disguise in the dirt |
| 2026-12-24 | The synths of the heavy song may be heard a bit more, and all parts of it have to be equally loud. Next are the sound effects, and João wants them to work together with the music even more |
| 2026-12-24 | The clip of kills that play the song is liked, a bit more subtle. All seven ideas for the sounds come into the game as switches in the menu, with three on: the tune, the end of the phrase, the bell in the chord |
| 2026-12-24 | Turning a sound on in the menu plays it there |
| 2026-12-24 | Every weapon part has to feel different and look different, a thing strapped on isn't enough. João judges all 42 and may send some back. Widow Maker needs a new idea. The revolver shoots and reloads a bit faster |
| 2026-12-24 | The revolver holds eight, is weaker at first and has a higher ceiling. Fan the Hammer gets wilder with every shot, unless you have the Merry-Go-Round. Fewer enemies, a few with 200 to 300 health from the first rooms on. The game opens in full screen. Recordings of the bots and of João's own runs are collected, for a small player that learns from them later |
| 2026-12-24 | More bullets never come up for the revolver. Three special types in a room are fine. The revolver's parts get a bit stronger, so with them it may beat the whip, which João doesn't find particularly strong |
| 2026-12-25 | João judged all 42 parts. Short Goodbye comes first, in place of the Widow Maker. About twenty others get a new look or a new effect, twelve stay as they are. Idle animations for the guns. A small trained player with a JEPA part gets its first version, in a thread of its own |
| 2026-12-25 | The game gets a short teaser with its own style, not a copy of Anomaly's. It shows weapons changing parts while the camera turns around them, and gameplay as part of the film. A voice has to be free |
| 2026-12-26 | The teaser has no voice and less text. Its weapon part is one turn of the camera in which the parts keep changing, with sounds you feel. First a screenplay, then the film |
| 2026-12-26 | The teaser's six scenes stay, with a second turn for another weapon and its name behind it. The turn ends with a shot into the next scene, and the parts play the drums. No sentences: the calendar, small part names, and words that slam onto the gameplay with low-poly blood. Not in it: losing once, three doors, one single camera turn, a second film of 10 seconds |
| 2026-12-26 | The second teaser gets built. Weapon and part names and single words slam onto the picture, in bone with blood on top or all in blood. The masks are only on the workshop wall, and no word stands in the street. Its paper sounds are real recordings |
| 2026-12-27 | Next: Both Barrels, the parts to redo, and the gauntlets. Some attacks and second attacks are seen from outside, with a cool animation on the way back |
| 2026-12-27 | The aim of Both Barrels loses its inner part: two circles, open towards each other. The mouse speed uses Fortnite's scale |
| 2026-12-27 | The menu gets reworked now, even if it isn't the final one yet |
| 2026-12-27 | The gauntlets hit in a row of four different blows, the last one with both hands. Lift is an uppercut and throws higher. Some parts may play with the row, ideas first. Big enemies don't fall from every hit |
| 2026-12-27 | The candle burns until you press again. More health for everyone, most of all bosses and small bosses. Every one of them gets its own attacks, and one boss plays with the music. Ideas first |
| 2026-12-27 | Dry Mouth takes half the health of kills, not all of it. The Judges get fairer for weapons that hit from close. Your level is on the screen. Never two shops in a row, and what's in the shop stays where it is |
| 2026-12-27 | When the Gentleman walks by, the camera turns to him in the middle of the fight, with his name, his own music and crooked pictures |
| 2026-12-27 | The candle is on C, and the gear is back on Shift |
| 2026-12-27 | The revolver shoots once for each press, also with the Merry-Go-Round. The Paper Umbrella and your own death are seen from outside. Difficulty is a level-up. You choose your weapon after "Go out", where the loadout will be. Wrecking Ball goes on while you hold |
| 2026-12-27 | The candle burns in short bursts you can add up by pressing again, instead of on and off |
| 2026-12-27 | A small skull on a door is a small boss, a big one means a boss comes next, and question marks are only for special things |
| 2026-12-27 | Lift always throws people higher than you are. The mouse row doesn't name Fortnite. The Judges are wrong for melee because you can't reach them: a design round, together with the gauntlet parts |
| 2026-12-27 | People you throw into the air can be hit there. Heavy ones get lifted less |
| 2026-12-27 | The big clock stops when a room is clear |
| 2026-12-27 | The Judges come down when you break their rule, their chairs can be broken, and "No second attack" is the third sign. All small bosses as on the page, the Gentleman first, 15% and once a night. Short intros for every boss. The Block is the band, the Conductor later, no sound truck |
| 2026-12-27 | Gauntlet parts: all as on the page, only Piston needs another idea. Bowling is both fists almost together into the chest. The first five are built next. The fists get at least three places for parts, which ones is open. Attacks move more like real ones and less like a cartoon |
| 2026-12-27 | The acts have to differ: other enemies, other music, other places. Everything in the game gets looked through again in a second design round. The aim of Both Barrels is the iron one, and it rests in one place. Range does something else on the revolver. Nothing more behind question marks for now |
| 2026-12-27 | The candle burns half as long for each press, and every press is heard. A slam is easier to see. The music gets calmer versions, and reacts |
| 2026-12-27 | Three acts, three worlds: water, procession, parade, dressed in paper, wax and gold. The Slopes first. Calm versions of every song, one song for each act, and the band answers burning, kills without a hit, and a dying candle |
| 2026-12-27 | Bosses in three rounds, small ones in two, 60 and 25 seconds. The Entrudo, the King and all intros as on the page, always shown. Clearer signs when health is low: red edges, a heartbeat |
| 2026-12-27 | Four places on the fists, one more round to close it. Piston is pressure, apart from the row. Six parts get their new effect, Dead Man's Hand needs a simpler one. Range means thicker bullets on the revolver |
| 2026-12-27 | Critical hits come from skill: the head, the tip of the whip, very close with the shotgun, the last blow of the fists. Then no card for the chance any more, only one for the damage, and maybe the Cheat lets normal hits be critical. To think through in the next round |
| 2026-12-27 | Comet Tail throws with every press of C, Church Key opens a door you didn't take, Overfull feeds the candle, Censer and Yo-Yo don't come up for the whip, Stage Fright waits for special enemies, the Beggar works for whip and fists too. New: masks Lantern and Strongman, items Coffin Nail, Lamp Oil and Tightrope. One press burns 1 second, 5 at most |
| 2026-12-27 | The sign of a slam is a low, jagged lip of dirt in a ring, without particles. When health is low the edges go red and a heart beats |
| 2026-12-28 | A kick in the air only throws you back when it hits somebody, so nobody can fly by kicking the air |
| 2026-12-28 | Reverse Choke has to be felt and seen every time it works |
| 2026-12-28 | More people in the Judges' fight, because the candle went out there too often. A few more ideas for that fight come in the next round |
| 2026-12-28 | With two shells a shot, one shell left reloads like none |
| 2026-12-28 | You have to hold Space or Esc to end an animation. A press alone does nothing |
| 2026-12-28 | A Stilt Walker that fell gets up again. Nobody stays on the ground for good |
| 2026-12-28 | The Entrudo's floor must not punish the whip and the fists so much |
| 2026-12-28 | Third person is only a picture. You can shoot while the camera goes out and back |
| 2026-12-28 | The Loose Screw starts screwed in and comes out shot by shot. When it goes off, it flies away and a new one is screwed in. Ideas for stylish gun animations come in the next round, and the revolver's reload is already nice |
| 2026-12-28 | Holding a shot on the revolver is stronger than clicking fast, and the longest hold is a bit shorter |
| 2026-12-28 | The Dead Eye nearly disappears while you aim |
| 2026-12-28 | Lazy Susan's animation was broken, the Ninth Chamber's crosshair shows which shot is the special one, and the Wrecking Ball grabs with a real claw you see |
| 2026-12-28 | Every part has a place that makes sense by how it works and how it looks: Riding Crop is a cord, Ball and Chain a tip. No old descriptions anywhere |
| 2026-12-28 | Tailwhip: holding leaves the tail out, and you beat people with it by turning |
| 2026-12-28 | Third sprint report: four parts on a weapon, the fists are closed with Grindstone, Loud Mouth and Balloon Man, ten new parts for the other weapons, all seven missing pieces of gear, and the first Fitting with everything open |
| 2026-12-28 | Critical hits come from skill only, one card, and the Cheat lets normal hits be critical. Eight new level-ups |
| 2026-12-28 | The end of a night stays simple, like Megabonk. No scene of coming home |
| 2026-12-28 | Snuffer: the next hit blows out your candle instead of hurting you. In the dark you're slow until you kill somebody. It can save you again when the candle is half full |
| 2026-12-28 | Notes on the gauntlets, for later: Clap bangs its cymbals together, One-Two is about attack speed, Too Many Hands needs another look |
