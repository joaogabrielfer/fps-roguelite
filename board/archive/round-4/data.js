// Single source for the board (index.html) and for ../IDEAS.md (run: node build.mjs).
// Round 4. Earlier rounds are in archive/. IDs are never reused between rounds.
var BOARD = {
  round: 4,

  agreed: [
    ["World", "The last parade, seen through the carnival tape."],
    ["Theme", "Papangus lead everything."],
    ["Look", "Low poly but modern. The picture still rots as your small clock runs out."],
    ["Discovery", "Everything can be found inside the game. Relics, and maybe a few rare items, only give an enigmatic hint."],
    ["Costumes", "Late in the game, and hidden until you meet someone. They change the loadout's rules, and what we have now is the default."],
    ["Reach", "Light enough for a lot of computers, with controllers in mind."],
    ["Two clocks", "A small one that kills refill, inside a 20-minute one that ends with the King."],
    ["At zero", "Something you can't kill comes for you."],
    ["Parts", "At most 3 per weapon. The loadout or a very rare item can raise that."],
    ["Rarity", "Rarer means stranger, not just bigger numbers."],
    ["Movement gear", "All 10 are chosen. Kite, Stilts and Crowd surf took the last seats."],
    ["Tomes are masks", "Everyone has one slot for free. More cost points, cheaper in bulk."],
    ["Where masks come from", "Mask doors are back, a stall on the way sells them, and level-ups rarely offer one."],
    ["Level-ups", "You choose 1 of 3, as in Megabonk. We try this before anything automatic."],
    ["Loadout", "All 10 points from the start. The heart of a build costs 6 or less, and empty categories give something back."],
    ["Normal enemies", "All eight are in."],
    ["Gore", "You can use it: slippery blood, bodies to throw or climb."],
    ["Hub", "The costume workshop."],
    ["Later modes", "Endless, Boss night and Open fair."]
  ],
  dropped: ["the drowned fair, wax procession and dark ride", "mask Graduation during a run, loose pages and the endless shelf", "Blast tether, Paint tin, Passenger, Tightrope, Firecrackers and Pocket float", "Slow burn mode"],

  sections: [
    {
      id: "papangu", nav: "Papangus", title: "You're the papangu",
      intro: "Papangus are the masked revellers of Pernambuco's carnival, best known from Bezerros. Nobody may find out who's under the mask. The older story is darker: they walked ahead of the Ash Wednesday procession with a long whip, hitting whoever blocked the way. In 1831 Recife banned them from Lent processions as \"figures of death and of tyrant\". So in this town carnival never ended, because the one who comes to end it was banned. That's you.",
      blocks: [
        { type: "table", id: "folk", title: "Where the tradition fits", cols: ["The real thing", "In the game"], rows: [
          ["They cleared the way for the procession", "Your job on every map. You walk ahead, and whoever is in front of you gets hit."],
          ["Ash Wednesday ends carnival", "The end of a run. Kill the King and it's finally Wednesday."],
          ["The mayor hands Rei Momo the key to the city, and gets it back on Ash Wednesday", "The King is Rei Momo, and he never gave the key back. It hangs from his hand, and it's why every door is locked."],
          ["If someone recognises you, you lose", "What happens when the candle goes out. See the choice below."],
          ["Neighbours feed papangus angu, a corn porridge", "The stall is a kitchen window. They serve you as long as they don't know who you are."],
          ["The first costumes were old sheets, curtains and tablecloths", "You start in a bedsheet. What you pick up gets sewn onto your sleeves, so you see your build on your own arms."],
          ["Masks of clay, cloth and papier-mâché", "Your tomes, and the face of every enemy. Papier-mâché already looks low poly."]
        ] },
        { type: "list", id: "folkideas", title: "Ideas that come from it", items: [
          { id: "PG1", name: "La Ursa is the Thief", star: true, text: "A carnival bear and its handler, who go around asking for money. The chant says whoever doesn't pay is a cheapskate. As the Thief boss, the bear takes your money and you beat it back out of him." },
          { id: "PG2", name: "The Hook is the whip", star: true, text: "The papangu's own tool. It catches a ledge or a neck and pulls you there." },
          { id: "PG3", name: "The Kite is a frevo umbrella", star: true, text: "The small bright umbrella frevo dancers carry. You glide under it." },
          { id: "PG4", name: "Caretas are the Sprinters", star: true, text: "Masked men from Triunfo with whips and bells. You hear the bells before you see them, which makes a fast enemy fair." },
          { id: "PG5", name: "You knock on doors", star: true, text: "Reward doors are the front doors of houses. What hangs on each one tells you what's inside." },
          { id: "PG6", name: "Frevo that follows your speed", star: true, text: "The music is frevo, slowed down and rotten. The faster you move, the closer it gets to its real tempo. Master the movement and you hear the actual song." },
          { id: "PG7", name: "The Knot is a shared costume", star: true, text: "Several people under one sheet, with too many arms. The Big Head is a giant puppet head, and the Stilt walker is already a carnival stilt walker." },
          { id: "PG8", name: "One meal per act", text: "At the kitchen window you choose one bowl of angu, and it gives a small bonus until the next boss." },
          { id: "PG9", name: "A whip as a later weapon", text: "Very long reach, and the damage is at the tip. If you like this, the Hook should stay a hook." }
        ] },
        { type: "table", id: "care", title: "Handle with care", cols: ["What", "Why"], rows: [
          ["Invent the town", "Inspired by Bezerros, but not Bezerros. Then the horror belongs to nobody's real street."],
          ["Leave some figures out", "The caboclo de lança and the calungas, Homem da Meia-Noite included, have religious meaning. I wouldn't make them monsters."],
          ["Work with people from there", "Mask makers, woodcut artists and frevo musicians from the region would make it better, and it's fair to them."]
        ] },
        { type: "list", id: "titles", title: "A name for the game", intro: "A quick search found no game called Papangu, but there's a progressive rock band from Paraíba with that name. None of these has had a proper check.", items: [
          { id: "TL7", name: "Papangu", star: true, text: "Short, strange and easy to say in any language. It also means a fool or someone badly dressed, which suits a hero in a bedsheet. \"Nobody dies tonight\" could be the line under it." },
          { id: "TL1", name: "Nobody Dies Tonight", text: "The deal, a threat and a joke about roguelites." },
          { id: "TL8", name: "Abre-Alas", text: "The part of a parade that goes first and opens the way. Exactly what you do." },
          { id: "TL11", name: "Make Way", text: "The same idea in English. Sounds like an order." },
          { id: "TL9", name: "Cinzas", text: "Ashes. The Wednesday that never comes." },
          { id: "TL3", name: "Ash Wednesday", text: "The day after carnival. Dark, short, serious." },
          { id: "TL12", name: "Carne Vale", text: "Farewell to meat, the popular explanation of the word carnival. For a game this bloody it's a good joke." },
          { id: "TL13", name: "Quem é Tu?", text: "\"Who are you?\", what everyone shouts at someone in a mask." },
          { id: "TL14", name: "Figure of Death", text: "From the 1831 ban. In Portuguese, Figura de Morte." },
          { id: "TL10", name: "Relho", text: "The papangu's whip. Short, but hard to say in English." },
          { id: "TL2", name: "The Last Parade", text: "Direct, and says what the place is." },
          { id: "TL4", name: "Rewind the Parade", text: "Puts the tape first." },
          { id: "TL5", name: "Keep the Drums Playing", text: "What the city wants. You want the opposite." },
          { id: "TL6", name: "Wick", text: "Very short, and about the thing you stare at all run." }
        ] },
        { type: "choice", id: "CV", title: "Cover ideas", q: "Rough sketches, drawn from the same models as the looks below. Try other names on them.", draw: "cover", tryNames: ["Papangu", "Nobody Dies Tonight", "Abre-Alas", "Make Way", "Cinzas", "Carne Vale"], options: [
          { id: "CV1", name: "The mask by candlelight", star: true, text: "One face, lit from below by your candle. It still reads as a tiny store icon, and nothing else on the shelf looks like it." },
          { id: "CV2", name: "Clearing the way", text: "You in front with the whip, the King and his key behind. Tells the whole game in one picture." },
          { id: "CV3", name: "One bare face", text: "Hundreds of masks and one person without. Unsettling, and it hides a story." },
          { id: "CV4", name: "The cordel", text: "A cheap printed booklet in woodcut on pink paper. The most Pernambuco of the four, and also good for the soundtrack or a special edition." }
        ] }
      ]
    },

    {
      id: "people", nav: "Costumes", title: "One papangu, many costumes",
      intro: "Your ideas, joined. There's only ever one papangu, and what changes is the costume, which rewrites the rules of the loadout. Costumes come from people you find in hidden rooms, and the game never says they exist. What we've designed so far is the default bedsheet. It's all for late in the game, but the loadout's limits should be written as data from day one, so a costume is only a new set of numbers.",
      blocks: [
        { type: "choice", id: "CO", title: "Different people, or one papangu?", options: [
          { id: "CO1", name: "One papangu, many costumes", star: true, text: "Fits best. The hub is already a costume workshop, nobody ever learns who's under the mask, and there's one hero to write and animate. The people you meet still exist: each one gives you theirs." },
          { id: "CO2", name: "Different characters", text: "Each with their own voice and story. Stronger personalities, but several times the writing, and the mystery of who you are gets weaker." }
        ] },
        { type: "choice", id: "WX", title: "What happens to the wildcards?", options: [
          { id: "WX1", name: "Each costume teaches you one", star: true, text: "Every wildcard starts as a costume's rule. Win a run wearing it and anyone can equip it. Nothing you liked is lost, and new players meet each rule by playing it, not by reading it." },
          { id: "WX2", name: "Costumes replace them", text: "Wildcards disappear, and to break a rule you change clothes. Simplest to understand, but you can't mix two rules." },
          { id: "WX3", name: "Two separate systems", text: "Both exist from the middle of the game. The most combinations, and the hardest to balance." }
        ] },
        { type: "list", id: "cast", title: "The costumes", intro: "The wildcard each one comes from is next to its ID. Points are what you get to spend in the loadout.", layout: "table", cols: ["Points", "What's different", "What you give up"], items: [
          { id: "PC1", name: "The Bedsheet", tag: "default", star: true, f: ["10", "Nothing. This is the game as designed so far.", "Nothing. Always the most flexible, so it never becomes the beginner's choice."] },
          { id: "PC2", name: "The Frevo Costume", tag: "Two Gears", star: true, f: ["9", "Two pieces of movement gear, and the second is free.", "One mask slot, and no way to get more."] },
          { id: "PC3", name: "The Butcher's Apron", tag: "Gunsmith", star: true, f: ["10", "Melee weapons only, with a fourth part from the start.", "Every gun, and any mask slot past the third."] },
          { id: "PC4", name: "The Shared Sheet", tag: "Akimbo", star: true, f: ["8", "Someone else is under there with you. Two weapons, one on each attack button, sharing 3 part slots.", "Second attacks and starting parts."] },
          { id: "PC5", name: "The Mask Maker's Coat", tag: "Deep Ink", star: true, f: ["10", "Masks hold 3 inscriptions, and both start already grown.", "Any mask past the second."] },
          { id: "PC6", name: "The King's Livery", tag: "All In", star: true, f: ["12", "Double money.", "The exits. The King's servants don't leave the parade."] },
          { id: "PC7", name: "The Bear Suit", tag: "new", star: true, f: ["10", "Your money is your health. Coins heal you, and getting hit makes you drop them.", "Every weapon except the gauntlets. Buying anything hurts."] },
          { id: "PC8", name: "No Costume", tag: "new, found last", star: true, f: ["15", "Your own face. The crowd ignores you until you attack.", "All masks. And whatever comes when the candle goes out is after you from the first minute."] }
        ] },
        { type: "choice", id: "HC", title: "How do you find the first person?", options: [
          { id: "HC1", name: "A house that's already open", star: true, text: "Every door in the game waits for a knock. One night, one is ajar with a light on. Nobody attacks. Someone is sitting there with their costume folded on the table, and they talk to you. It has no reward, so it isn't the unmarked door you cut." },
          { id: "HC2", name: "A voice in the workshop", text: "Someone is living behind a wall of your own hub. Easy to stage, but you'd find them outside the action." },
          { id: "HC3", name: "One who doesn't fight", text: "Someone in the crowd stops dancing and watches you. Most players will shoot first, which is either a problem or a great story." }
        ] },
        { type: "list", id: "secretcast", title: "Keeping it a surprise", items: [
          { id: "SR1", name: "No sign that there's more", star: true, text: "No empty wardrobe and no \"1 of 8\". Achievements stay hidden, and the store page doesn't mention it." },
          { id: "SR2", name: "But everybody gets there", star: true, text: "If you haven't met anyone by run ten, the next run has the open house. A surprise most players miss is wasted work, and it would send people to a wiki." },
          { id: "SR3", name: "The covered mirror", star: true, text: "It stands in the workshop from the first day, under a cloth. After the first meeting you pull the cloth off, and that's where you change clothes." },
          { id: "SR4", name: "A favour first", star: true, text: "Before giving you the costume they ask for something small, and it teaches how it plays. The butcher wants a room cleared without a shot. The dancer wants you to reach the street before the song ends." },
          { id: "SR5", name: "A new chapter in the book", star: true, text: "Once you've met one person, the book opens a page for the others, each with a verse. From then on you're searching, not guessing." },
          { id: "SR6", name: "They move in", star: true, text: "Everyone you meet stays in the workshop, talks to the others and comments on what you wore. It fills up like the Hades house does." }
        ] }
      ]
    },

    {
      id: "look", nav: "Look", title: "Low poly, but modern",
      intro: "Few triangles, big flat colours and good light. The old-tape look doesn't have to go: the picture can be sharp and clean while your candle is full, and turn into crunchy late 90s tape as it burns down. Then retro is a warning, not a filter.",
      blocks: [
        { type: "choice", id: "AD", title: "The same street, four ways", draw: "look", options: [
          { id: "AD1", name: "Painted papier-mâché", star: true, text: "Flat facets, matte paint, coloured fog and warm bulbs. The easiest to read at speed, and cheap to draw because it hardly needs textures. Near: Ashen, Neon White." },
          { id: "AD2", name: "Woodcut", text: "Black ink, paper and one red, as if carved. The most original, but tiring for 20 minutes at high speed. Near: J. Borges's prints, Return of the Obra Dinn, MadWorld." },
          { id: "AD3", name: "Stage lights", text: "A black world with pools of colour. Very dramatic, but enemies can hide outside the light. Near: Kentucky Route Zero, Ape Out." },
          { id: "AD4", name: "Full retro", text: "What we had: low resolution, dithering, noisy textures. Good, but many shooters look like this now. Near: Dusk, Ultrakill." }
        ] },
        { type: "list", id: "lookrules", title: "Rules for the look", items: [
          { id: "LR1", name: "Clean when you're winning", star: true, text: "Sharp picture with a full candle. Low resolution, dithering and tape damage arrive as it runs down. This keeps the look we agreed, as a mechanic." },
          { id: "LR2", name: "One mask per enemy type", star: true, text: "Each type has its own mask shape and main colour, so you know what's coming from its outline alone." },
          { id: "LR3", name: "Candle yellow means help", star: true, text: "Only things that are good for you glow yellow: doors, pickups, enemies about to drop something." },
          { id: "LR4", name: "Woodcut for everything flat", star: true, text: "The second look isn't lost: the book, menus, map and loading screens are cordel prints." },
          { id: "LR5", name: "Your weapon gets the detail", star: true, text: "It's on screen all run and every part shows on it, so it gets far more triangles than an enemy." },
          { id: "LR6", name: "Blood in flat shapes", star: true, text: "Big solid patches that stay, like spilled paint. Easy to see, cheap, and still very bloody." },
          { id: "LR7", name: "Puppet animation", text: "Enemies move in steps, about 12 poses a second, while you move smoothly. Creepy and cheap, but it may make attacks harder to read." }
        ] },
        { type: "table", id: "refs", title: "What to look at", cols: ["Reference", "What to take from it"], rows: [
          ["Papangu masks from Bezerros", "Proportions, huge noses, colour pairs. Photos of the Sunday parade are the best moodboard there is."],
          ["J. Borges, woodcut artist from Bezerros", "How to draw a crowd with two colours, for menus and the book."],
          ["Ashen", "Characters without faces that still have personality. Low poly with soft modern light."],
          ["Superhot", "How few colours a shooter needs to be readable."],
          ["Neon White", "Clean, bright levels that show you the route at full speed."],
          ["Kentucky Route Zero", "Flat shapes made beautiful by theatre lighting."],
          ["Mullet Madjack", "Brazilian, and a shooter with a tape look and a kill timer. Study it closely, and don't end up too near it."],
          ["Devil Daggers", "Enemies you can identify by outline and sound alone."]
        ] }
      ]
    },

    {
      id: "book", nav: "The book", title: "No wiki needed",
      intro: "One test for every feature: could someone find everything with the internet unplugged? The recipe book grows into a cordel, the printed booklet sold hanging from a string. You carry it from minute one, and it writes itself as you play.",
      blocks: [
        { type: "table", id: "tells", title: "How much the game tells you", cols: ["What", "Before you find it", "After"], rows: [
          ["Normal items, perks, gear", "Name and where it can be found", "Exact numbers, always"],
          ["Parts and magazines", "Outline and where it can be found", "Exact effect, and every reaction you've seen with it"],
          ["Mutations", "The recipe with blank spaces", "Each space fills in when you hold that part once"],
          ["Secret parts", "Outline and a clear hint", "How you earned it"],
          ["Enemies and bosses", "Nothing", "What killed you and what works against it"],
          ["Relics", "A verse", "The story behind it"]
        ] },
        { type: "list", id: "discover", title: "How it works", items: [
          { id: "DS1", name: "The book is yours from the start", star: true, text: "This changes something we agreed. The book as a whole stops being an unlock, and only its mutation chapter opens later." },
          { id: "DS2", name: "Ask about anything", star: true, text: "One button on any item, door or enemy shows what it does, and how it would change what you're holding." },
          { id: "DS3", name: "Blanks you can see", star: true, text: "Pages have empty spaces with an outline, so you always know something is missing and roughly where to look." },
          { id: "DS4", name: "Pin a page", star: true, text: "Pin a recipe or verse and the run marks anything it needs, on doors too." },
          { id: "DS5", name: "Reactions get written down", star: true, text: "When two of your things work together for the first time, the drums hit and the book notes it with real numbers." },
          { id: "DS6", name: "Test it in the workshop", star: true, text: "Any item you've found can be tried in the hub on dummies." },
          { id: "DS7", name: "A death page", star: true, text: "After dying, the book adds one useful line about whatever got you." },
          { id: "DS8", name: "The drums know", text: "Near a relic, one drum plays off beat. No icon, no message." },
          { id: "DS9", name: "A few rare items speak in verse too", text: "The build-changing items get a verse like relics do. Only until you find them once." }
        ] },
        { type: "list", id: "verses", title: "Relic verses", intro: "Three examples, with the answer beside them so you can judge if the hint is fair.", layout: "table", cols: ["What the player reads", "What it means"], items: [
          { id: "RV1", name: "The Unwashed Bowl", star: true, f: ["\"Three windows offered me their bread, and I was hungry, and I lied. The fourth had nothing on the sill. I knocked. It opened from inside.\"", "Refuse three kitchen windows in one run, then knock on one with no light."] },
          { id: "RV2", name: "The Dumb Bell", star: true, f: ["\"There hangs a bell that never rang, above the tallest dancer's head. Don't strike it with your hands, my friend. Come down, and strike the man instead.\"", "Find the silent bell and slam a Stilt walker underneath it."] },
          { id: "RV3", name: "The Spare Face", star: true, f: ["\"One in the crowd forgot his mask. He'll wave. Don't run, and spare the gun. Walk him to where the street goes dark, and take the face he has. Just one.\"", "An unmasked dancer won't attack. Lead him to an exit without hurting him."] }
        ] },
        { type: "choice", id: "HN", title: "What if someone never solves a verse?", options: [
          { id: "HN1", name: "It gets clearer as you get close", star: true, text: "Each time you do one step right, the matching line is underlined in red. Nobody is stuck forever, and nobody is told the answer." },
          { id: "HN2", name: "A second verse for sale", text: "The workshop sells a plainer one for a lot of money." },
          { id: "HN3", name: "Nothing", text: "It stays a mystery. The most magical, but it's what sends people to a wiki." }
        ] }
      ]
    },

    {
      id: "controls", nav: "Controls", title: "One button for gear, or none",
      intro: "Seven of the ten gear pieces need no new button: they change what jump and slide do. Only Hook, Dash and Ghost step use the Gear button. So on a controller the whole game fits without taking your thumbs off the sticks.",
      blocks: [
        { type: "table", id: "keys", title: "Default buttons", intro: "Controller names are Xbox ones.", cols: ["Action", "Keyboard and mouse", "Controller"], rows: [
          ["Move, look", "WASD, mouse", "Sticks"],
          ["Attack", "Left click", "RT"],
          ["Second attack", "Right click", "LT"],
          ["Jump", "Space", "RB, and A too"],
          ["Slide on the ground, slam in the air", "Left Ctrl", "LB"],
          ["Gear", "Left Shift", "L3, and B too"],
          ["Second gear, only with Two Gears", "Q", "B, which stops being a copy of L3"],
          ["Reload", "R", "X"],
          ["Take, knock", "E", "X when you're next to it"],
          ["Ask what this is", "F", "Y"],
          ["The book", "Tab", "View"],
          ["Choose a level-up", "1, 2, 3", "D-pad left, up, right"]
        ] },
        { type: "table", id: "gearkeys", title: "What each gear piece adds", cols: ["Gear", "New button?", "How you use it"], rows: [
          ["Hook", "Gear", "Hold to pull, let go to keep the speed. On a controller it accepts a slightly wider aim."],
          ["Dash", "Gear", "Tap. It goes where you're moving, or forward."],
          ["Ghost step", "Gear", "Tap to go through enemies. During a slide it lasts longer."],
          ["Double jump", "None", "Jump in the air."],
          ["Wall claws", "None", "Jump into a wall to kick off it. Keep holding Jump to hang for a second."],
          ["Kite", "None", "Hold Jump while falling. Slide closes it into a slam."],
          ["Pogo", "None", "Hold Jump as you land and you keep bouncing."],
          ["Skates", "None", "Always on. Hold Slide to dig in and turn hard."],
          ["Stilts", "None", "You can't slide, so Slide on the ground becomes a stomp."],
          ["Crowd surf", "None", "Land on enemies still holding Slide and they carry you. Jump to get off."]
        ] },
        { type: "choice", id: "PL", title: "Controller layout", options: [
          { id: "PL1", name: "Triggers hurt, bumpers move", star: true, text: "The table above. You aim, jump and slide at the same time, and slide and jump sit on different hands because you use them together." },
          { id: "PL2", name: "Classic", text: "A jumps, B slides, bumpers do gear and second attack. Familiar, but you stop aiming every time you jump. Good as an alternative preset." },
          { id: "PL3", name: "Gear first", text: "Gear on RB, jump only on A. For people who live on Dash and Hook." }
        ] },
        { type: "list", id: "padhelp", title: "Making a controller feel good", items: [
          { id: "CT1", name: "Shared inputs never clash", star: true, text: "If two pieces want the same input, such as Pogo and Kite, the second one moves to the Gear button." },
          { id: "CT2", name: "A finger can leave for a moment", star: true, text: "Attack and slide stay held for about 0.15 s after you let go, so one finger can go from RT to RB and back without breaking anything." },
          { id: "CT3", name: "Aim that slows, never snaps", star: true, text: "The camera slows a little when it passes an enemy. Three of the first four weapons are melee, so aiming matters less than usual." },
          { id: "CT4", name: "You feel perfect landings", star: true, text: "A short, sharp rumble on a perfect landing and none on a bad one. It teaches the timing through your hands." },
          { id: "CT5", name: "Same timing for everyone", star: true, text: "Landing windows are equal on both, so time trials stay fair. Only aiming gets help." },
          { id: "CT6", name: "Back buttons and gyro", star: true, text: "Through Steam's own controller settings, so it costs us little." },
          { id: "CT7", name: "Everything can be changed", star: true, text: "Every button, plus hold or toggle for slide." }
        ] }
      ]
    },

    {
      id: "world", nav: "World", title: "The last parade, on tape",
      intro: "In 1899 a city made a deal: while the drums play, nobody dies. Then it banned papangus, so nobody could bring Ash Wednesday. In 1989 somebody filmed the parade, still going. The tape is all that's left of the place, and whoever watches it wakes up inside.",
      blocks: [
        { type: "table", id: "bible", title: "How the two worlds become one", cols: ["In the game", "What it is in the story"], rows: [
          ["The hub", "A costume workshop under the avenue. It's the only place the camera never pointed at."],
          ["Your small clock", "A candle lit by the last person who died properly. A kill sets a dancer free, and their flame joins yours."],
          ["The picture rotting", "The candle is what keeps the tape readable. When it's low, the recording starts to lose you."],
          ["The 20 minutes", "The length of the recording. The King's float gets closer the whole time."],
          ["Exits", "Side streets where the picture is clean."],
          ["Dying", "The tape rewinds to the start. What you left in the workshop stays."],
          ["Winning", "The King dies and the sun comes up. Then the tape keeps recording: that's endless."],
          ["The crowd", "People who should have died ninety years ago. Most of them ask you to hurry."]
        ] },
        { type: "choice", id: "WY", title: "Who are you?", options: [
          { id: "WY4", name: "The papangu", star: true, text: "Ash Wednesday's man, come to end the party. The player never sees who is under the mask, and neither do you. The next answer can still be the secret underneath." },
          { id: "WY1", name: "The one who filmed it", text: "You don't remember going there, but it's your voice behind the camera. Every run you find more of what you did that night." },
          { id: "WY2", name: "A dancer whose mask fell off", text: "You were in the crowd for ninety years. Now you have a face again, and everyone notices." },
          { id: "WY3", name: "The tailor's child", text: "Your family sewed the costumes, and knew what they were for." }
        ] },
        { type: "choice", id: "ZH", title: "What comes when the candle goes out?", q: "You chose something you can't kill. It leaves once your candle is half full again.", options: [
          { id: "ZH4", name: "The Neighbour", star: true, text: "The only bare face in the game. They walk slowly towards you, through anything, saying they know who you are. If they reach you, the mask comes off. Papangus lose when they're recognised, so you do too." },
          { id: "ZH1", name: "The Cameraman", text: "He walks slowly through walls, filming. Wherever he points, the picture falls apart. If you filmed the tape, he is you, from the first time." },
          { id: "ZH2", name: "The hands", text: "Hands come up through the street and grab anyone on the ground. To survive, stay in the air and keep killing. The purest movement test of the three." },
          { id: "ZH3", name: "The Drum Major", text: "He marches in and every enemy near him moves in time, twice as fast." }
        ] },
        { type: "list", id: "maps", title: "Later maps, from your maybes", items: [
          { id: "LM1", name: "The meat market", star: true, text: "Farewell to Meat as a district of the same city. Butchers as priests, ribs as walls." },
          { id: "LM2", name: "The string theatre", star: true, text: "Where the parade's puppets are made. Very vertical, with catwalks and strings to swing on." },
          { id: "LM3", name: "The fairground", star: true, text: "The open map for Open fair mode, with rides as landmarks." },
          { id: "LM4", name: "The TV station", text: "Where someone tried to cut the tape. Rooms repeat with small differences." }
        ] }
      ]
    },

    {
      id: "candle", nav: "Candle", title: "Two clocks, no numbers",
      intro: "Your note was right: two timers are too much to track. So neither is a number any more. The small one is a candle that drains and fills. The big one is the King's float, small on the horizon at first and huge by the end.",
      blocks: [
        { type: "hud", id: "hud", title: "Drag both and watch the screen" },
        { type: "choice", id: "CB", title: "How do you see the small clock?", q: "The same moment, four ways. They follow the sliders above.", visual: "hud", options: [
          { id: "CB1", name: "A candle on your weapon", star: true, text: "It melts as you wait and grows as you kill. It's where you're already looking, so it needs no bar at all." },
          { id: "CB2", name: "A burning fuse", text: "A bar along the bottom of the screen. The clearest, and the most like a normal game." },
          { id: "CB3", name: "One bar for everything", text: "The candle is your health. Waiting and getting hit drain the same bar. The simplest, but one bad moment costs you twice." },
          { id: "CB4", name: "Only the picture", text: "Nothing on screen. The tape rotting is the only warning. Beautiful, and probably unfair." }
        ] }
      ]
    },

    {
      id: "levels", nav: "Level-ups", title: "Pick one of three",
      intro: "Try it below. Level-ups give the steady, simple upgrades, and doors give the big strange ones. That keeps doors exciting even with a choice on screen every minute.",
      blocks: [
        { type: "levelup", id: "levelup", title: "A run of level-ups" },
        { type: "choice", id: "LU", title: "What happens to the fight while you choose?", options: [
          { id: "LU1", name: "The tape pauses", star: true, text: "Everything freezes, candle included, with a PAUSE on the screen. About 25 choices per run, so around two minutes of pausing in total." },
          { id: "LU2", name: "Slow motion", text: "The world drops to 10% speed. You choose with 1, 2 or 3 while still falling through the air." },
          { id: "LU3", name: "Open it when you want", text: "Levels wait in a corner until you press a key. No interruptions, but easy to forget." }
        ] },
        { type: "choice", id: "LK", title: "Should there be a luck stat?", options: [
          { id: "LK1", name: "Yes, one stat for everything", star: true, text: "Luck raises the chance of rare and legendary items in level-ups, doors and stalls. Easy to understand, and it makes a luck build possible." },
          { id: "LK2", name: "Yes, but only for level-ups", text: "Doors stay predictable. Less risk of breaking the balance." },
          { id: "LK3", name: "No, only protection", text: "No stat. The game just makes sure you don't go too long without something rare." }
        ] },
        { type: "list", id: "lucksrc", title: "Where luck comes from", items: [
          { id: "LS1", name: "Level-ups", star: true, text: "Luck is one of the normal upgrades. Taking it means giving up power now." },
          { id: "LS2", name: "Bad streak protection", star: true, text: "Each level-up with nothing rare adds 4 luck until the next rare one. Always on, for everyone." },
          { id: "LS3", name: "A lucky perk", star: true, text: "1 point: start with 20 luck." },
          { id: "LS4", name: "Borrowed luck", star: true, text: "From a cursed door: +60 luck until the next boss, then -30 for the rest of the run." },
          { id: "LS5", name: "The Gambler mask", text: "One of its rare upgrades turns every 10% critical chance into 5 luck." },
          { id: "LS6", name: "Black cats", text: "One hides in each act. Find it without shooting it." }
        ] },
        { type: "list", id: "tuning", title: "The normal upgrades", intro: "Following your rule that rarer means stranger, legendary versions add something new.", layout: "table", cols: ["Common", "Rare", "Legendary"], items: [
          { id: "TN1", name: "Damage", f: ["+8%", "+14%", "+20%, and the first hit on each enemy counts twice"] },
          { id: "TN2", name: "Attack speed", f: ["+6%", "+11%", "+16%, doubled for 2 s after a perfect landing"] },
          { id: "TN3", name: "Handling", f: ["+8% reload and recovery", "+15%", "+25%, and sliding reloads instantly"] },
          { id: "TN4", name: "Critical chance", f: ["+4%", "+7%", "+10%, and critical kills splash damage around them"] },
          { id: "TN5", name: "Critical damage", f: ["+12%", "+22%", "+35%, and after a critical kill the next hit is critical too"] },
          { id: "TN6", name: "Reach", f: ["+8% range", "+15%", "+22%, and hits at full range pull enemies in"] },
          { id: "TN7", name: "Capacity", f: ["+10% ammo or combo length", "+18%", "+30%, and one hit in ten is free"] },
          { id: "TN8", name: "Shove", f: ["+12% knockback", "+20%", "+30%, and shoved enemies hurt whoever they hit"] },
          { id: "TN9", name: "Slam", f: ["+10% slam damage", "+18%", "+30%, and a second slam follows"] },
          { id: "TN10", name: "Speed", f: ["+2% base speed", "+4%", "+6%, and kills lift the speed cap for 3 s"] },
          { id: "TN11", name: "Health", f: ["+6 max health", "+12", "+20, and healing past your maximum becomes a shield"] },
          { id: "TN12", name: "Wax", f: ["+5% candle per kill", "+9%", "+14%, and the candle holds a quarter more"] },
          { id: "TN13", name: "Potency", f: ["+8% fire, lightning, rot and so on", "+15%", "+25%, and effects last twice as long"] },
          { id: "TN14", name: "Area", f: ["+6% size of everything that explodes", "+11%", "+18%, and explosions pull before they push"] },
          { id: "TN15", name: "Luck", f: ["+5 luck", "+9", "+15, and the next level-up offers five choices"] }
        ] }
      ]
    },

    {
      id: "weapons", nav: "Weapons", title: "Three parts, much stranger",
      intro: "Every weapon now has its own number of places, and each place its own number of parts. Movement parts clash on some weapons and stack on others.",
      blocks: [
        { type: "table", id: "places", title: "Where parts fit", cols: ["Weapon", "Places", "What makes it different"], rows: [
          ["Shotgun", "Muzzle 3, Barrel 4, Trigger 2, Stock 3, Underside 3", "Kickback and Reverse Choke still exclude each other, but Ejector Seat and Skid Plate go with either."],
          ["Katana", "Blade 4, Hilt 5, Sheath 3, Charm 3", "Charm holds two parts at once. All four movement parts sit in different places, so you can combine three."],
          ["Gauntlets", "Fists 10, Arms 5", "Left and right fist each hold a part, so your hands do different things."],
          ["War hammer", "Head 6, Handle 6, Pommel 3", "Few places, big effects. Its movement is mostly in the handle, so you choose one kind."]
        ] },
        { type: "choice", id: "ST", title: "What happens to a part that doesn't fit?", options: [
          { id: "ST1", name: "Everyone has a sack", star: true, text: "You can carry 3 spare parts. Swap them at a workbench door and in the calm after each boss. Mistakes can be undone, and you can start saving for a mutation early." },
          { id: "ST2", name: "The sack is a perk", text: "Costs 1 point. Without it, a part that doesn't fit replaces the old one or is left behind." },
          { id: "ST3", name: "Keep everything, swap anywhere", text: "No limit. The most freedom, and the most time in menus." }
        ] },
        { type: "list", id: "newparts", title: "New parts", intro: "Five more for each weapon, with extra attention to movement.", layout: "table", cols: ["Fits", "What it does"], items: [
          { id: "SG11", name: "Hair Trigger", tag: "Shotgun", tier: "Common", f: ["Trigger", "Every shot in a row comes out faster than the last."] },
          { id: "SG12", name: "Brass Horn", tag: "Shotgun", tier: "Rare", f: ["Muzzle", "Each shot is also a blast of sound that shoves everyone and sends shots back."] },
          { id: "SG13", name: "Nail Bag", tag: "Shotgun", tier: "Common", f: ["Barrel", "Pellets stay inside enemies. Slam and they all burst."] },
          { id: "SG14", name: "Ejector Seat", tag: "Shotgun, movement", tier: "Rare", f: ["Stock", "Reloading in the air throws you upward."] },
          { id: "SG15", name: "Skid Plate", tag: "Shotgun, movement", tier: "Common", f: ["Underside", "Firing during a slide keeps it going."] },
          { id: "KT11", name: "Long Step", tag: "Katana, movement", tier: "Common", f: ["Sheath", "Go a second without cutting and you get a burst of speed."] },
          { id: "KT12", name: "Pendulum", tag: "Katana, movement", tier: "Rare", f: ["Hilt", "Cuts in the air swing you around the target and keep your height."] },
          { id: "KT13", name: "Red Thread", tag: "Katana", tier: "Rare", f: ["Charm", "Enemies you cut are sewn together. Hurt one and the rest feel half."] },
          { id: "KT14", name: "Wind Cutter", tag: "Katana, movement", tier: "Common", f: ["Charm", "Cutting while you fall slows the fall."] },
          { id: "KT15", name: "Paper Charm", tag: "Katana", tier: "Rare", f: ["Charm", "Once per act, a hit that would kill you is cut in half."] },
          { id: "GT11", name: "Slingshot", tag: "Gauntlets, movement", tier: "Common", f: ["Arms", "Punch a wall and you're thrown off it."] },
          { id: "GT12", name: "Handstand", tag: "Gauntlets, movement", tier: "Rare", f: ["Fists", "You land slams on your hands, and can jump again at once, higher."] },
          { id: "GT13", name: "One-Two", tag: "Gauntlets", tier: "Common", f: ["Fists", "Alternating left and right makes you faster until you break the rhythm."] },
          { id: "GT14", name: "Tug of War", tag: "Gauntlets", tier: "Rare", f: ["Arms", "Punching two enemies chains them. They slam together a moment later."] },
          { id: "GT15", name: "Borrowed Face", tag: "Gauntlets", tier: "Legendary", f: ["Fists", "Punch the mask off a special enemy and use its power for 10 s."] },
          { id: "HM11", name: "Wrecking Swing", tag: "Hammer, movement", tier: "Common", f: ["Handle", "Swinging during a slide spins you onward without losing speed."] },
          { id: "HM12", name: "Hot Iron", tag: "Hammer", tier: "Rare", f: ["Head", "The longer you fall, the hotter it gets. It lands as an explosion."] },
          { id: "HM13", name: "Gravedirt", tag: "Hammer", tier: "Common", f: ["Pommel", "Slams throw up a wall of earth. It blocks shots, and you can jump off it."] },
          { id: "HM14", name: "Weather Vane", tag: "Hammer, movement", tier: "Rare", f: ["Pommel", "In the air, the hammer pulls you towards the biggest crowd."] },
          { id: "HM15", name: "Hollow Head", tag: "Hammer", tier: "Rare", f: ["Head", "Swallows a weak enemy, then spits it out with the next swing."] }
        ] },
        { type: "list", id: "secret", title: "Secret parts", intro: "They fit in any place. The game shows only a silhouette and a hint until you've earned them.", layout: "table", cols: ["What it does", "How you earn it"], items: [
          { id: "SG16", name: "Thirteenth Shell", tag: "Shotgun", tier: "Secret", f: ["Every 13th shot is fired by someone else, from behind whatever you're aiming at.", "Finish off the King with a melee bash."] },
          { id: "SG17", name: "Second Mouth", tag: "Shotgun", tier: "Secret", f: ["The gun eats what's on the floor and picks its own load each reload, always one you don't own.", "Feed 1,000 bodies to the Meat Grinder."] },
          { id: "KT16", name: "Same Face", tag: "Katana", tier: "Secret", f: ["A cut on one enemy lands on every enemy of the same type in the room, much weaker.", "Kill 100 Revellers in one run without a single critical."] },
          { id: "KT17", name: "Nameless", tag: "Katana", tier: "Secret", f: ["The blade disappears. Everyone you pass falls apart when you stop moving.", "Win with no parts on the katana."] },
          { id: "GT16", name: "Heavy Heart", tag: "Gauntlets", tier: "Secret", f: ["Your fists beat like a heart and hit everything near you. The lower the candle, the faster they beat.", "Survive a full minute with your candle out."] },
          { id: "GT17", name: "Applause from Below", tag: "Gauntlets", tier: "Secret", f: ["Hands rise wherever you've slammed and hold the crowd still.", "Kill 50 enemies without touching the ground."] },
          { id: "HM16", name: "The Drum", tag: "Hammer", tier: "Secret", f: ["Hitting the floor throws every enemy into the air, where they take triple damage.", "Beat the Judges without being hit."] },
          { id: "HM17", name: "Gallows", tag: "Hammer", tier: "Secret", f: ["The hammer hangs in the sky and falls where you look.", "Stay in the air for 60 seconds."] }
        ] },
        { type: "list", id: "pivots", title: "Pivot items", intro: "The rare, great finds you asked for. At most one appears per run, behind a double or cursed door, and it should make you rethink everything.", items: [
          { id: "PV1", name: "Third Arm", star: true, text: "A fourth part, in any place, even one that's taken." },
          { id: "PV2", name: "Black Powder", star: true, text: "Your weapon carries two loads at once." },
          { id: "PV3", name: "The Understudy", star: true, text: "A second weapon you don't choose appears on your back. It has no parts, but it uses your load." },
          { id: "PV4", name: "Cut Strings", star: true, text: "Jump as many times as you like in the air. Your candle burns 50% faster." },
          { id: "PV5", name: "Crown of Teeth", text: "Your damage grows with the money you carry, and exits no longer open for you." },
          { id: "PV6", name: "Stage Fright", text: "Special enemies become normal ones, and every tenth normal one becomes special." },
          { id: "PV7", name: "Rewound", text: "The last three doors open again, all at once." }
        ] },
        { type: "list", id: "glass", title: "Glass, without the breaking", items: [
          { id: "MS15", name: "Thin Skin", tier: "Rare", star: true, text: "Blades. Double damage, and you take 50% more from every hit." },
          { id: "MS16", name: "Bare Chest", tier: "Rare", text: "Blades. Damage rises the longer you go without being hit, up to triple. One hit resets it." }
        ] },
        { type: "list", id: "mutations", title: "Mutations at full strength", intro: "The bar I used: a mutated weapon clears a normal act 3 room in about 15 seconds. You paid 3 points, found the recipe and survived to act 3, so it should feel like winning.", items: [
          { id: "MZ0", name: "The recipe parts are absorbed", star: true, text: "Mutating frees the places those parts used, so you can fill them again. This applies to every mutation." },
          { id: "MZ1", name: "Event Horizon", tag: "Reverse Choke + Magnet", text: "One shell. Everything in the arena is dragged to one point and crushed. Bosses are held for 3 s." },
          { id: "MZ2", name: "Brood Mother", tag: "Meat Grinder + Rot", text: "No more ammo. The gun eats bodies and lays up to 40 crawling shells that hunt, burst and lay more." },
          { id: "MZ3", name: "Constellation", tag: "Falling Star + Twin", text: "Unlimited dashes in the air. Every kill leaves a star, and landing cuts along every line between them, across the whole arena." },
          { id: "MZ4", name: "Tax Collector", tag: "Headsman + Thin Skin", text: "Up to 30 severed heads orbit you, cutting and blocking shots. Let them all go at once and they come back." },
          { id: "MZ5", name: "Puppeteer", tag: "Winch + Too Many Hands", text: "Your punches put enemies on strings, up to 20. They fight for you, and you can swing them all at once." },
          { id: "MZ6", name: "Applause", tag: "Clap + Open Hand", text: "Two hands the size of houses follow yours. One clap kills every normal enemy between them." },
          { id: "MZ7", name: "Cathedral", tag: "Church Bell + Anvil", text: "The hammer grows with every kill while you're in the air. When you land, it rings, and the ring reaches the whole arena." },
          { id: "MZ8", name: "Sinkhole", tag: "Aftershock + Meteor", text: "Slams remove the floor for good. The crowd falls, you bounce off the edges, and the hole keeps growing." }
        ] }
      ]
    },

    {
      id: "masks", nav: "Masks", title: "Masks, and the line",
      intro: "Two things you asked for: a version of Graduation that belongs to meta-progression, and a clear line between what must be brought and what can be found.",
      blocks: [
        { type: "table", id: "slots", title: "What mask slots cost now", intro: "Everyone starts with one, so the bulk price begins from there.", cols: ["Slots in total", "Points"], rows: [["1", "Free"], ["2", "1"], ["4", "2"], ["6", "4"], ["9, with Walking Shelf", "5, and one part slot. It was two, back when weapons had five"]] },
        { type: "choice", id: "MD", title: "What does a mask door offer?", options: [
          { id: "MD1", name: "It reads your belt", star: true, text: "With an empty slot, three choices: two masks and one rare upgrade for a mask you wear. With no empty slot, three upgrades. The door is never wasted." },
          { id: "MD2", name: "You choose at the door", text: "It asks first: new mask, or upgrade?" },
          { id: "MD3", name: "Two kinds of door", text: "One for masks, one for upgrades. Clearer, but more doors that don't help you." }
        ] },
        { type: "choice", id: "GR", title: "Graduation, moved to between runs", q: "Bring a mask to level 8 with both rare upgrades, and leave alive. Then what?", options: [
          { id: "GR1", name: "It hangs on the wall and changes", star: true, text: "The mask gets a second face: a different base effect you can choose from then on. Every mask becomes two, and you unlock the variety by mastering each one." },
          { id: "GR2", name: "It becomes a small perk", text: "You can bring its level 1 effect as a 1-point perk without using a mask slot." },
          { id: "GR3", name: "It teaches the others", text: "Every three finished masks, new masks start one level higher." }
        ] },
        { type: "table", id: "line", title: "The line", intro: "If it changes the rules of the run, you must bring it. If it makes you stronger, you can find it. If it would turn your build upside down, you can only find it.", cols: ["Only in the loadout", "Both", "Only in the run"], rows: [
          ["Your weapon", "Common and rare parts", "Legendary parts"],
          ["Your movement gear", "Shapes and loads", "Cursed items"],
          ["The Catalyst for mutations", "Masks", "Pivot items"],
          ["Wildcards, bans and packs", "Mask slots, through curses and binding", "Rare mask upgrades"],
          ["Perks", "Luck", "Recipe pages and relics"]
        ] },
        { type: "choice", id: "LN", title: "Is the line in the right place?", options: [
          { id: "LN1", name: "Yes", star: true, text: "The loadout sets the rules, and the run brings the power and the surprises." },
          { id: "LN2", name: "Let more be found", text: "Perks and a second piece of gear could also appear in runs, rarely." },
          { id: "LN3", name: "Lock more away", text: "Some rare parts and masks only appear if you brought their pack." }
        ] }
      ]
    },

    {
      id: "names", nav: "Names", title: "New names for everything",
      intro: "Each word has three candidates: one from the costume workshop, one from the body and one from the tape. You can mix them, or type your own. The text below rewrites itself with your choices.",
      blocks: [
        { type: "names", id: "terms", title: "Words of the game", sample: true, free: true, heads: ["Workshop", "Body", "Tape"], rows: [
          ["WD1", "Magazine load", ["Powder", "Blood", "Footage"], 0, "Gunpowder and face powder. Works on blades too: you dust them."],
          ["WD2", "Magazine shape", ["Rig", "Gut", "Reel"], 0],
          ["WD3", "Weapon part", ["Prop", "Bone", "Splice"], 1, "My mix: bones inside, powder on top."],
          ["WD4", "Tome", ["Mask", "Face", "Role"], 0, "Already yours."],
          ["WD5", "Rare mask upgrade", ["Stitch", "Scar", "Line"], 1],
          ["WD6", "Movement gear", ["Footwork", "Legs", "Jump cut"], 0],
          ["WD7", "Perk", ["Ribbon", "Nerve", "Note"], 0, "Like the wish ribbons people tie around their wrists."],
          ["WD8", "Wildcard", ["Fool", "Tumour", "Outtake"], 0],
          ["WD9", "Loadout", ["Costume", "Body", "Casting"], 0],
          ["WD10", "Loadout point", ["Pin", "Rib", "Frame"], 0, "Ten pins hold the costume together."],
          ["WD11", "Upgrade pack", ["Trunk", "Organ", "Cassette"], 0],
          ["WD12", "Money", ["Sequins", "Gold teeth", "Clean footage"], 1],
          ["WD13", "Luck", ["Favour", "Gut feeling", "Glitch"], 0],
          ["WD14", "Candle, the small clock", ["Wick", "Pulse", "Tracking"], 0],
          ["WD15", "Catalyst", ["Ash", "Heart", "Master copy"], 0, "From Ash Wednesday."],
          ["WD16", "Mutation", ["Unmasking", "Rebirth", "Director's cut"], 0],
          ["WD17", "Workbench", ["The Seamstress", "The Surgeon", "The Editor"], 0],
          ["WD18", "Vault door", ["The Jeweller", "The Dentist", "The Archive"], 1, "Because the money is teeth."],
          ["WD19", "Relic", ["Keepsake", "Remains", "Lost reel"], 0],
          ["WD20", "Rarities", ["Worn, Fine, Royal, Haunted", "Raw, Rare, Prime, Rotten", "Copy, Broadcast, Master, Corrupted"], 0]
        ] },
        { type: "names", id: "itemnames", title: "Items", heads: ["New name", "Old name"], rows: [
          ["NA1", "Mask", ["The Buzzard", "Falcon"], 0], ["NA2", "Mask", ["The Eel", "Snake"], 0], ["NA3", "Mask", ["The Fallen", "Comet"], 0], ["NA4", "Mask", ["The Toothless", "Miser"], 0], ["NA5", "Mask", ["The Cheat", "Gambler"], 0], ["NA6", "Mask", ["The Porcelain Bride", "Glass Heart"], 0], ["NA7", "Mask", ["The Butcher", "Butcher"], 0], ["NA8", "Mask", ["The Beggar", "Empty Hand"], 0], ["NA9", "Mask", ["The Runaway", "Tailwind"], 0],
          ["NA10", "Movement", ["Meat Hook", "Hook"], 0], ["NA11", "Movement", ["False Step", "Dash"], 0], ["NA12", "Movement", ["Dead Man's Leap", "Double jump"], 0], ["NA13", "Movement", ["Greased Soles", "Skates"], 0], ["NA14", "Movement", ["Cat Nails", "Wall claws"], 0], ["NA15", "Movement", ["Thin Blood", "Ghost step"], 0], ["NA16", "Movement", ["Coffin Springs", "Pogo"], 0], ["NA17", "Movement", ["Flayed Kite", "Kite"], 0], ["NA18", "Movement", ["Bone Stilts", "Stilts"], 0], ["NA19", "Movement", ["Pallbearers", "Crowd surf"], 0],
          ["NA20", "Load", ["Cinder", "Ember"], 0], ["NA21", "Load", ["Live Wire", "Spark"], 0], ["NA22", "Load", ["Lodestone", "Magnet"], 0], ["NA23", "Load", ["Thunder", "Quake"], 0], ["NA24", "Load", ["Knell", "Bell"], 0], ["NA25", "Load", ["Evil Eye", "Tracer"], 0],
          ["NA26", "Shape", ["Stump", "Stub"], 0], ["NA27", "Shape", ["Garland", "Belt"], 0], ["NA28", "Shape", ["Trumpet", "Tube"], 0], ["NA29", "Shape", ["Crescendo", "Ramp"], 0], ["NA30", "Shape", ["Streamer", "Helix"], 0], ["NA31", "Shape", ["Dead Weight", "Lead"], 0], ["NA32", "Shape", ["Bandages", "Wraps"], 0], ["NA33", "Shape", ["Two-Faced", "Twin Head"], 0],
          ["NA34", "Perk", ["Not Yet", "Second Wind"], 0], ["NA35", "Perk", ["Soft Knees", "Soft Landing"], 0], ["NA36", "Perk", ["Magpie", "Collector"], 0], ["NA37", "Perk", ["Take a Bow", "Showoff"], 0], ["NA38", "Perk", ["First in Line", "Early Bird"], 0], ["NA39", "Perk", ["Swallowed Teeth", "Insurance"], 0], ["NA40", "Perk", ["Empty Pockets", "Light Bag"], 0]
        ] }
      ]
    },

    {
      id: "build", nav: "Build it", title: "Ready to try it for real",
      intro: "Most of the big questions are answered. What we can't answer on paper is whether moving feels good, so I think the next step is a grey room you can run around in.",
      blocks: [
        { type: "table", id: "scope", title: "The first prototype, and what stays out", cols: ["", "Grey room", "Clock test", "First full run"], rows: [
          ["Movement", "Slide, jump, slam, slopes", "Plus Dash", "Plus three more"], ["Weapons", "Shotgun, no parts", "Shotgun and katana, 3 parts each", "All four, about 8 parts each"],
          ["Enemies", "Dummies to bounce on", "Reveller, Sprinter, Spitter", "All eight, plus two special types"], ["Systems", "None", "Candle and level-ups", "Doors, masks, one boss, one exit"], ["Look", "Grey, with the retro filter", "Same", "First pass of the avenue"], ["The question", "Is moving fun by itself?", "Do you want one more go?", "Do two runs feel different?"]
        ] },
        { type: "choice", id: "NX", title: "What next?", options: [
          { id: "NX1", name: "Build the grey room", star: true, text: "I start on the movement prototype, and we tune it together by playing." },
          { id: "NX2", name: "One more design round", text: "We finish the open questions first." },
          { id: "NX3", name: "Both", text: "I build the grey room while you answer a smaller round five." }
        ] },
        { type: "choice", id: "GE", title: "Which engine?", options: [
          { id: "GE5", name: "Rust and raylib", star: true, text: "Your idea, and my new pick. You already use raylib 6 from Rust, the look needs little from an engine, and the movement has to be hand-made anyway. The price is in the table below." },
          { id: "GE1", name: "Godot", text: "The plan B. Free and open source, light, and works well on Linux, which you use. A retro look suits it, and its files are plain text, so I can work on them directly." },
          { id: "GE2", name: "Unity", text: "More ready-made assets and tutorials for shooters. Heavier, with a licence to keep an eye on." },
          { id: "GE3", name: "Unreal", text: "The best shooting tools out of the box, but heavy, and made for a very different look." },
          { id: "GE4", name: "Your own, in another language", text: "Go, for example, which you've also used with raylib. Its pauses to clean up memory are a small risk in a game about timing." }
        ] },
        { type: "table", id: "raylib", title: "What Rust and raylib leaves to us", cols: ["Piece", "How hard, and the plan"], rows: [
          ["Movement and collision", "Medium. We'd write it in any engine, because the feel is the game."],
          ["Levels", "Medium. Build them in TrenchBroom, a free editor for Quake-style maps that runs on Linux, and write a loader."],
          ["Menus", "The real cost. The loadout, book, level-ups and stalls are a lot of screens, and raylib gives almost nothing for them."],
          ["Shadows, particles, blood", "Medium. A few small shaders. Flat colours help a lot."],
          ["Animation", "Easy. raylib 6 can blend two animations, and stiff papier-mâché limbs hide the rest."],
          ["Tuning", "Easy, and do it first. Speeds and timings live in a file the game reloads while running, because Rust takes a while to rebuild."],
          ["Rumble", "Easy, but raylib's default desktop build ignores it. Its SDL version supports it."],
          ["Consoles", "Hard. There's no ready-made path. Fine if PC and Steam Deck are the goal."]
        ] },
        { type: "list", id: "targets", title: "Light enough for old computers", intro: "Goals, not measurements. The grey room is where we find out.", items: [
          { id: "TG1", name: "An old laptop is the minimum", star: true, text: "60 frames a second at 720p on built-in graphics from around 2013." },
          { id: "TG2", name: "Under 300 MB", star: true, text: "Flat colours need few textures, so most of it would be music." },
          { id: "TG3", name: "60 enemies at once", star: true, text: "About 500 triangles each. Enough for a crowd, and the crowd further away can be fake." },
          { id: "TG4", name: "Same game at any frame rate", star: true, text: "The simulation always runs 120 times a second, so a perfect landing is equally hard on a slow computer." },
          { id: "TG5", name: "Old bodies join the street", star: true, text: "Bodies and blood stay for the whole run, which could get heavy. Once a room is over they become part of the map's model." },
          { id: "TG6", name: "One real shadow light", star: true, text: "Everything else gets a simple blob underneath." },
          { id: "TG7", name: "The rules don't know about raylib", star: true, text: "Movement, items and runs live in their own Rust package with no drawing code. It's easy to test, and it could move to another engine if raylib becomes a problem." },
          { id: "TG8", name: "Automatic resolution", text: "The picture gets less sharp for a moment instead of slowing down." }
        ] }
      ]
    }
  ],

  // For the level-up demo. Weights at 0 luck.
  levelup: { odds: { Common: 75, Rare: 22, Legendary: 3 }, maskChance: 0.07, total: 25,
    masks: [["The Buzzard", "Airborne kills level it. You fall slower while attacking."], ["The Eel", "Slide kills level it. Your slides last longer."], ["The Fallen", "Slams level it. Your slams get bigger."], ["The Toothless", "Money levels it. You hit harder the more you carry."], ["The Cheat", "Critical hits level it. You get more of them."], ["The Porcelain Bride", "Fighting while hurt levels it. The lower your health, the harder you hit."], ["The Butcher", "Close kills level it. They heal you more."], ["The Beggar", "Empty reloads level it. You reload faster."], ["The Runaway", "Distance at high speed levels it. Speed becomes damage."]] }
};
if (typeof module !== "undefined") module.exports = BOARD;
