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

## 5. From the looks, fitting and relics reports (23 December)

**João, 23 December: "Start building".** What each thing does is in `DESIGN.md`. The ids in brackets are questions on `relics.html`, all answered now.

In the order João agreed to build them:

**1. The small screens and the weather.** Built, waiting to be played

- [x] **Into the sack**: a sewn patch of a sack with an arrow while you point at the part, an animation and a sound when it goes in. João: Good
- [x] **What hurts you**: the red strip is a small patch with only the picture, as big as the mask signs, in a row above them `[s-patch2]`
- [x] **Your numbers**: a thin strip that covers the whole height, and opening it pulls the paper over. The short numbers are part of it `[s-strip]`
- [x] **Question mark room**: red, no sign that somebody is in there. João: Good. Came with step 5. It doesn't hold ash yet
- [ ] **What you don't have yet** stays a dark shape in menus. Put off to step 6, together with the menu it belongs to
- [x] **Weather**: splashes, clouds in front of the moon in a storm, dirty water on the walls, soft lightning far away, longer slides on wet ground

**2. Items, relics and second attacks.** Built, waiting to be played

- [x] **Item cards**: print on its side, the real thing hangs from the bottom right corner
- [x] **Relics and one-of-a-kind items**: relics on a tin card, one of a kind only a name on black iron `[i-up2] [i-tin] [i-iron]`
- [~] **One-of-a-kind items stronger**, and only once in 15 to 20 runs. A relic in one of 1.5 runs `[r-often]`. How often is a first guess and has to be counted in real runs. How they get stronger is still a question
- [x] **Models that don't look generated**: cut in flat planes, painted by hand `[m-look] [m-more]`
- [~] **Relics that help in the run**: Lead Sash, The Good Hand, Wedding Rings, Letter to Yourself, Drowned Rosary are in. Black Wick came with the candle (step 3), The Thirteenth Chair with the full nights (step 5) `[r-*]`
- [x] **Parts that bring second attacks**: Flail Grip, Fisherman's Reel, Wrecking Ball, Coat Hook, Both Feet, Stomp
- [x] **Items for any second attack**: Left Glove, Loose Button, Spare Spring, Dancing Shoe, Rope Belt `[b-*]`
- [ ] **Second attacks for facão, gauntlets and hammer**, once those weapons are built `[a-*]`

Held back on purpose: Black Powder, with what it needs.

Proposals by Claude in here, for João to say yes or no to:

- The plain versions of the swing and the wrecking ball are items called Censer and Yo-Yo
- A relic lies behind 8.5% of the doors with a reward, a one-of-a-kind item behind 5% of the double and red ones. An item comes with 17% of the level-ups and costs 35 teeth at the stall
- A run starts with the weapon's own second attack: throw for the whip, kick for the shotgun
- Items that count something show it next to your masks and turn gold when they are ready
- Whoever you carry with the Coat Hook hangs to the left of where you aim, so you can still see and shoot
- The Understudy: the button that swaps weapons shows on screen, with the name of the weapon on your back

Not checked yet: how all the new sounds sound (nobody listened), the drum in time with the real band, Rum Cake in motion, the letter from one run to the next, and the item cards with a controller.

**3. The candle.** Built, waiting to be played

- [x] **The candle is speed**: 36 full to start with, running speed when empty `[x-fast]`
- [x] **The Neighbour**: leaves at 15%, more each time they come back, up to 45%, then only when you leave the room. Out of the closest door, faster each time, no burning until they're gone `[c-ten] [c-hard]`. A bright ring on the lantern shows how full it has to be
- [x] **Burn it on purpose** with F, or Y. Strings of flame around your arms, a trail, wax flying off, sparks, dripping. The view gets wider. Wax drops burn on the ground, the band plays faster `[c-fire] [c-also]`. Explained once, in the second room
- [~] **Gear for it**: Greased Soles, False Step, Coffin Springs and Comet Tail are in, in the grey room (table, Items). In runs they come with the Fitting (step 6), and so does what blocks them `[g-*] [c-block]`
- [x] **Things you only see with enough light**, and **wax as a reward** behind a door and at the stall
- [x] **Bellows, Second Wick, Snuffer** as items, **Black Wick** as a relic
- [~] **Two ways to play with the candle**: one that swings up and down (Bellows, Snuffer, wax doors), one that saves up (Second Wick, Black Wick). Only through these items so far

Proposals by Claude in here, for João to say yes or no to:

- The Snuffer uses the same button: a tap puts the candle out, holding it burns
- Burning takes four times what a full street takes, no matter how many are around you
- You can still burn it after a room is empty, on the way to the door, but not where it's calm
- The Neighbour's visits are counted over the whole run. When they pull at your mask and come again, that's still the same visit
- A door with wax makes the candle 25% taller, up to 75% in one run. It lasts longer and isn't faster. The stall has the same for 40 teeth, called Pound of Wax
- What you only see with good light: a plate somebody left for the dead, with 9 teeth. Up to 2 in a room, from three quarters of a candle on
- Comet Tail also lets you steer 10% better in the air
- On a controller Y burns now, so changing weapons in the grey room moved to pressing the right stick

Not checked yet: how it all sounds (nobody listened), the band getting faster, the wider view in motion, and the controller.

From trying it (message 110), built, waiting to be played:

- [x] **Burning on Left Shift, gear on Q and F.** With one piece of gear both keys use it. With two, Q is the first and F the second (proposal)
- [x] **Stronger flames when you burn.** Real fire instead of strings: the candle's flame reaches out, gets orange and red, and wraps both arms and hands. The trail behind you is a wall of fire too
- [x] **Greased Soles are harder to stop.** A third of the friction they had, and letting go or pulling back hardly slows you

From trying the revolver and the soles (message 111), built, waiting to be played:

- [x] **Burning works in the grey room.** It only did after you had taken something from the table. The candle there fills up again by itself
- [x] **The movement of Fan the Hammer and of looking closer.** Both had a push forwards in them that belongs to the shotgun. Fan the Hammer is held low and leaning over now, with fire at the barrel for every shot
- [x] **Looking closer waits less**: 2 seconds instead of 5, also for Dead Eye. Less if you only looked for a moment
- [x] **Sure Shot**: 0.25 seconds, nothing to wait for afterwards. Spare Spring makes it 0.1. High Noon starts with 0.25 too
- [x] **Fan the Hammer** only goes on while you hold the button
- [x] **Greased Soles** steer much less on the ground: about a sixth of what they did. In the air nothing changed
- [x] **C slides too.** The 20 runners of the grey room are on B now

Open: High Noon still takes a third of a second for each more person, as agreed. That is slower now than single Sure Shots. Make it 0.2? `[q-noon]`

**4. The revolver.** Built, waiting to be played

- [x] **The weapon**: six exact shots, twice the damage to the head, no spread and no kick while you slide, shells one by one. Fan the Hammer is the first second attack
- [x] **Its twelve parts**, all yes, plus Glass Eye and High Noon. All of them can be seen on the weapon
- [x] **Held Breath and Sure Shot** as items
- [~] **"The feel of the secondary shot of the old revolver in csgo"**: the hammer goes back slowly, for a quarter of a second now, the cylinder turns with it, it clicks, and then it shoots by itself. Is that what João means?

Proposals by Claude in here, for João to say yes or no to:

- The crosshair is the cylinder: one piece for every chamber, as wide as the next shot can go, gold on a head
- Shooting right after a shot is wilder. It is gone after half a second, or at once in a slide
- A shot closes the revolver while you reload, with whatever is in there
- Fan the Hammer does a bit less with each shot than aiming does (28 instead of 36)
- Seventh Chamber: the last shell of the seven is the critical one
- Merry-Go-Round: when it is empty, a shell comes back every 1.2 seconds, so you never stand there with nothing
- Dead Eye: you hold it to look closer whenever you like, and time only slows down in a slide. A kill gives half a second back
- Held Breath: if you only look for a moment, you also wait less
- Glass Eye counts for the normal attack in the air, not for the second one
- High Noon on the ground is a Sure Shot. In the air it marks people in red, and the ring closes on the next one
- Chambers that come with a part have shells in them already. This is true for the shotgun too
- Time slowing down also takes the colour out, and the band plays slower
- In the grey room 3 is the revolver

Not checked yet: how it all sounds (nobody listened), how slow time and looking closer feel in motion, the controller, and whether it is as strong as the others in João's hands. In the hands of the bot it kills 78 in a run, the shotgun 89 and the whip 134.

Still open: a second attack for the revolver that moves you, because Juggler was turned down.

**5. Nights at their full length.** Built, waiting to be played. What you can wear is set aside (message 113)

- [x] **20 minutes from the first run on**, then 25, then 30 `[n-*]`. The clock and the way through the night are along the top, with the faces of the bosses on it
- [x] **Endless on every normal run**: ring the bell and go home, or walk on into the ash. A way home every three rooms `[n-endless]`
- [x] **The tree of handicaps**, twelve of them, the three ready-made nights, and the night of the day with a calendar `[n-arms] [n-daily] [n-tries]`. All of it is on "Which night" in the menu. A setting opens everything, to try things out
- [x] **The third act**: Cemetery Hill, the Avenue, the Judges, the Entrudo, the King. Each boss knows one more trick once you've beaten them three times
- [x] **Maps**: Cemetery Hill first, then the Stand, the Three Terraces, the Float Shed, the Stands, the Club, the Flood and King's Avenue. Floats you can push, floors that slide, water that rises
- [x] **Small bosses**, at most one in each act, and **the Gentleman who just walks by**: Big Mouth, the Godmother, the Triplets
- [x] **Question mark room**: red, and nothing says whether somebody is in there
- [x] **The Thirteenth Chair and Crown of Teeth**
- [x] **Slow builds that still move**: Lead Sash, Ball and Chain, The Penitent, Ballast. Wooden floors break under a heavy slam. All of them can be seen and have their own look
- [~] **Teeth for harder nights**: 10% more for every step
- [ ] **Things to wear, a page of the story, your statue** `[n-pay] [n-trim] [n-cloth]`. **Not a priority** (message 113). The new songs moved to step 7

Held back on purpose: Black Powder. It carries two kinds of load at once, and loads come with the magazines.

Proposals by Claude in here, for João to say yes or no to:

- The second boss is the Entrudo: the street fills with water and you hit their balls back
- The clock stands still in quiet places, and a boss also comes when only a third of a minute is left until then
- The four small bosses and how they fight. Big Mouth takes a deep breath and swallows people, and that is when you hurt it. The Godmother has to be slammed five times and shakes the ground. The Triplets fall apart into three. The Gentleman has long arms, so slide under them
- A double door always has a small boss in front of it. Behind a question mark it's somebody big three times out of four, and else half as many people more. Both pay a Royal card and teeth, a question mark also a part or a mask
- The Gentleman pays only if you fight him, also when the room is already empty
- Crown of Teeth: 40% more damage for every 100 teeth you carry, up to four times as much
- The night of the day is open from the start. The ready-made nights open after the longest night
- In the ash two bosses come one after the other, every six rooms
- **Ball and Chain**: the ball lies on the ground and comes along. An attack swings it all the way around in front of you, and it changes sides every time. Dragged fast enough it knocks people over too. It sleeps with a painted face. What sits in the Cord and Tip places still works
- **The Penitent**: people within 7.5 metres are slower, from 15% up to 55%. It grows when you kill while walking: on the ground, not sliding, not faster than you run. Its stitches: a third less damage while you walk, slowed people take 30% more, and kills while walking feed the candle twice as much
- **Ballast**: a fire where you slam while you burn your candle. Floors that break: the galleries and the loft of the Float Shed, the balcony of the Club, the two arbours of the Three Terraces. Never under a door

Not checked yet: how all the new sounds sound (nobody listened), bosses and small bosses in João's hands, the ball in motion, the page of the nights with a controller, and a night of the day from beginning to end.

**6. The Fitting**

- [ ] **The Fitting** with pins on cloth, perks that shine, and **Needle and Thread** as the ninth perk `[p-needle]`
- [ ] **Gear costs 1 to 3**, by how strong it is `[p-gear]`
- [ ] **Shared Sheet**: your own view as always, plus a third hand from the other person, and creepy moments with a bit of their face `[p-third]`
- [ ] **Akimbo**: the candle is wrapped to your arm, no burning, no more wax `[p-akimbo]`
- [ ] **The smith does it all**, "but different tents for those" `[t-tents] [t-who]`. Ash can be found, very rarely `[t-ash]`

**7. Sound and music, now** (messages 113 to 117). The Fitting waits: "dont want to do the fitting for now, lets only finish tidying up the music for tonight"

João: "i want more diversity and better musics and sound". And after six clips: "in general i liked the songs. if you are going to use more than one, you should mix up the melody a bit, not only the beat. and by react dynamically i meant it can change the intensity, etc. i liked the whole night, it represents a bit what i want."

- [x] First clips: three songs, places, a night in a minute (24 December)
- [x] **Two new songs with their own melody, in our style,** the street only colours them. `SONG=stomp` (heavy, half as fast) and `SONG=chase` (fast, in sevens). João: "i like both, lets work with those 2"
    - Mended: the first half of the heavy one was out of tune, because guitar and tune rubbed against each other. The dead stop in the fast one was meant to be there, but felt weird: now the drums go on through it
- [x] Both are in the game. **Proposal:** they take turns, two rooms each (`song_rooms`). The song from before isn't played any more, its files are still there
- [x] **Intensity like in Hades, first part:** drums in every fight, and after it they stop and one of five parts of the band goes on, never the same twice in a row. Which five is a proposal
- [x] **Intensity, second part** (message 119): a song starts small in the first rooms of an act and gets bigger, the boss has all of it, and when the boss is down the last chords come once and then it's quiet until you go on. **Proposals:** a third of the act each, by time. Which bars belong to which
- [x] **One full song of two minutes for showcase:** `chase`, 2:18. João: "i like the whole song", and likes the guitar solo
- [~] **The heavy song as a whole song too** (message 120), 2:22. João: "i liked the rest very much", only the first half is still odd:
  - [x] More saxophones and more solos of them: they sing the tune now, a solo, answers in the holes, two against each other
  - [x] Weirder in general, "think of the hades 2 ost". **Proposals:** a solo in seven while the street walks in four, a theremin, saxophones with voices moving beside them
  - [x] The first half was still "a bit too odd", keep it but mask it. **Proposal:** same tune, but the bass moves under it, the beat is plain, and two saxophones sing it in front of the guitars
- [~] **The first half of the heavy song, something different** (message 121): "it is still odd ... lets try something different on that part. you can go weirder if you would like. maybe even get some synths if you can make it work, but make it subtle-ish". Built, and João had nothing to say against it in message 122, but also didn't say it's good. **Proposals:** a new dark riff in D minor that lands on the beat, a new tune for the saxophones that climbs, a synth inside the bass and one running far behind. The first tune is only heard once now, after the street drums
- [~] **Parts of the heavy one dirtier, heavier drums** (message 121). **Proposal:** the new first half, the two saxophones and the last wide part, with a crushed second kit, bigger drums and a piece of iron
- [~] **The street drums of the heavy one, 1:23 to 1:35, are "a bit weird"** (message 122): "lets add some more synths (almost in disguise in the dirt) there". Built, waiting for João: the machine from the beginning goes on under the drums, a synth opens and shuts in the dirt, another one follows the theremin an octave lower. Two bars where the guitars held a D against an E flat are mended
- [~] **The synths are a bit too hidden, and the first part of the heavy song is louder than the rest** (message 123): "make sure they are on equal levels". Done, waiting for João: all synths 2.5 to 3 dB louder. Every part is as loud as the others, the beginning a little less (`tools/sounds/even.py` measures it)
- [x] The fast song: "i think the fast one is good now" (message 121)
- [x] The weak part of the fast song: something like an acoustic guitar repeats too much (message 120). It plays a third as often now, changes its figure, and a saxophone has the street drums
- [ ] More diversity in general, also in the sounds. Ask first what João wants to hear differently
- [x] **Sound effects, and how they work together with the music** (messages 123 and 124). João: "i like the clip, we just maybe could be a bit more subtle on this (just a bit, dont exaggerate). add all those to the game as toggles in the menu, with the ones you suggested as selected". All seven are in the menu on a new page, Sound, and can be marked there. Waiting for João's marks:
  - On: `[sfx-tune]` kills in a row play the tune of the song, saxophone or trumpet. `[sfx-end]` the last kill of a room ends the phrase. `[sfx-key]` the bell follows the chord
  - Off: `[sfx-room]` shots push only guitars and brass aside. `[sfx-brass]` the brass shouts the chord every fifth kill. `[sfx-takes]` more takes for the reload, the revolver, a shell and the hammer. `[sfx-people]` a warning instrument for each of twelve kinds of enemy
  - **Proposals:** the notes are about 4 dB weaker against the rest than in the clip. The end of a phrase is not there after a boss, because the song has its own end then. Wind, steps, the party far away and the bell moved from Feel to the new page
- [x] **Hear a sound when you turn it on in the menu** (message 125). João: "also make it show the sfx when i turn it on on the menu". Turning on any row of the Sound page plays a few seconds of it: a pretend fight with the band, or for small things only the sound itself. Turning it off or leaving the page stops it. Waiting for João's marks:
  - **Proposals:** the page says which enemy or which thing you hear, if there are several. "More takes" plays only the new ones there. The older rows (wind, steps, party, bell) do it too
- [x] **Sonnet agents play the game** (message 127), and João gets a summary of what they say. Four of them on 2026-12-24: somebody new with the whip, speed with the revolver, builds with the shotgun, and somebody who breaks things. They played as text with simple scripts and mostly stood still, so how early they died says little. **Nothing of this is fixed, João chooses:**
  - `[t-stuck]` Checked: a Big Head stops for good at a pillar of the Club when you stand right behind it (`map` the_club, you at -13.1, 3.4). A bot's fight there went on for 51 minutes (`runs --weapon whip --skill human --games 1 --seed 3 --long 2 --safe`)
  - `[t-revolver]` Checked with 120 bot nights each: room 4 is reached by 105 with the whip, 59 with the shotgun, 32 with the revolver. The Stand takes the revolver 170 seconds, the others 42 and 47. The bot was fitted to João's shotgun, not to the revolver
  - `[t-widow]` Checked in the text: Widow Maker says "Whoever it touches dies". Agreed was "any normal enemy". A tester's Gentleman lost 180 of 2000
  - `[t-cards]` Two testers: most cards of a level-up are small numbers and don't feel like a choice. Not measured
  - `[t-teeth]` Two testers: nothing says what gold teeth are for before the first shop, and there's little money when it comes. Not measured
  - `[t-drink]` One tester: a drink that heals can be bought with full health and does nothing
  - `[t-words]` One tester: some texts don't say who or what they mean: Rum Cake, Wedding Rings, "Second attack: you fly at each other"
  - Turned out wrong: doors without names (they have a sign and a line on the screen), a wrong curse at a door, Fan the Hammer weaker than plain shots (it kills a bit more at 4, 10 and 20 metres)
- [x] **The menu is laggy, the mouse doesn't turn, no sound, the grey room's numbers are gone** (message 128). The settings file was full of zeros. Fixed, and a lost file goes back to the last good one. The lag couldn't be found again, the menu is only held to the speed of the screen now. **João has to say if it still lags**
- [x] **Fix the Big Head** (message 128, `[t-stuck]`), and **buff the revolver a bit, attack speed and reload speed**: a shot every 0.29 s (was 0.36), a full reload in 1.28 s (was 1.66)
- [~] **A report on which weapon parts feel and look different** (message 128): "be VERY CAUTIOUS about this: there are some parts of the weapon that look like they are just pins strapped to the gun, or a slightly different stock ... i want it to feel different and look different also ... i will analyse and may send them back to re-do". The page is made: https://claude.ai/artifact/5ujYwTJZ7wizkDGkc3Um7D . My count: 9 do both, 17 only feel different, 5 only look different, 11 neither. Nothing is changed before João's report. Found on the way: Both Barrels fires two shells, agreed was everything that's loaded
- [~] **New ideas for Widow Maker** (message 128): "you almost one shot kill everyone there anyway. come up with new ideas". Four **proposals** on the same page: The Hearse (my pick), Room for One More, Short Goodbye, Black Stitches
- [ ] **Better ways to test the game** (message 129): "maybe using some smaller model that responds to the game real time? see how primegen did it on his ... you can also see where we can improve on the headless game itself. i already have some ML projects that involve some training things, could it be worth it here?" Nothing found on how ThePrimeagen does it, João has to send the link. **Proposals, nothing built before João answers:**
  1. Headless first: `runs --with` takes parts and masks too and complains about what it doesn't know, so builds can be compared. A warning when a room takes far too long or somebody stands still. `new` takes the length of the night and the handicaps, and recordings remember `safe`
  2. A small trained player: it learns from João's own recordings first, then by playing many thousands of rooms in the headless game. Trained in PyTorch, played in Rust. It's for reflexes: aiming, moving, finding places where one gets stuck, comparing weapons and parts
  3. A language model only for slow things: choosing cards and doors, reading texts, saying what's confusing. It gets the real screen as a picture between rooms, and the trained player does the fighting
- **Message 130, in João's order.** "dont do anything i didnt ask you to"
  - [x] **"appearing "more shells" to revolver"**: the revolver's texts say bullets now, in all cards, parts and numbers (`shell` in its file). Message 132: the card never comes now, not in level-ups, not behind doors, not in the grey room
  - [x] **The second attack without a bad part.** "make it have some more spread (with maybe some gear that negates it and almost turns the revolver into an automatic gun)". Every shot in a row is wilder. Of a whole cylinder 94% hit at 4 m, 56% at 10 m, 21% at 20 m. Message 131 says what negates it: the Merry-Go-Round. With it all of them go where you look
  - [x] **Weaker as a base, higher ceiling, and 8 shots.** Model, crosshair and reload have eight. Seventh Chamber has nine now, so its name is Ninth Chamber (**proposal**)
  - [x] **"dead eye aim is weird"**: the crosshair sat on the rim of the ring, and the ring swung with the hammer. Now you look through its middle and it holds still
  - [x] **Fewer enemies, a few with 200 to 300 health in the first rooms.** Big Heads with 230 health come in the first three rooms, three or four in each, and about a fifth fewer people. A Big Head counts as four kills for the candle, health and level-ups (**proposal**, or fewer people would mean fewer level-ups)
    - Doesn't fit together: DESIGN says "each room has one or two special types at most", the first rooms have three now. Message 132: three are fine
  - [x] **"bugged stitches"**: the three of the Penitent never had a picture. A test looks for missing pictures now
  - [x] **"i cant enter a room after the first boss"**: when the judges died before their stand fell, the fall shut the doors again. A test plays it
  - [x] **Better headless, and collecting data** from the bots' runs and João's own
    - Every run João plays is kept in `save/recordings/`, on this computer only. Checked with the real game: a run plays back to exactly the same end
    - Bots start with any parts, masks and items. Wrong names are an error. A warning when nobody gets anywhere: it finds the old door mistake by itself
    - `rows` turns recordings into tables. Nothing is trained yet
    - Collected on 2026-12-24: 1380 nights of bots, 211 hours, 1.4 GB, in `save/recordings/bots`. No faults
    - `[t-quay]` The warning found a place at the Fish Quay where a Latecomer hangs at an edge (around 27.9, 0, 5.7) and never comes, so the room doesn't end. Five nights with the same spot, for example `runs --weapon whip --skill human --seed 10002 --games 1`. Fixed, see message 133
    - `[t-long]` Three nights of the shotgun bot didn't end within 75 minutes, without a warning. Not looked at
    - Bots were lost in a few fights with nobody but them to blame, as far as I saw: next to a Big Head at the Bandstand, with a Big Mouth on the Three Terraces, one each at the Fish Quay, the Club and the Church Roof. Not looked at closely
  - Measured with bots, 60 nights each. With perfect hands, Merry-Go-Round and Needle's Eye bring all 60 revolvers to room 8 and 11 win the night. Without them 44 and 2. Shotgun without parts 31 and 4, whip without parts 59 and 22. So the revolver with its parts passes the shotgun but not the whip yet
- **Message 131**
  - [x] An example of "not good now, but big potential": Merry-Go-Round, Fan the Hammer, and maybe Needle's Eye, "making you revolver into essencially an auto gun"
  - [x] **The game opens in full screen.** F11 leaves it
- **Message 132**
  - [x] More bullets never come up for the revolver. [x] Three special types in a room are fine
  - [x] **The revolver's parts a bit stronger**, "you can try other combinations". Merry-Go-Round: a hit on the head puts its bullet back, and empty it gets one every 0.6 s (was 1.2). Ninth Chamber: the last shot is half again as hard. Needle's Eye: 50% more for each one it went through (was 35). Long Nose: from 4 m, 7% a metre (was 6 m, 5%). Trick Shot: the bounce is half again as hard. Echo was good already. Not measured, the bot can't use them: Lazy Susan, Cold Thumb, Dead Eye, High Noon, Twirl, Hot Foot, Glass Eye
    - 80 nights each with the "good" bot, won: no parts 11, Merry-Go-Round 28 (was 6), with Needle's Eye 24 (was 3), with Echo too 40, whip without parts 36. With the "human" bot parts hardly help: 1 of 80. So it is skill and loot together
  - [x] **Could a JEPA be good here, with more kinds of data, maybe a hybrid?** Only asked. Answered with a **proposal** in the chat: one encoder that learns from everybody's recordings what happens next, and a small head on it that learns João's hands from João's runs. Pictures later, only to check what can be read on the screen. Message 133: João said yes, in its own thread
- **Message 133, the parts report.** The page is `board/parts.html`. João agrees with the line (looks different = another piece or shape you see without searching, feels different = you do something new) and that every redone part **replaces its piece and changes the outline of the weapon**. Built in small rounds, João's "first" comes first
  - [x] **The fix**: the Latecomer that hangs at the edge of the Fish Quay (`[t-quay]`). They come out in rows, and one of the row was put down half a metre off the quay: into the water, back to the same spot, for ever. Everybody comes out on ground now, a test looks at every door of every map
  - [x] **The JEPA in its own thread** (T3 Code, "Small player that learns from recordings (JEPA)", branch `t3/jepa-player`). The first small version, as answered in the chat after message 132
    - First round done on 2026-12-26, in `learn/`, results in [learn/README.md](../learn/README.md). On bots the JEPA didn't help: not alone against a normal predictor, and not for copying hands (a bot stood in for João). Together with a normal predictor it guesses 1 and 2 seconds ahead a little better
    - [ ] No recorded run of João's yet. **Waiting for João's answer:** whether to go on without the JEPA for the player, and whether João can play some nights
  - [x] **Short Goodbye in place of the Widow Maker, "this one first"**. Later: Room for One More, Black Stitches. The Hearse: no
    - Built: sawn stump, a pot-wide barrel, one shell that goes through everybody close by and throws you back. Empty, the gun hangs open. A kick that hits loads it and it snaps shut. Every room starts loaded. With it no card about reloading and no Capacity comes up. All other shotgun parts still fit on it
    - 80 nights each, shotgun, seed 500, won: "good" bot no parts 3, Short Goodbye 23, with Spur 17, with Kickback 5. "human" bot 0 with and without, and it gets less far with it. So it pays off if you can kick well
    - Not checked: how it feels and sounds. With Both Barrels and Kickback together the pipes stick out through the feathers
  - Redo the look:
    - [~] New shape since 26 December (a grapnel), waiting for João. Reverse Choke: "just feels a bit weird, like a sausage on top of the weapon"
    - [~] New shape since 26 December (a big spring, no chair), waiting for João. Ejector Seat: "what is that chair donig there? i feel like we also dont *need* to see on the viewmodel. the spring stock idea is nice already"
    - [ ] Coat Hook, Both Feet, Stomp
    - [ ] Hair Trigger: "i like the mechanic of this one"
    - [ ] Lazy Susan: "you can improve on this one"
    - [ ] Cold Thumb: "i like the idea, just feels a bit out of sync with the design"
    - [ ] Dead Eye, Echo, High Noon, Twirl, Hot Foot
    - [ ] Dead Man's Hand: "same thing as before. see where we can improve this concept". Before = crits are almost useless
    - [ ] Flail Grip
    - [ ] Wrecking Ball: "it could be something related to grabbing the enemy itself"
  - Redo what it does:
    - [x] Both Barrels: "shoot 2 pellets side by side, with some convergence. then, change the crosshair to reflect it, almost like 2 circle that meet on the center (a bit like a venn diagram)"
    - [ ] Bell Cord: "also having audio queue here"
    - [ ] Tailwhip
    - [ ] Fish Hooks: "maybe we could join this concept with the wrecking ball? i think could be good so we dont have 2 "heavy metal ball" parts on the whip"
    - [x] Needle: "we could double strong part damage instead"
  - Redo both:
    - [ ] Loose Screw
    - [ ] Glass Eye: "this comes back to that thing that crits are almost useless here"
  - Kept, with a wish:
    - [ ] Brass Horn: "maybe this one could have a slightly different shooting sound? lets also tinker with that where it fits"
    - [ ] Fisherman's Reel: "just improve a bit the reel integration on the weapon"
    - [ ] Long Nose: "we could have the indicator in the audio instead, something subtle but noticeble"
    - [ ] Spur: "we could have it spin also and some sfx"
    - [ ] Skid Plate: "we can improve on this one, but i like it"
    - [ ] Ninth Chamber (Seventh Chamber on the page): "have some sfx on that last shot"
  - Kept as they are: Kickback, Long Tom, Merry-Go-Round, Trick Shot, Needle's Eye, Ball and Chain, Three Tails, Riding Crop, Spinning Top, Faster Than Sound, Skipping Rope, Drover's Cord
  - [ ] **Idle animations**: "we could improve on the idle animations for guns too (like when we are not shooting), alongside those cool reload animation"
- **Message 134**
  - [x] **A look at Bloodshot, Anomaly's editing software**: "see if it would work for us to create a teaser for the game, while still in our aesthetic"
    - **Out of date since 27 December, see messages 144 to 147: it does run here now, with sound and titles.** What I wrote then: not yet for us. It's version 0.1.1, films are written as code, and on Linux its 3D runs on the processor and titles, particles and sound didn't run here. Our own way works today: the game plays a recorded run and saves every frame, FFmpeg adds title and music. **Proposal**: film everything in the game, cut it ourselves, look at Bloodshot again later. No teaser is made yet, João only asked for the look
  - [x] "try to search how does anomaly does the voice on the video"
    - Nobody says it anywhere. A comment in Bloodshot's own code gives "Fish Audio voice clips" as its example, so probably that one. A guess, not a fact. Check its terms before using it for the game
- **Message 135, the teaser**: "lets do the teaser now"
  - [x] Creative, and of high quality, like Anomaly's videos on their Twitter. The little test "dont look that good"
    - Made on 25 December, waiting for João. 39 seconds, on the beat of the chase song. It's in `save/teaser-voice.mp4`, `save/teaser-no-voice.mp4` and `save/teaser-whisper.mp4` on João's computer, not in the repository. How it's made: `tools/teaser/README.md`
    - The words in it are proposals, also the last line "Make it Wednesday."
    - Checked picture by picture and with speech recognition. Nobody has listened to it or watched it moving yet
  - [x] "doesnt need to be that long, just showcase a bit of the game and its features"
  - [x] "parts like showing the weapon being customized (can be a 3d model of it), while the camera rotates around it, with it in the center, as we have jump cuts that change the parts, with nice sfx"
  - [x] Try it with and without voice. The voice "just has to be free"
    - Kokoro, free, runs on João's computer. A deep voice and a whispering one
- **Message 136**: [x] "dont need to exacly replicate anomaly's style, just be as good as it"
- **Message 137**: [x] "since this is a game, should have gameplay too, but very well integrated in the trailer"
  - The gameplay is the real game, played by bots
- **Message 139, after the first teaser**: "in general, i liked a lot the vibe of the trailer"
  - [x] "dont rebuild it yet. give me more ideas and lets work a bit on the screenplay before it". The screenplay is a page, `board/teaser.html`, answered in message 140
  - [ ] No voice: "i didnt like the voices". ("no audio" is read as no voice, music and sounds stay. Said so on the page)
  - [ ] Less text, and "less AI looking text (it was not very good)", "just hard to read the text sometimes". Asked on the page: the sentences or the letters
  - [ ] **The part showcase as a turn**: the weapon is seen at 20 degrees, the camera goes around it, at 30 a part changes, at 40 again, "mixing and matching parts to show the flexibility of the system". The numbers don't have to be exact
  - [ ] "some nice sfx that plays when the part changes, make it so we *feel* it"
  - Seen while drawing it: Both Barrels' pipes stick out of the Brass Horn when you look at it from the front. The first teaser had up to five parts on one gun, the rule is three
- **Message 140, the teaser report**: "lets do another design round". The designs are a page, `board/teaser-2.html`, answered in message 141
  - [~] All six scenes stay. The calendar has to "accelerate towards the end too, to give some dynamism"
  - [~] A second turn, "maybe with another weapon, and could just display the name of the weapon in the background - maybe with somechanging fonts and colors". Drawn with the revolver
  - [~] In the turn a part is first knocked off, later it's clean cuts. "it could end this scene with the gun shooting as a transition to the next one". One weapon in a turn
  - [~] The gun plays the drum break. The King gets closer: maybe. No: losing once, three doors, one single turn, a second film of 10 seconds
  - [~] Text: only the calendar and small part names. The **sentences** looked like AI
  - [~] "text to the screen like it was slammed on it, maybe during the gameplay", reusing some of the big background text, which was "underwhelming". "more stylized text, maybe with some low-poly (in the game style) blood dripping from it", and a sound when it comes
  - [~] A place for the masks, without text, "but still not just mask and dark background"
  - [~] More sounds that belong to a movement. João's example, "no need to do it": turning to the right with motion blur and a woosh of wind
- **Message 141, the second teaser report**: "Good, build it"
  - [~] The second film: 36 seconds, no voice, no sentences. Finished on 26 December 2026, waiting for what João says. It's `save/teaser-2.mp4` on João's computer. How it's made: `tools/teaser/README.md`
  - [~] "the paper sound is bad. you can get samples online". Now real recordings of pages, all public domain (list in `tools/teaser/README.md`)
  - [~] A new barrel "looks too similar to the other ones" (its sound). Now barrels are pipes that slide on and ring, Both Barrels rings twice, and Short Goodbye pops
  - [x] Words that slam: weapon and part names, and single words like Dance. In bone with blood. "Short Goodbye" was all blood at first, and hard to read
  - Cut: the word that stands in the street, and the masks between the shots. The masks are only on the workshop wall
- **Message 143, the next build round** (27 December). João lets DeepSeek V4.1 Flash agents help with the code. 3D, sounds and design stay with Claude, and all their code is read before it goes in
  - [ ] **Both Barrels** first, as asked in message 133: "shoot 2 pellets side by side, with some convergence ... almost like 2 circle that meet on the center (a bit like a venn diagram)"
    - Built, waiting for João to play it. Bots do about as well with it as with the plain shotgun (749 and 773 kills in a night, 40 nights each). The first numbers made it weaker, so the longer wait between shots went and the slugs got thicker
    - **Proposals:** two heavy slugs from two barrels, 0.84 m apart, that meet 12 metres ahead. Between two people each gets one, one person gets both. Where they meet they hit half again as hard. The two circles of the crosshair stand where the slugs go at the distance of what you look at, and they turn gold when both hit the same person there
    - [~] **Its aim** (message 148): "Remove the inner part of the double barrel aim. ... way prettier of course. Give me some options". The filled middle is gone, and the circles are open towards each other as in João's drawing. Four to choose from in the settings: Open, Joined, Blades, Iron. Iron has the hooks of the drawing and is on until João picks one
  - [ ] **"start working on the new parts"**, read as the list of parts to redo from message 133. In small rounds. The first round:
    - [ ] Reverse Choke and Ejector Seat: new looks that change the outline. The chair goes, the spring stays
    - [ ] The small wishes: Spur spins and clicks, Ninth Chamber's last shot has its own sound, Long Nose is heard instead of shown, Bell Cord rings higher with every hit, Brass Horn shoots with its own sound, Needle doubles the damage of the strong part
  - [ ] **"and the gauntlet"**: the weapon without parts first, with Lift as its second attack (message 109)
    - **Proposals:** left and right take turns. Whoever you punch flies and hurts whoever they hit, that is how it reaches far. Somebody who is in the air already flies much harder, so Lift and then a punch is a cannon. The candle stands on the back of the left gauntlet
    - Built without parts, waiting for João to play it. 38 damage a punch, about four a second, 3.2 metres, the two closest to where you look. Fourth card in the menu, key 4 in the grey room
    - Bots that play like a person, 40 nights each: 446 kills with the gauntlets, 539 with the whip, 282 with the shotgun. But their candle ran out in 17 of the 40 nights (whip 0, shotgun 1), so with the gauntlets it may be harder to keep the candle fed. Look at this after João has played
    - Without parts, the doors and the smith give masks or Royal cards in their place. The parts for the gauntlets are still to come
  - [ ] **"for some attacks (maybe weapons with parts) and secondary attacks we could have it in third person, with some cool animation going back"**
    - **Proposals:** only for what takes a moment, never for what you do all the time: the Wrecking Ball while somebody circles you, the Spinning Top, Stomp, and Both Feet in the air. You still aim at the same point. Going back, the camera flies into the back of your head and you see the inside of your mask close around your eyes. A setting with off, only the long ones, and all of them
    - Built, waiting for João to play it. All four were seen in real attacks, in still pictures. In the Spinning Top the arm and the whip go round with you, and the end of the whip leaves a streak
- **Messages 144 to 147, Bloodshot and the pictures** (27 December)
  - [x] "did we use bloodshot for the video?" No. Both teasers are the game's own pictures, Blender, our Python scripts and FFmpeg
  - [x] "how have you been generating the images? Like the gauntlet one". Modelled in code, drawn by Blender, no image AI. Answered in the chat
  - [~] "spawn a subagent to create the trailer in bloodshot. Make sure it has the resources ... and assets it needs". It's a DeepSeek agent that "will just reuse what we already have for assets". Its guide is `~/.cache/fps-bloodshot/GUIDE.md`, its film will be `~/.cache/fps-bloodshot/out/trailer-bloodshot.mp4`
    - **Proposal:** same scenes, order and sound as the second teaser, so the two can be compared
  - [~] "you could try making assets in bloodshot itself, I think it also tries to be some sort of replacement for blender"
    - Tried with a melted candle (`wax_candle.blood`). It looks good: soft wax, 19 seconds for a picture. For the game itself Blender stays, because the game needs simple models with named materials and light baked into them, and Bloodshot only writes GLB. **Proposal:** use it for shots in films, not for the game's models
- **Messages 148 and 149** (27 December)
  - The aim of Both Barrels: see message 143 above
  - [ ] "what else should we do game wise?" Answered in the chat with a proposal, waiting for João
  - [x] "make the sensibility be like Fortnite's one (in the sense of the scale, so I can port mine more easily)". The first row of the settings is a percentage now, 0.1 at a time, and 1% turns you 0.005555 degrees for each dot of the mouse, as in Fortnite. The old 1.00 is 9.0%, so nothing feels different until it is changed. Fortnite has one number for left and right and one for up and down, here it is one for both
- Not wanted: sounds that change with the ground, kills that change with the place, anything for under water

**8. Things to wear, last**: see step 5.

Also asked for: note fields in more places, and a part of the page only for second attacks and what goes with them. Both are on the page.

Set aside: trunks. João: "keep it somewhere if we need it later".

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

- [ ] **Messages 150 to 152 (27 December)**
  - [x] "start reworking the menu for a way better one. Won't be the final one yet": the menu is the workshop now, a real room with five cameras (go out, which night, practice, settings, leave). You stand somewhere else in each one, and hold the weapon you picked. The pause menu and the settings use the same words. The old booklets are a choice on the Picture page ("Main menu"). It has not been seen by João yet
    - Not there yet: the bench as a place for the weapon, the book, costumes in the mirror, the first run to the workshop as tutorial
    - "Tuesday, again" stands where the name goes, because the game has no name
  - [x] "How are we on the other tasks? What else is left?" Answer in the chat
  - [x] "the lift now also looks like the hands turn into a kick for some reason. make it so look like an uppercut": the back of the hand and the mask look at you, and the arm stands under the fist
  - [x] "have some sort of sequence of hits happen, not just the same animation": right, left, hook, smash. Wait three quarters of a second and it starts again. A Lift in between keeps your place
  - [x] "make the animations better to feel more impact": the picture stops for a moment, your head goes with the blow, sparks, dust, three thin lines
  - [x] "make the hit a tiny bit heavier, like slower speed and more damage (with a heavier feel)": 46 damage instead of less, 0.34 s between two
  - [x] "make the last hit on a sequence be a heavier one (like it can hit with both hands in a downwards motion on the enemies head)": both fists down on the head, 2.5 times the damage, throws people on the ground
  - [ ] "mess with this combo idea on some parts. come up with some ideas". Ideas first, João picks, then they get built
  - [x] "i want this weapon to also feel a bit like hades' gauntlets": you step in to somebody just out of reach
  - [x] "why do the big enemies just fall when they are hit? this make them a bit too weak": they only stumble now. Four normal blows in a row make a big head fall, two a huddle, and then it stands firm for 2.2 s

- [ ] **Messages 153 to 156 (27 December)**
  - [x] "make shift toggle the candle burn, or hit it for some time (and greater visual effect of whats happening)": press on, press off. In the settings also for four seconds, or hold. The key is C since message 165
  - [ ] "mini boss is also wayy to easy"
  - [ ] "each boss and mini boss should have unique attack sets that make fighting them different and having to think about it. similar to how hades bosses are. do some research (not only for hades)"
  - [ ] "a boss that messes even more with the music, like hades 2 sirens are. maybe some marching band or a bloco de carnaval or something like this. come back to me with ideas". Ideas first
  - [x] "show the current level": next to your health

- [ ] **Messages 157 to 167 (27 December)**
  - [x] "the kills give no health is a bit too harsh": Dry Mouth gives half now
  - [x] "improve on the animations for the tags on the whole screen into the patches on the corner (it should move into that direction) - and it should be a bit less time": you read it for 1.8 s, then it rolls up and flies into its corner
  - [ ] "the judges boss fight is way too unbalanced for melee weapons": I only made their signs kinder, and that was the wrong thing (message 180). What's wrong is that you can't reach them. On the design page
  - [x] "the lift should also throw the person higher": 4.5 m
  - [x] "increase a bit the health for the enemies in general, in special bosses and mini bosses": normal ones 15 to 25 % more, bosses 30 to 40 %, small bosses 55 to 65 %
  - [x] "i also got 2 shops in a row after the 1st boss fight": no door leads to a shop when the next street has one, or one of the last two had
  - [x] "a better indication for the gentleman passing": he comes in the middle of the fight, everything stands still, your head turns to him, two crooked pictures, his name, a waltz of his own, and back. 3.2 s, jump ends it, and it can be turned off (Camera, When the Gentleman walks by). `passing.rs`
    - Only he has it. Other small bosses could get one each. Ask first
  - [x] "the game menu is very slow when i go back to the game from t3 code": with "Match the monitor" on a window nobody sees gets one picture a second. Now the clock holds it while you're away, and never both at once. **João has to say if it's gone**. Work on this computer also takes a lot of the processor, so it runs at the lowest priority now (`chrt -i 0`)
  - [x] "the things in the shop should stay in position when i buy something": also their keys
  - [x] "make C be candle now and gear goes back to SHIFT": sliding is only on Ctrl now
  - [x] "the old weapon images are still showing the candle on them": whip, shotgun and revolver printed again
  - [ ] "what does range on the revolver do?" Answer: almost nothing, it reaches 70 m already. Ask if it should stop coming up for the revolver

- [ ] **Messages 168 to 183 (27 December)**
  - [x] "a revolver with merry go round now has auto attack on m1": one press is one shot, for every revolver
  - [x] "the umbrella (item that when holding space you fall slow) activate third person"
  - [x] "a difficulty stat, that makes more enemies spawn, like in megabonk": 8, 14 or 22 % more people. The Royal one brings the next wave sooner. Name and numbers are mine
  - [x] "a cool death animation, it could go in third person": 3 s, jump skips it, off in the settings. Killed and unmasked look different. `ending.rs`
  - [x] "after clicking to enter a match, then you should be prompted to select your gun"
  - [x] "wrecking ball should happen while i hold the button"
  - [x] "candle blaze be for a short amount of time (like 1.5s) then you could also spam it to get a longer duration. then, it happens some noise everytime you press the button": 1.5 s a press, up to 6 s together, a ring of fire and a sound one step higher each time
  - [x] "better sliding animation while in third person": the body bends at hips and knees. `models/bent.rs`
  - [x] "some indication for bosses on the next door, like a small skull for a mini one and a big for normal boss"
  - [x] "question marks should only be for special things": half the time the Gentleman comes, otherwise a fuller street with the reward at once. What's behind it is mine, asked on the page
  - [x] "a faint fishing reel sound on snd attack with that part". Nobody has listened to it yet
  - [x] "why is the gauntlet still uppercutting so weird? feels like my right arm is my left one": the fist was turned the wrong way round and went to the left
  - [x] "the lift should also always push the enemy higher than me": 3 m above the highest point you reach yourself
  - [ ] "lets do a design round now for the gauntlet parts and any other thing that still may be open and relevant for this sprint": `board/sprint.html`
  - [x] "why did you write "as fortnite" on the sensibility? it makes no sense": it says "Mouse speed" now, with the same scale
  - [x] "is the thing i asked for the gentleman in? because i dont feel like so": it was in, but he came in 9 % of the rooms and never in João's last night (played back). 25 % now, and `add gentleman` in the console calls him
  - [ ] "the problem is i cant hit them with melee. lets talk about this on the next design document too": the Judges, on the page
  - [x] "i should also be able to hit enemies i throw in the air": after a Lift they were out of reach most of the time. A punch jumps up to them now, from up to 3 m further away
  - [x] "heavy enemies should get lifted less": the height is divided by their weight. A huddle goes 1.2 m up, a big head 0.9 m, everybody normal at least 3 m
  - [x] "timer should be paused after the room is cleared": it stands still until you are in the next room

- [ ] **Messages 184 to 189 (27 December), the answers to `board/sprint.html`**
  - The Judges
    - [ ] "A, he comes down. but also allow to break the legs of it (but more difficult and better intiution that it is breakable)"
    - [ ] Each judge attacks in its own way: yes
    - [ ] The sign against missing becomes "No second attack"
  - Gauntlet parts, first Clap, One-Two, Too Many Hands, Handstand and what replaces Piston. Then the others
    - [ ] Piston: "Another idea. idk if this is the best because i would have to track on which of it i am"
    - [ ] Clap, One-Two, Too Many Hands, Tug of War, Brass, Bare Bones, Uppercut, Winch, Slingshot, Handstand, Pickpocket, Encore, Backwards: "Build it"
    - [ ] Bowling: "Build it. it should also be like you punch with both your hands almost together in the chest"
    - [ ] "in general, try make the attacks more realistic looking in the animation sense, because it still feels a bit cartoonish sometimes"
  - Small bosses
    - [ ] The rules on the page: yes. "they should be balanced for all types of weapons. do this also for the other bosses we dont talk about here and come back to me on the next report"
    - [ ] The Big Mouth, the Godmother, the Triplets, the Gentleman: "Good, build it". The Gentleman first
    - [x] The Gentleman: "make it 15% and he can only appear once per match"
    - [x] Built 2026-12-27, 2.6 seconds, jump ends them, no new sounds yet: "we should have these sort of small intros for every boss ... a bit of a zoom in, they do something, etc. sort of like how hades does it too"
  - The boss that plays with the music
    - [ ] A, the Block is the band. The Conductor: yes, later. The sound truck: no
  - Open things
    - [ ] Range for the revolver: "Give it another effect"
    - [x] Question marks: "for now, i think nothing". Difficulty: good
    - [x] The aim of Both Barrels: "Iron. but it should have a more consistent idle position". It rests as if somebody stood 5 m away, and only moves when you point at somebody
    - [ ] After this round: five gauntlet parts
  - A second design round: `board/sprint-2.html`, waiting for João's report. How every boss goes with every weapon was measured with bots, 24 nights each (the table is on the page). They last 5 to 35 seconds, and the plan says 90
    - [ ] "we should have more difference between each act. as of now is the same enemies, the same music, the same maps (or atleast very similar ones, with very similar theme)"
    - [ ] "go through everything we have in the game now, items, parts, level ups, masks, etc and lets see what dont fit anymore, what can be improved/changed and what else can we add to make it more cohesive"
    - [ ] "what are the slots of the fists? because we should be able to have at least 3. maybe one fixed one for both hands and each hand has a separate slot, totalizing to 3? give me options"
    - [ ] "tell me if there is anything else i need to check in the game to give my opinion (specially on the menus)"
  - [x] "the candle does not have the sound indicator it should have every time i press C": it sat in the part of the program that only runs after a console command, so it was never heard while playing. The Gentleman's film was in the same place. Both work now, checked with real keys and without the console
  - [x] "we should make it less time. half of what is right now": 0.75 s a press, 3 s at most
  - [x] "the goat hook is making the shotgun sound too": reaching out swings through the air, and only catching somebody makes the hook's sound
  - [~] An Opus helper made the models: all four groups are finished and on main since 27 December, João's marks are asked on `board/sprint-3.html`. What still has to move (claw, screw, eyeball, both fists): `~/.cache/fps-gaunt/tasks/model-notes.md`. The ideas are on `board/sprint-2.html`. "you should also get going on the parts redesign. on this next report come to me with ideas of the ones i asked to re-do the feel while you spawn a opus subagent to do the models for me"
  - [x] "both feet on 3rd person is weird": it's a real kick now. The knees come up, both feet go out, you hang flat in the air behind them, and the camera stands more to the side
  - [~] On the page. "the music also should have calmer variants and be reactive"
  - [x] "give better visual indicator for slamming too": while you fall, a ring lies where you'll land, as wide as the slam hits. It's gold when the slam is hard enough to throw people, and pale when it isn't. A second ring closes in as you get close, thin lines go by, and a wave runs out as far as it hits. Setting: Camera, Sign of a slam

- [ ] **Message 190 (27 December), the answers to `board/sprint-2.html`**
  - The acts: yes to water, procession, parade and to paper, wax, gold
    - [~] The Slopes first, starting with the Long Stairs and the Stilt Walker
        - [x] The Stilt Walker, with its own model: a moon for a face, long striped trousers, a closed frevo umbrella with an iron point (the look is our proposal). A kick, a punch, a slide or the whip's catch makes it fall like a tree, and it crushes who is there. Check: `run whip`, then `visit long_stairs`
        - [x] Wax: the first hit only cracks the shell, a hard one goes through all of it. Only in the Long Stairs so far
        - [ ] How the Long Stairs look (no lamps, candles, violet cloth, bells, rain down the stairs), its song, a real sound for the wax
    - [ ] The ways between acts, "with the acts"
  - The band
    - [ ] A calm version of every song. One song for each act
    - [x] Built, but the recordings for the solo are missing: It reacts to: burning (a wild solo), kills in a row without being hit (one more player each, a hit sends one home), the candle nearly out (only the bass and one voice)
  - Bosses
    - [~] Three rounds, small ones two. 60 seconds, small ones 25. Close and far both fair
        - [x] The big ones: a third of their life per round, then they break free. Whoever stays far away gets more thrown at them, and every boss comes within reach of a fist by itself
        - [x] The Judges come down: the one whose sign you break jumps down in front of you, sign in hand, for about ten seconds. A wave to jump over, a swing to slide under, bad marks to hit back. The legs of the stand break in two steps you can see. "No second attack" is the third sign. Bots need 30 to 90 seconds
        - [ ] The Entrudo and the King are still too short (15 to 25 seconds for bots), that comes with their new attacks. The Entrudo has 10,000 health until then, with 14,000 no bot won
        - [ ] The small ones: two rounds, 25 seconds (branch `t3/small-bosses-new-attacks-and-two-rounds`)
    - [ ] The Entrudo and the King as on the page. All intros, always
    - [~] "we should have more indicators to when the health is low: red edges on the screen, heartbeat, etc". Built: red edges that beat with a heart, faded colours, the health bar swells. Can be turned down in the settings ("Low health")
  - The fists
    - [~] C, four places. Built on 28 December: both fists, right arm, left arm, masks, and an arm part fits either arm (drag it to the other one). **Still open: the round João wants to close it.** "could be nice if any left arm part could also fit the right arm, so basically you get 2 slots for the same category. then, we can also have the masks serve for things that should be mutually exclusive. i want another round afterwards so we can close this"
    - [x] The first five gauntlet parts, built on 28 December, each with its own model: Clap, One-Two, Too Many Hands, Handstand, Piston. With bots: none 0 of 16 nights won, One-Two 7, Clap 2, Piston 2, Too Many Hands 1, Handstand 0. To be played. Their sounds are still borrowed from others
    - [x] Piston: Pressure, "independent of the combo sequence, so it doesnt feel like just one more sequence part"
  - Parts that feel new
    - [x] Bell Cord ("it should still be hurting more"), Tailwhip, Fish Hooks, Wrecking Ball, Loose Screw, Glass Eye: "Build it". Built on 28 December, not played yet. Decided by us: the Loose Screw brings two more shells, or the eighth shot would never come. A Fish Hook's line is at least 6 metres and always 3 more than where they were hooked, because the whip itself reaches 9. The big bell doesn't stop bosses. The mark of the Glass Eye is an eye of candle light. Sounds are old ones at another pitch
    - [ ] Dead Man's Hand: "Change it. too much"
    - [x] Range on the revolver: thicker bullets
  - What doesn't fit
    - [x] Comet Tail: yes. "lets also make blaze burns be 1s/5s max". Never faster than one hard throw at top speed (62 m/s), and only the first press in the air lifts you
    - [ ] Snuffer: "Change it"
    - [x] Stage Fright waits. Held Breath of the Buzzard becomes Long Drop. Church Key, Overfull, Censer and Yo-Yo, the Beggar for whip and fists: yes
    - [ ] Critical hits: yes, "but now i dont think we need crit chance anymore, since those special attacks are already crit. the card now does only damage and the mask allows for normal attacks to crit maybe? lets think this one through next round also"
    - [ ] "think of more level ups for the melees and the guns also. i would also like them to be almost the same amount"
    - [x] Masks Lantern and Strongman. Items Coffin Nail, Lamp Oil, Tightrope
    - [x] João (195): "why are the masks on this style? it was not the one i wanted". Both new masks had the old black print. Now painted and carved like the others, on the card and on the belt, and the three items and the new stitches have their own pictures. Check: a test fails if a card has no picture or one from another card
    - [ ] "think of more weapon parts too, i feel like there are too little. maybe we have more slots?"
  - What João looked at
    - [x] Main menu, choosing a weapon, which night, cards, Both Feet, the Gentleman, the sound of C: good
    - [~] The settings: "most of them i think are fine. you can clean it up a bit". Seven that were settled are hidden now, unless you changed them
    - [~] What you carry: "just decrease a bit the needed hover amount on the weapons". Built: 0.10 s for the first, 0.30 s for the rest
    - [ ] The end of a night: "Change it"
    - [~] The sign for a slam: "make it almost like some dirt is displaced from the ground. no particles going up, just a tiny spiked raise on what is now that dotted line". Built: a low jagged lip of dirt in a ring

- [ ] **Message 191 (27 December)**
  - [~] "on the implementation round, lets also do more things at once. you can spawn many subagents"
  - [ ] "for this next design, start talking about the fittin and gear"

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
- [x] **The third design round:** `board/sprint-3.html`, answered with message 219. Eight code tasks run with DeepSeek helpers next to it (see `board/handoff.md`)
- [x] **Message 194:** "when i press the button before going into some room (be that choosing from card, clicking from the main menu, etc) i also attack. fix this". Fixed: a button pressed in a menu only counts after you let go of it. A button you already held in the fight goes on
- [~] **The band reacts** (message 190): built and on main on 27 December, João hasn't heard it yet. A fight starts with drums and bass, each kill without a hit brings one more (guitars, then the saxophone or trumpet), a hit sends one home. Candle nearly out: bass and one voice. One song for each act, the Slopes play the heavy one until theirs exists. **Missing:** a solo of its own (the saxophone or trumpet layer stands in), calm versions of both songs, the song for the Slopes
- [x] **Message 196:** "found a bug: the kick in the air from the shotgun allows you to fly indefinetly. it should only boost you up when you hit someone". Fixed: Both Feet only throws you back when the kick hits somebody, and the Dancing Shoe holds you up only once until you land or hit somebody (it had the same hole, my change). Check: a test kicks the air 30 metres up and falls just as fast
- [x] **Message 197:** "reverse choke still has the old image on the selecion (but not on the weapon)". Fixed: the card shows the grappling hook. The model had been changed, but its picture was never baked again. All parts of the whip, the shotgun and the revolver were looked at: only the Ejector Seat had the same mistake, fixed too
- [x] **Message 198:** "the reverse choke feels too unnoticable, both on the effect per se and a visual indicator that i proc-ed". The hook leaves the muzzle, sits in whoever you hit, and a rope pulls you off your feet and all the way to them (17 to 34 m/s, faster from further away). They aren't pushed away any more. Its own model for the hook, the view gets wide for a moment, a clang and the reel. Check: a test shoots from 6, 14 and 24 metres and has to arrive
- [~] **Message 199:** "judges fight is still a bit annoying, most often than not i have issues with the candle. maybe should throw more people into there. give me a few more ideas on the next round"
  - [x] More people: 9 around instead of 5, three at a time every 1.2 s instead of two every 1.6 s. In João's own fight (104 s, the night of 28 December) there were only 5 or 6, which is just enough for the candle to burn at full speed and too few to feed it. With bots its lowest point went from 25% to 50% (whip, human-like) and from 44% to 65% (shotgun). To be played
  - [ ] **A few more ideas for the Judges' fight on the next design page**
- [x] **Message 200:** "the double barrel is a bit weird, because sometime there is only one shell loaded and neither i can shoot, nor it reloads for me. make it so that if i have only 1 shell, it reloads as if i had 0". Fixed: too few shells for one shot count as none, also for the crosshair and for what happens when you reload empty. Shooting closes the gun only once a whole shot is in there
- [x] **Message 201:** "all the enemies were gone and nothing else spawned (but was still in the combat). it also didnt even appear the last enemies indicator". Found in the recording of that night: six Stilt Walkers lay in the Long Stairs forever, some inside of the steps, and the sign only comes for the last three. Fixed: they get up after 3 s (our proposal), they lie along the hill, and the sign also comes when you have seen nobody for 4 s
- [x] **Message 202:** "the bosses thing appear while im selecting a weapon". Fixed: whoever waits in a room comes in after you have chosen your cards, and their bar only after they came in
- [x] **Message 203:** "i just had the animation cancel because i was pressing W. make it so having to hold space or esc to cancel". Before, one press of jump was enough, also one from running into the room. Now you hold Space or Esc for 0.6 s, and what was already down doesn't count. The same for bosses coming in, the Gentleman and dying. A small sign at the bottom right shows it. W itself ended nothing in the code, so if it still happens, ask which animation it was
- [~] **Message 204:** "enemies seem white-ish for some reason here". That was the wax of the Slopes (the first hit only cracks the shell), drawn as one flat pale film over everything. Now it is wax that runs down them in drips and stands in the light, and their own colours stay. The look is our proposal, to be looked at by João
- [x] **Message 205:** "the tall guys would just fall to the ground and stay there. make sure this dont happen". The same as 201: they lie for 3 s and get up in 0.8 s. The check that runs in every test, bot night and random game now fails if one lies there longer
- [x] **Message 206:** "on the entrudo, the floor dealing damage is way too punitive for the melee weapons". Built (the numbers are our proposal): the water only hurts after you stood in it for 0.9 s, and in the air you dry twice as fast. For the whip and the fists it takes twice as long and hurts less than half as much. With bots the fight costs the whip 57 health instead of 91, and the fists 24 instead of 48. To be played
- [x] **Message 207:** "make sure i can shoot while transitioning from first person to third and vice versa. this is supposed to be more of a visual thing, not impact gameplay". The camera never stopped you, the wait after the attack did: 0.6 s after Both Feet, 0.9 s after Stomp, 0.45 s after the Wrecking Ball. Now only the attack itself waits, and you can shoot or crack the whip as soon as the blow is out. On the way back the gun is there at once if you shoot. Check: a test
- [~] **Message 208:** the Loose Screw and stylish guns
  - [x] "it should start more screwed and gets looser as i shoot, then when i take the damage, it goes off the weapon and other one appears in, with a nice animation of it being screwed". Built: `view/screw.rs`
  - [ ] **On the next design page: ideas for stylish animations of the guns.** "work on the animations for the guns - like the "stylish" shotguns animations. actually, give ideas on the next design round". The revolver's reload is the bar: "i think the revolver reload animation is pretty nice" (210)
- [x] **Message 209:** "on the revolver that you can hold m1, it is stronger than just spamming m1 (and make max hold time a little bit shorter". Cold Thumb: 0.7 s instead of 0.9, up to five times the damage instead of three, and fire rate makes it load faster. Check: a test compares holding with clicking, also with four fire rate cards
- [x] **Message 210:** "dead eye is straght up blocking line of sight. you can make it like the eye almost dissaper when you aim with it". The spyglass is nearly gone while you aim
- [x] Found by us: whoever was a hair inside a wall rose straight up, over the roofs, and could come down where nobody gets out. Two test nights never ended because of it. Now they come out at the side
- [x] **Message 211:** "though lady suzan is bugged with the animation". Built: `view/susan.rs`, one shell after the other slides into the turning cylinder
- [x] **Message 212:** the Ninth Chamber's crosshair shows the last shell as the special one
- [x] **Message 213:** an animation for the Wrecking Ball's grab. The claw flies out, snaps shut and the cord winds in, before the camera goes out. When it misses you see that too
- [x] **Messages 214, 216 and 218:** "go though all the parts and ensure they are all in a place they make sense mechanically and visually". All parts of all weapons were looked at. Changed (the places are our proposal): Riding Crop is a cord, Ball and Chain a tip, Short Goodbye a barrel, the shotgun's place "Trigger" is called Lock. Bell Cord has eight small bells along the cord and leaves the tip alone, Skipping Rope has wooden beads and no second handle at the tip. Check: a test puts every part next to every other one and looks that both can be seen
- [x] **Message 215:** "i think there may be some old descriptions still. make sure all of them are up to date". Every text of parts, items, masks, level-ups and handicaps was compared with the rules. Old ones: Riding Crop, Faster Than Sound, Lamp Oil, Comet Tail, the Lantern (they said "C", but the button can be another one), Drowned Rosary, Coat Hook
- [x] **Message 217:** "make it so, that when we have it on the weapon, holding m1 does not spam attack, but "leaves" it there and we can beat it with the tailwhip". Built: one crack, then the tail stays out. The faster you turn, the harder it hits (up to 1.6 times). To be played
- [x] Found by us: with Short Goodbye and Coat Hook you could never load again in front of a boss, because it's too heavy to carry. Now it gets a kick
- **ON HOLD since 28 December 2026.** What is still open under message 219 is mostly built, but on branches that aren't merged. The table is in `board/handoff.md`
- **Message 219, the report on `board/sprint-3.html`, in João's order.** The exact texts of what was agreed are on that page
  - The Fitting
    - [ ] First version (`ft-first`, `ft-place`, `ft-open`): in the workshop, everything is really on you. Weapon, gear, first level of nine perks, mask hooks, a mask or a part to start with, bans. All open for now
    - [ ] Quick way out (`ft-quick`) and three hangers (`ft-suits`)
    - [ ] A boss can leave you gear if you brought none (`ft-found`)
    - [ ] **Next page:** "i feel like i have too much points ... maybe we need to add more and i think we should buff perks, there arent much i desperatly want to add ... 1 gun + hook is 4 points only. give a few ideas here". Also what was talked about before and is missing: second levels, wildcards, ash
    - [ ] Later, its own round: how the game opens up ("lets later lay out the progression itself of the game")
  - Gear
    - [ ] First four: Meat Hook, Dead Man's Leap, Cat Nails, Thin Blood
    - [ ] Then Flayed Kite ("just be careful to balance it. i dont think it should be full unrestricted flight"), Bone Stilts, Pallbearers. **The rules are in, hidden (`waits` in items.toml) until they have their own models: `docs/MODELS_geartwo.md`**
    - [x] Ballast: "i felt weak. i think it should create a shockwave. also should be a bit slower"
    - [x] Coffin Springs: "also weak, may need a rework, because it is faster now to just bunny hop. maybe a fix could be also when slamming i get thrown twice as high or something like this"
    - [x] False Step: "increase the dash distance and make it proportional to my speed"
    - [x] A button to see yourself in third person while you hold it
  - The fists
    - [x] The four places are closed. The place "Masks" is called Cuffs now (our proposal)
    - [ ] Grindstone, Loud Mouth, Balloon Man
    - [ ] Never the same part on both arms
    - [ ] The rest that was agreed before: Tug of War, Bowling, Brass, Encore, Bare Bones, Backwards, Slingshot, Pickpocket, Uppercut, Winch
  - Parts
    - [x] Four parts on a weapon. The Third Arm then gives a fifth
    - [ ] Whip: Second Snake, Sleeve Knife, Let Go (new place, the wrist), Lamp Post, Wet Leather
    - [ ] Revolver: Night Light, Upside Down (new place, the sight). **Next page:** "give me more of those on the next round"
    - [ ] Shotgun: Room for One More, Black Stitches, Nail Bag, Trip Wire, Church Organ
    - [ ] Dead Man's Hand: a card for every critical hit, and with five the next shot is special. **Next page:** what the special shot does ("lets work on this idea")
    - [ ] Snuffer, the new idea
  - Critical hits
    - [ ] One rule, one card, the Cheat, and things that say they're critical (`cr-rule`, `cr-card`, `cr-cheat`, `cr-items`)
  - Level-ups
    - [ ] The list (`lv-list`) and the eight new ones: Second attack, Burning, Width, Step in, Weight, Fresh Load, Steady, Nerve
  - The end of a night
    - [ ] "just make something better than what we have (the animation now its ok i think). think of megabonk. with a better ending screen". On it: what killed you, how far you got compared to your best, which part or mask did the most
    - [ ] One press skips everything, the next starts a new night with the same things
  - [x] Models: "all them are good"
- **Message 220, notes on the gauntlet parts.** "no need to change now, only take note of it". Nothing is changed yet
  - [ ] **Clap:** "clap gauntlets should basically clap with the drums things". We read this as the two brass cymbals on the palms, as agreed on `board/sprint.html` ("They ring when you clap"): the hands should really bang the cymbals together, seen and heard. If João means the beat of the drums, it's something else, so ask. The sound is still borrowed
  - [ ] **One-Two:** "one two should make attack speed faster, not speed". In the rules it only makes the blows faster (`quicker` in `weapon.rs`, 6% for each hit, up to 45%), never your running. So look for why it doesn't come across: the text only says "faster with every hit" (say attack speed), and every blow steps in at 14 m/s, which can feel like running faster
  - [ ] **Too Many Hands:** "attack are a bit weird". What is weird isn't said. Look at the copied blows in motion first (the two dead arms, 0.28 s after yours), then show João
  - [ ] **Practice menu:** "is wrong also, i can choose 2 rigth arms. though i know this is mid implementation". Cause: `tryout.rs` puts every arm part in the column of the first arm it fits, so all stand under "Right arm" and the second one goes on the left without saying so. It has to show both arms, and let you pick which one. The same part never goes on both
- [~] **The fourth design round:** `board/sprint-4.html`, waiting for João's report. It has the "next page" items of messages 199, 208 and 219: perks and pins, the five cards, six revolver parts, animations of the weapons, five ideas for the Judges
