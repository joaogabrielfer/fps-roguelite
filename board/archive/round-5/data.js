// Single source for the board (index.html) and for ../IDEAS.md (run: node build.mjs).
// Round 5. Earlier rounds are in archive/. IDs are never reused between rounds.
var BOARD = {
  round: 5,
  tiers: { Common: "Worn", Rare: "Fine", Legendary: "Royal", Cursed: "Haunted", Secret: "Secret" },

  agreed: [
    ["Who you are", "The papangu. One hero, eight costumes, each with its own rules."],
    ["Finding costumes", "A house that's already open, with someone inside. The game never hints that there's more."],
    ["Wildcards", "Win with a costume and its wildcard is yours to use with any other."],
    ["Look", "Full retro low poly, one mask per enemy type, woodcut menus, puppet animation."],
    ["When the candle goes out", "The Neighbour, the only bare face in the game, walks towards you."],
    ["The candle", "Sits on your weapon. Choosing a level-up pauses everything."],
    ["Luck", "One stat for everything, with no protection against bad streaks."],
    ["The book", "Yours from minute one. It fills in as you play, and a plainer relic verse can be bought."],
    ["Spare parts", "Everyone has a sack for three."],
    ["New content", "All 19 new parts, 8 secret parts, 7 pivot items and 8 mutations. Borrowed Face is a maybe."],
    ["Controls", "Triggers attack, bumpers jump and slide. One Gear button."],
    ["Engine", "Rust and raylib, with the game's rules kept apart from the drawing."],
    ["Later maps", "Meat market, string theatre and fairground."],
    ["Still a maybe", "Frevo umbrella, careta Sprinters, frevo that follows your speed, one meal per act, asking about anything, verses for rare items, black cats."]
  ],
  dropped: ["the TV station", "bad streak protection", "Bare Chest", "seven of the names for the game"],

  // The pitch at the top. {ID} is an undecided choice: its text depends on the option picked, or on my pick until then.
  // {ID:other} uses the choice of the same name but a different wording. Costumes are left out on purpose (SR1: the store page never mentions them).
  pitch: {
    short: "You're the masked papangu, sent to end a carnival that won't stop. A fast retro FPS roguelite where every kill feeds your candle, and nobody may find out who you are.",
    paras: [
      "In 1899 a town made a deal: while the drums play, nobody dies. So carnival never ended. {LP} You're the papangu, the masked figure who once cleared the way for Ash Wednesday, and you've come to finish the party.",
      "Pick one of {RO}, from the papangu's own whip to {KF}. Slide, slam and throw yourself across the parade. Every kill feeds the candle on your weapon. When it burns low {LC}, and when it goes out the Neighbour comes: the only person here without a mask, and they know who you are.",
      "{AC}"
    ],
    points: [
      ["Ultrakill, Doom", "Movement that's easy to pick up and takes a long time to master. Height becomes speed, and speed becomes height."],
      ["Balatro, Megabonk, Vampire Survivors", "Strange parts, masks that grow as you use them, and mutations that turn a weapon into something else."],
      ["Black Ops 2's Pick 10", "Ten pins to spend before each run in {LO}. Any mix is allowed."],
      ["Hades", "A workshop that fills up between runs, and {KP} that only count if you get out alive."],
      ["Dusk, and the carnival of Pernambuco", "Chunky low poly, papier-mâché faces and woodcut menus. Light enough for an old laptop, and no wiki needed."]
    ],
    words: {
      LP: { LP1: "It's always Tuesday, and hardly anyone notices.", LP2: "Every night a stranger pulls on an old sheet and goes out to stop it, and the next night another does.", LP3: "Every night starts over, and nobody can say why.", LP4: "Every night starts over." },
      RO: { RO1: "five weapons", RO2: "four weapons", RO3: "six weapons" },
      KF: { KF1: "a facão", KF2: "a katana" },
      LC: { LC1: "the fog closes in", LC2: "the street goes black", LC3: "every colour but red drains away", LC4: "the picture tears like an old tape" },
      AC: { AC1: "About 20 minutes in, the King of the parade arrives. Beat him and ash starts to fall on a second parade, one that lasts as long as you do.", AC2: "About 20 minutes in, the King of the parade arrives. Beat him once, and from then on somebody worse is waiting behind him.", AC3: "When you think you're strong enough, ring the bell and call the King of the parade." },
      LO: { LO1: "the Fitting", LO2: "your loadout", LO3: "the Mirror" },
      KP: { KP1: "ex-votos", KP2: "keepsakes", KP3: "relics" }
    }
  },

  sections: [
    {
      id: "after", nav: "After the King", title: "A parade for those who worked",
      intro: "In Olinda there's a parade on Ash Wednesday, started by a waiter in 1962 for the people who had to work through carnival. In this game that's you. The King dies, the big clock stops, ash starts to fall, and a second parade begins. This is your endless idea, with the numbers open so we can iterate.",
      blocks: [
        { type: "ash", id: "ash", title: "How far would you get?" },
        { type: "choice", id: "AC", title: "Where does the higher ceiling come from?", q: "Your note had two options, and they aren't the same. More acts make every run longer. Going on after the King only makes the good ones longer.", options: [
          { id: "AC1", name: "Three acts, then ash", star: true, text: "A normal run stays around 20 minutes. Only a build that deserves it goes further, and it goes as far as it can." },
          { id: "AC2", name: "A fourth act after your first win", text: "The King moves back one act and a harder boss takes his place. More handmade content, and every run gets longer." },
          { id: "AC3", name: "You choose when he comes", text: "From act 3 on, a bell in each chamber calls the King. Ring it early, or keep growing while the big clock runs." }
        ] },
        { type: "choice", id: "ME", title: "When can a mutation arrive?", q: "You asked for more room for mutated runs. If the weapon only mutates at the very end, there's little left to do with it.", options: [
          { id: "ME1", name: "Late in act 2, if you rush it", star: true, text: "A mutation bench can appear from the second boss on. Chasing the recipe means weaker choices early, and a whole act with the mutated weapon as the prize." },
          { id: "ME2", name: "Act 3, as now", text: "Rare and late. Going on after the King becomes the place to enjoy it." },
          { id: "ME3", name: "Whenever you have the parts", text: "No bench needed. Most exciting, but it could trivialise acts 2 and 3." }
        ] },
        { type: "choice", id: "XT", title: "When can you leave with everything?", options: [
          { id: "XT1", name: "Every three chambers", star: true, text: "The door is lit from the start, so you always know how far it is. Pass it and it closes behind you." },
          { id: "XT2", name: "Every five", text: "Fewer, heavier decisions." },
          { id: "XT3", name: "Every chamber, for a price", text: "There's always a way out, but it costs a share of your teeth. The share falls the deeper you go." }
        ] },
        { type: "list", id: "ashrules", title: "Rules of the ash", items: [
          { id: "AH1", name: "No big clock, double candle", star: true, text: "Your rule. The King is dead, so nothing is coming at minute 20, but the candle burns twice as fast." },
          { id: "AH2", name: "Everything climbs faster", star: true, text: "Your rule. Enemies get about 20% tougher every chamber and rewards about 25% bigger. Both add up on themselves." },
          { id: "AH3", name: "A second mutation", star: true, text: "The King drops a second Catalyst. Mutating already frees the places its parts used, so you can fill them and mutate again. In the model it adds about nine chambers." },
          { id: "AH4", name: "No more Worn level-ups", star: true, text: "Every card is Fine or better. Fewer, bigger choices." },
          { id: "AH5", name: "The crowd wears your masks", star: true, text: "Each time you refuse an exit, all enemies gain the power of one mask you know. With the Eel they start sliding. It's hard in a way you can read." },
          { id: "AH6", name: "Bosses in pairs", star: true, text: "Every six chambers two bosses return together, so two rules change at once." },
          { id: "AH7", name: "Things you only find here", star: true, text: "Haunted items get common, and two relics exist nowhere else." },
          { id: "AH8", name: "The ash gets deeper", star: true, text: "The street slowly turns grey and the colours leave. You can see how far you are without a number." },
          { id: "AH9", name: "The Neighbour stops leaving", text: "From chamber 10 they're always somewhere behind you, candle or no candle." },
          { id: "AH10", name: "A price for staying", text: "Refusing an exit also makes you pick one of three curses, each paying extra teeth." }
        ] }
      ]
    },

    {
      id: "whip", nav: "The whip", title: "The whip comes first",
      intro: "Yes, it should be the default weapon: it's the papangu's own tool. That settles a clash, too. You kept both \"the Hook is the whip\" and \"the whip as a weapon\", but you also named the gear Meat Hook, so I'd make the whip a weapon and leave the hook a hook.",
      blocks: [
        { type: "table", id: "whipplay", title: "How it plays", cols: ["", "The whip"], rows: [
          ["Attack", "A crack in a straight line, 8 metres long. The last metre does triple damage, and up close it's weak."],
          ["Second attack", "Catches an enemy by the leg. Let go of the button to trip them into whoever is behind."],
          ["Movement", "Cracking the floor while you fall gives a small hop."],
          ["What you learn", "Distance. Every other melee weapon wants you closer, and this one wants you exactly far enough."],
          ["Places for parts", "Handle 5, Cord 6, Tip 4. A movement part in the handle and another in the cord work together."]
        ] },
        { type: "choice", id: "RO", title: "What happens to the first weapons?", options: [
          { id: "RO1", name: "Five: the whip joins the four", star: true, text: "At 8 metres the whip sits between melee and ranged, so the set stays balanced without cutting anything you've already filled with parts. The grey room starts with only whip and shotgun." },
          { id: "RO2", name: "The whip replaces the katana", text: "They overlap the most: fast, long, precise. Saves work, but every katana part you kept would wait." },
          { id: "RO3", name: "Six: whip and revolver", text: "Two proper guns. The best variety, and about 20 more parts to design, model and balance." }
        ] },
        { type: "choice", id: "KF", title: "Should the katana become a facão?", q: "With papangus in front, a Japanese sword stands out. A facão is the long machete of the region.", options: [
          { id: "KF1", name: "Facão", star: true, text: "Same weapon and same parts. It even has a leather sheath, so everything about drawing it still works." },
          { id: "KF2", name: "Keep the katana", text: "It's instantly understood, and carnival costumes can be anything." }
        ] },
        { type: "list", id: "whipparts", title: "Whip parts", intro: "As many as the other weapons have.", layout: "table", cols: ["Fits", "What it does"], items: [
          { id: "WP1", name: "Riding Crop", tier: "Common", f: ["Handle", "Half the reach, twice the speed, and no weak zone up close."] },
          { id: "WP2", name: "Spinning Top", tag: "movement", tier: "Common", f: ["Handle", "Hold attack in the air to spin. You fall slowly and hit everything around you."] },
          { id: "WP3", name: "Lamp Post", tag: "movement", tier: "Rare", f: ["Handle", "Catch a post, a beam or a tall enemy and swing around it."] },
          { id: "WP4", name: "Horse Breaker", tier: "Rare", f: ["Handle", "Crack beside an enemy without touching it and it panics, attacking its own side for 3 s."] },
          { id: "WP5", name: "Tamer", tier: "Legendary", f: ["Handle", "Special enemies you leave almost dead kneel, then fight for you until the room is over."] },
          { id: "WP6", name: "Drover's Cord", tier: "Common", f: ["Cord", "A third longer. The strong metre moves out with it."] },
          { id: "WP7", name: "Three Tails", tier: "Rare", f: ["Cord", "Three cords in a fan. Each hits less, and each can catch someone."] },
          { id: "WP8", name: "Skipping Rope", tag: "movement", tier: "Common", f: ["Cord", "Crack the floor just as you land and you're in the air again, higher."] },
          { id: "WP9", name: "Tailwhip", tag: "movement", tier: "Rare", f: ["Cord", "The faster you move, the longer and harder it hits."] },
          { id: "WP10", name: "Bell Cord", tier: "Common", f: ["Cord", "Sewn with careta bells. Every hit in a row rings louder and shoves further, until you miss."] },
          { id: "WP11", name: "Wet Leather", tier: "Rare", f: ["Cord", "Blood on the floor soaks in. The more you've dragged it through, the heavier the next crack."] },
          { id: "WP12", name: "Fish Hooks", tier: "Common", f: ["Tip", "The hit sticks. Pull back and it tears out."] },
          { id: "WP13", name: "Needle", tier: "Rare", f: ["Tip", "The strong metre goes through everyone behind it."] },
          { id: "WP14", name: "Lasso", tier: "Rare", f: ["Tip", "Catch someone, swing them around you like a hammer, let go."] },
          { id: "WP15", name: "Faster Than Sound", tier: "Legendary", f: ["Tip", "Crack at top speed and the bang stops the whole room for a second."] },
          { id: "WP16", name: "The Endless Cord", tier: "Secret", f: ["Any", "It has no end. It goes through walls and everyone in line. Earned by winning with nothing pinned to the Bedsheet."] },
          { id: "WP17", name: "Old Grudge", tier: "Secret", f: ["Any", "The whip moves by itself and hits whoever hurt you last. Earned with 1,831 kills using only the tip."] }
        ] },
        { type: "list", id: "whipmut", title: "Its mutations, and one rig", items: [
          { id: "WM1", name: "Right of Way", tag: "Needle + Thunder", star: true, text: "One crack opens a road through the whole arena. Everyone on it is thrown aside, nobody can step onto it for 5 s, and you move twice as fast along it. What the old papangus did, turned into a weapon." },
          { id: "WM2", name: "Carousel", tag: "Lasso + Garland", star: true, text: "Up to 12 enemies hang from the whip and spin around you. The faster you move, the harder they hit. Let go and they all fly." },
          { id: "MS17", name: "Knots", tag: "rig, whip only", star: true, text: "Every hit ties a knot in the cord. At five knots the next crack hits five times." }
        ] }
      ]
    },

    {
      id: "costumes", nav: "Costumes", title: "Pins, costumes, wildcards",
      intro: "You asked three things here. The people: you still meet people, but you never play as them. They wore the costume before you, hand it over and move into the workshop. The word: a costume is what you wear, and it comes with a number of pins. Each thing you bring is pinned to it. The wildcards: they aren't gone, they just arrive later, one per costume.",
      blocks: [
        { type: "choice", id: "LO", title: "So what do we call the loadout screen?", options: [
          { id: "LO1", name: "The Fitting", star: true, text: "What a tailor does before the costume is ready. \"Ten pins for tonight's fitting\" makes sense without an explanation." },
          { id: "LO2", name: "Loadout", text: "Everyone knows the word already, like the plain names you kept for perks and parts." },
          { id: "LO3", name: "The Mirror", text: "You change clothes and pin things in the same place. But it's covered at first, so new players would need something else." }
        ] },
        { type: "list", id: "morepins", title: "The costume with more pins", intro: "The two that already give more are the King's Livery with 12 and No Costume with 15. Keep one of these, or several.", layout: "table", cols: ["Pins", "What you give up", "The wildcard it teaches"], items: [
          { id: "PC9", name: "The Penitent's Hood", star: true, f: ["14", "Level-ups offer one card instead of three. You choose everything before the run and nothing during it.", "One Road: level-ups offer one card, but never a Worn one."] },
          { id: "PC10", name: "The Rented Suit", star: true, f: ["16", "After each boss, two things you brought are taken back. You see which ones before the run, so you can plan around it.", "Late Fee: start with a Fine part that disappears after the first boss."] },
          { id: "PC11", name: "The Paper Costume", f: ["13", "A third of the normal health, and it never goes up.", "Origami: getting hit gives you 2 s of double speed."] },
          { id: "PC12", name: "The Widow's Dress", f: ["14", "Half a candle.", "Short Candle: half the size, and kills refill twice as much."] }
        ] },
        { type: "table", id: "teach", title: "Which costume teaches which wildcard", cols: ["Win with", "And you can always use"], rows: [
          ["The Bedsheet", "Nothing. It's where you use the others."],
          ["The Frevo Costume", "Two Gears"], ["The Butcher's Apron", "Gunsmith"], ["The Shared Sheet", "Akimbo"], ["The Mask Maker's Coat", "Deep Ink"], ["The King's Livery", "All In"],
          ["Not a costume: hang your first finished mask on the wall", "Walking Shelf"]
        ] },
        { type: "list", id: "newwild", title: "Two costumes had no wildcard", items: [
          { id: "WI1", name: "Loose Change", tag: "from the Bear Suit", star: true, text: "Picking up teeth heals you a little." },
          { id: "WI2", name: "Familiar Face", tag: "from No Costume", star: true, text: "In each room the crowd ignores you until your first attack." }
        ] }
      ]
    },

    {
      id: "perks", nav: "Perks", title: "Perks with a second level",
      intro: "Your idea, kept simple. Level 2 always costs 2 more pins and always sits behind a lock, and the lock teaches the perk. It also has to do something new, in line with your rule that rarer means stranger.",
      blocks: [
        { type: "list", id: "perks2", title: "The eight perks", layout: "table", cols: ["Level 1", "Level 2, for 2 more pins", "How you unlock it"], items: [
          { id: "PK1", name: "Born on Tuesday", tag: "the luck perk, 1 pin", star: true, f: ["Start with 20 luck.", "Start with 45, and one level-up per act always has a Royal card.", "See three Royal cards in one run."] },
          { id: "PK2", name: "Not Yet", tag: "2 pins", star: true, f: ["The first time you'd die, 5 seconds to make a kill and live.", "Once per act instead of once per run.", "Save yourself with it five times."] },
          { id: "PK3", name: "Soft Knees", tag: "1 pin", star: true, f: ["More generous perfect landings. Off in time trials.", "Perfect landings also feed the candle a little.", "100 perfect landings in one run."] },
          { id: "PK4", name: "Magpie", tag: "2 pins", star: true, f: ["The first part of each act offers 5 choices.", "And you take two of them.", "Fill your sack."] },
          { id: "PK5", name: "Take a Bow", tag: "2 pins", star: true, f: ["Enemies drop no health. Perfect landings heal you.", "Healing past your maximum becomes a shield.", "Beat a boss healing only this way."] },
          { id: "PK6", name: "First in Line", tag: "1 pin", star: true, f: ["The first door of each act has a second reward.", "So does the first door after each boss exit you refuse.", "Open the first door of an act within 20 seconds."] },
          { id: "PK7", name: "Swallowed Teeth", tag: "1 pin", star: true, f: ["Keep 20% more teeth when you die.", "Next run, your old body lies where you fell. Reach it and take the rest.", "Die carrying 500 teeth."] },
          { id: "PK8", name: "Empty Pockets", tag: "1 pin", star: true, f: ["Move faster the fewer teeth you carry.", "With none at all, the speed cap disappears.", "Win a run without a single tooth."] }
        ] },
        { type: "choice", id: "PX", title: "Can other things have a second level?", options: [
          { id: "PX1", name: "Perks only", star: true, text: "Gear and weapons already grow through practice, parts and doors. One place for this idea keeps it clear." },
          { id: "PX2", name: "Gear too", text: "Three pieces with a stronger version for 2 more pins. Good for people who build around movement." },
          { id: "PX3", name: "Everything you can pin", text: "The most freedom, and the hardest to keep free of one best build." }
        ] }
      ]
    },

    {
      id: "look", nav: "Look", title: "How retro is full retro?",
      intro: "You picked the retro street, and you put the tape on hold. So this separates them: chunky pixels and dithering, with no tape at all. Mix it until it feels right, and your settings go into the report.",
      blocks: [
        { type: "mixer", id: "mixer", title: "The retro mixer" },
        { type: "choice", id: "LC", title: "Without the tape, how does the street show a low candle?", q: "The same moment with the candle almost out.", draw: "low", options: [
          { id: "LC1", name: "The fog closes in", star: true, text: "You see less and less, until enemies appear at arm's length. Fog is also the most retro thing there is, and makes the game cheaper to draw." },
          { id: "LC2", name: "Only your candle lights it", text: "The street goes black except around you. The scariest, but you can lose track of where the walls are." },
          { id: "LC3", name: "Colours leave, red stays", text: "Everything goes grey except blood and danger. You still see far, so it's the fairest." },
          { id: "LC4", name: "Bad tape after all", text: "Tearing and colour bleeding, just as an effect and with no story behind it." }
        ] },
        { type: "choice", id: "LP", title: "Without the tape, why does every run start over?", q: "The tape explained that. These don't need it.", options: [
          { id: "LP1", name: "It's always Tuesday", star: true, text: "Ash Wednesday never came, so the last day of carnival repeats. You die, and it's Tuesday morning again. Everyone in town forgets except the people in your workshop." },
          { id: "LP2", name: "Another papangu gets up", text: "Nobody knows who's under the sheet, so nobody notices it's someone new each time. Dying is final, just not for the papangu." },
          { id: "LP3", name: "Keep the tape as a secret", text: "Nothing on the surface. Very late, you find a camera in the workshop, and it's been recording." },
          { id: "LP4", name: "Leave it open", text: "We decide after there's a game to play." }
        ] },
        { type: "list", id: "fast", title: "High frame rates on good computers", intro: "The old laptop stays the minimum, and nothing holds a fast one back. The rules run 120 times a second for everyone, and the picture is drawn in between as often as your screen allows.", items: [
          { id: "FP1", name: "No frame cap", star: true, text: "144, 240 or more. With pixels this big the graphics card has little to do. I'd aim for 240 on a card like yours, and the grey room will show if that's real." },
          { id: "FP2", name: "The camera never waits", star: true, text: "Mouse and stick turn the view every frame, without waiting for the next rules step. This is most of what makes a fast shooter feel good." },
          { id: "FP3", name: "Puppets pose, but don't stutter", star: true, text: "Enemies change pose 12 times a second, but their position and the area you can hit move smoothly. The style never costs you a hit." },
          { id: "FP4", name: "Wide view, up to 120 degrees", star: true, text: "With separate settings for the weapon and for how much speed widens it." },
          { id: "FP5", name: "Sharp text over chunky pixels", star: true, text: "Menus, the book and the aim dot are drawn at full resolution. Only the world is low-res." }
        ] }
      ]
    },

    {
      id: "name", nav: "Name", title: "One of these is the game",
      intro: "The three you kept, plus Papangu from your maybes, on the cover you chose. Searching each one on Steam's store today returned nothing. That isn't a trademark check, so do one before you announce anything.",
      blocks: [
        { type: "choice", id: "FN", title: "The name", draw: "name", options: [
          { id: "FN1", name: "Cinzas", star: true, text: "Ashes. It's what you're trying to reach, what falls when the King dies, and what the endless parade is made of. Six letters, and it looks good big." },
          { id: "FN2", name: "Carne Vale", text: "Farewell to meat. The best joke of the four. Steam does have CARNEVALE: Blades in the Crowd, so people could mix them up in a search." },
          { id: "FN3", name: "Figure of Death", text: "From the 1831 ban. Everyone understands it, but it sounds the most like other games." },
          { id: "FN4", name: "Papangu", text: "Says exactly what it is, and nobody will forget it. You had it as a maybe." }
        ] },
        { type: "choice", id: "TA", title: "The line under it", options: [
          { id: "TA1", name: "Nobody dies tonight.", star: true, text: "One of your maybes for the name. As a line it's the deal, a threat and a joke about roguelites." },
          { id: "TA2", name: "Somebody has to bring Wednesday.", text: "Odd enough to make you ask what's wrong with Wednesday." },
          { id: "TA3", name: "Carnival ends when you do.", text: "The most like a slogan, and it hints at the endless part." },
          { id: "TA4", name: "Quem é tu?", text: "\"Who are you?\", also from your maybes. Works even for people who can't read it." }
        ] },
        { type: "choice", id: "CN", title: "You wrote \"Cade\" for the candle", options: [
          { id: "CN1", name: "Candle", star: true, text: "I read it as a typo, and I'm using Candle for now." },
          { id: "CN2", name: "Cadê", text: "\"Where is it?\", if you meant that. A funny name for something that keeps disappearing." }
        ] },
        { type: "choice", id: "KP", title: "A second look at Keepsake", q: "Hades already uses that word for its own system, and people will compare the two games.", options: [
          { id: "KP1", name: "Ex-voto", star: true, text: "Objects people leave at a church to thank for a promise kept, often carved in wood. Relics only count if you get out alive, so the meaning fits exactly." },
          { id: "KP2", name: "Keepsake", text: "Understood by everyone. The overlap with Hades is only a word." },
          { id: "KP3", name: "Relic", text: "Plain, like your other choices." }
        ] }
      ]
    },

    {
      id: "plan", nav: "Plan", title: "Three small games before the big one",
      intro: "Nothing in this round blocks the first one. The grey room only needs movement, a whip, a shotgun and things to hit.",
      blocks: [
        { type: "table", id: "stages", title: "What goes in each", cols: ["", "Grey room", "Candle test", "First full run"], rows: [
          ["Movement", "Slide, jump, slam, slopes", "Plus False Step", "Plus Dead Man's Leap, Meat Hook and Flayed Kite"],
          ["Weapons", "Whip and shotgun, no parts", "The same, 3 parts each", "All five, about 8 parts each"],
          ["Enemies", "Dummies to bounce on", "Reveller, Sprinter, Spitter", "All eight, plus two special types"],
          ["Systems", "None", "Candle, level-ups, the Neighbour", "Doors, masks, one boss, one exit"],
          ["Look", "Grey blocks with your mixer settings", "The same, with fog", "The first real street"],
          ["The question", "Is moving fun by itself?", "Do you want one more go?", "Do two runs feel different?"]
        ] },
        { type: "list", id: "grey", title: "In the grey room from the first day", items: [
          { id: "GY1", name: "Numbers you can change while playing", star: true, text: "Every speed and timing sits in a text file. Save it and the game changes without restarting." },
          { id: "GY2", name: "A small overlay", star: true, text: "Speed, height and how early or late your last landing was, in milliseconds. Turn it off to just play." },
          { id: "GY3", name: "Controller and keyboard", star: true, text: "Both from the start, with the buttons you approved." },
          { id: "GY4", name: "Your own ghost", star: true, text: "It records your best lap and races you. The time trials start here." },
          { id: "GY5", name: "The crowd test", star: true, text: "A key that adds 20 dummies at a time and shows the frame rate. It tells us if 60 enemies on an old laptop is realistic." },
          { id: "GY6", name: "A sketch of the street", text: "One real street corner beside the grey blocks, to see the look in motion early." }
        ] },
        { type: "choice", id: "NR", title: "What next?", options: [
          { id: "NR1", name: "Build the grey room", star: true, text: "The big questions are answered. How it feels to move is the one that paper can't answer, and everything else depends on it." },
          { id: "NR2", name: "One more design round", text: "Bosses, enemies and the first map in detail." },
          { id: "NR3", name: "Both", text: "I build the grey room while you answer a round about bosses and the first map." }
        ] }
      ]
    }
  ]
};
if (typeof module !== "undefined") module.exports = BOARD;
