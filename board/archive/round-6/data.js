// Single source for the board (index.html) and for ../IDEAS.md (run: node build.mjs).
// Round 6. Earlier rounds are in archive/. IDs are never reused between rounds.
var BOARD = {
  round: 6,
  tiers: { Common: "Worn", Rare: "Fine", Legendary: "Royal", Cursed: "Haunted", Secret: "Secret" },

  agreed: [
    ["Shape of a run", "Three acts and the King. Then ash, for builds that deserve it, with an exit every three chambers."],
    ["Mutations", "From the second boss on, if you rush the recipe. The King drops a second Ash."],
    ["First weapons", "Six: whip (the default), shotgun, facão, gauntlets, war hammer and revolver."],
    ["New costumes", "Penitent's Hood, Paper Costume and Widow's Dress. The Rented Suit is out."],
    ["Perks", "All eight have a second level. The same for other things is in the backlog."],
    ["Look", "540 lines, few colours, light wobble, soft texture. The fog closes in when the candle is low."],
    ["Story", "It's always Tuesday, and only your workshop remembers."],
    ["Words", "The Fitting is the loadout screen. Relics are ex-votos."],
    ["The name", "Open. Figure of Death or Cinzas, and two lines to go with them. I won't ask again until you bring it up."],
    ["How it's built", "One set of rules. The raylib game and the JSON one for agents are two frontends of it. Items, enemies and maps are text files."]
  ],
  dropped: ["Tamer", "the Rented Suit", "the Neighbour that never leaves", "a price for staying", "the tape"],

  sections: [
    {
      id: "greyroom", nav: "Grey room", title: "First, go and play",
      intro: "The grey room runs. Open the project folder and type: cargo run --release -p game. Ten minutes in it are worth more than the rest of this page. The menu has a feel lab with 23 effects, such as the tilt you asked for, each in several versions. Mark them there, press Copy report, and paste that next to this one.",
      blocks: [
        { type: "choice", id: "MV", title: "Is moving fun by itself?", options: [
          { id: "MV1", name: "Yes", text: "I kept going after I'd seen everything." },
          { id: "MV2", name: "Almost", text: "Something is in the way. Say what in the notes." },
          { id: "MV3", name: "Not yet", text: "Then nothing else on this page matters as much, and I work on this first." }
        ] },
        { type: "choice", id: "SP", title: "How is the speed?", options: [
          { id: "SP1", name: "I want more", text: "Even good landings feel slow." },
          { id: "SP2", name: "Right", text: "Slow when I play badly, fast when I play well." },
          { id: "SP3", name: "Too much", text: "I lose track of where I am." }
        ] },
        { type: "choice", id: "WH", title: "And the whip as the first weapon?", options: [
          { id: "WH1", name: "I look for the last metre", text: "Keeping the distance is a game of its own." },
          { id: "WH2", name: "Good, but too fussy", text: "Longer strong part, or a clearer sign of where it is." },
          { id: "WH3", name: "I went back to the shotgun", text: "It isn't ready to be the default." }
        ] },
        { type: "list", id: "found", title: "Decided while building, for you to confirm", items: [
          { id: "GB1", name: "A landing only pays for height you really fell", star: true, text: "The headless player found that tapping slam at the end of tiny hops reached 35 m/s on flat ground in 4 seconds. Now a small hop gives a small landing." },
          { id: "GB2", name: "Four heights for every map", star: true, text: "1.4 m is a normal jump, 2.8 m a jump out of a slide, 6.4 m a perfect slam and jump, 10.4 m two of them in a row. If every map uses only these, you learn to read them." }
        ] },
        { type: "choice", id: "AG", title: "Should I send agents into the grey room?", q: "Simple scripted players have done over 100 hours of play and found nothing broken since that fix. Agents think, so they notice what's unfair or boring, but they use up your plan.", options: [
          { id: "AG1", name: "Five, once", star: true, text: "One each for speed, first time playing, breaking out of the map, only whip and only shotgun. Enough to see if the idea is worth it." },
          { id: "AG2", name: "A crowd, overnight", text: "Dozens of players. Better once there are parts and enemies to combine." },
          { id: "AG3", name: "Not yet", text: "Keep the scripted ones, which cost nothing." }
        ] }
      ]
    },

    {
      id: "clock", nav: "20 minutes", title: "What fits in 20 minutes?",
      intro: "The big clock ends with the King, but we never said what happens to the rooms. If a run has a fixed number, a fast player finishes early and a slow one never gets there. If rooms just keep coming, speed buys you more of them.",
      blocks: [
        { type: "run", id: "run", title: "Three players, the same evening" },
        { type: "choice", id: "TI", title: "So which one?", options: [
          { id: "TI1", name: "As many rooms as you manage", star: true, text: "Bosses come at set minutes, and the King at 20. Being fast gives you more doors, so more parts. That's your rule about killing more, applied to the whole run. Enemies get tougher per room, not per minute, so slow players aren't punished twice." },
          { id: "TI2", name: "A fixed number of rooms", text: "Everybody gets the same amount of build, and fast players get a short run. Easier to balance, but playing well earns you less game." },
          { id: "TI3", name: "Fixed, but the King catches up", text: "His float follows you through town. Be slow and he arrives before your last rooms. The most dramatic, and the harshest on beginners." }
        ] }
      ]
    },

    {
      id: "bosses", nav: "Bosses", title: "Who runs this carnival",
      intro: "You already chose what each boss does. This gives them a body and a fight. You meet two on the way and then the King, so with six in the bag most runs feel different. Each picture is from a player's height.",
      blocks: [
        { type: "bosses", id: "bosses", title: "Seven of them", items: [
          { id: "BB1", name: "The Judges", was: "The Judge", star: true, who: "A panel of three, on a stand above the avenue. They've been scoring the same parade for over a century.",
            rule: "Each holds up a sign that forbids one thing: staying on the ground, reloading, standing still. Break a rule and all three attack.",
            fight: "Kill one and their rule is gone, so you choose which one you can't live with. The last one holds up two signs.",
            mover: "The stand is 6.4 m up. Slam and jump to reach it, or break its legs and bring them down.",
            drop: "A sign. Nail it to your weapon to forbid one enemy attack for the rest of the run." },
          { id: "BB2", name: "The Entrudo", was: "The Tide", star: true, who: "The carnival before carnival, when people threw water, flour and wax balls full of worse things at each other. The authorities spent the 1800s trying to stamp it out. It's a barrel now, and it holds a grudge.",
            rule: "The street floods. Every 20 seconds the water rises to the next of the four heights, and it hurts.",
            fight: "It throws wax balls you can hit back. Each one that breaks on its hoops lowers the water one step.",
            mover: "You're always looking for the next height. Landings on water still count, if you jump straight out.",
            drop: "A cork. Once per room, all blood on the floor comes back to you as health." },
          { id: "BB3", name: "La Ursa", was: "The Thief", star: true, who: "The bear, and the handler who holds the rope. The children's song says she wants money, and whoever won't pay is a cheapskate.",
            rule: "She asks first. Pay, and she fights fair. Refuse, and she takes one of your parts and wears it.",
            fight: "Two targets. Kill the handler and she goes wild, faster and stronger. Kill the bear first and he picks up the part himself.",
            mover: "The rope between them trips you if you run into it, and swings you if you jump on it.",
            drop: "Your part back, one rarity higher." },
          { id: "BB4", name: "The Doll", was: "The Twin", who: "Towns here make giant dolls of famous people. This year they made one of you, four metres tall, and it learned to walk.",
            rule: "It repeats everything you did five seconds ago, with your weapon at its size.",
            fight: "It's only as dangerous as you are. Trick it into cracking its own feet, or into slamming where the floor is about to break.",
            mover: "The better you move, the harder it is to hit. Playing simply for five seconds is a trap you set.",
            drop: "A small copy of you that repeats your last attack once per room." },
          { id: "BB5", name: "The Block", was: "The Crowd", star: true, who: "A bloco: three hundred people dancing inside one rope, behind one banner. Nobody has let go of the rope since 1899.",
            rule: "It's one body. The rope is its skin, and it closes around you.",
            fight: "Every kill makes it smaller and faster. Under fifty it breaks into a sprint. If the banner falls, everyone stops to pick it up.",
            mover: "Over the heads is the safest road. Being caught inside the rope is where kills are fastest, if you can get out again.",
            drop: "The rope. Your kills hold the next enemy for a moment." },
          { id: "BB6", name: "The Colonel's House", was: "The Landlord", star: true, who: "In towns like this one family owned everything. The Colonel is long gone. The house stood up without him, put on his hat and kept collecting.",
            rule: "It owns the street. It pushes walls and doors out of the ground to box you in.",
            fight: "Every wall it makes is also one it can lose. Lure it into stepping on them, then climb in through a window and break the stove inside.",
            mover: "Its walls come in the four heights, so a trap for a slow player is a staircase for a fast one.",
            drop: "A key. The next locked or cursed door has no price." },
          { id: "BB7", name: "The King", was: "The King of the parade", star: true, who: "In Brazil the mayor hands the carnival king the key to the city. This one never gave it back.",
            rule: "While the drums play, nobody dies. That includes him.",
            fight: "Four drum carts circle his float. Break them and the music stops, for the first time in the game. Then he can bleed.",
            mover: "The float has three decks at the heights you know, and it keeps moving down the avenue with you on it.",
            drop: "The second Ash, and the key." }
        ] },
        { type: "choice", id: "KI", title: "What's the heart of the King's fight?", q: "All three could be a stage of it. This is about the one people remember.", options: [
          { id: "KI1", name: "The silence", star: true, text: "The drums have been playing since the menu. When the last cart breaks there's only your steps, his breathing and the candle. Everybody in the street stops dancing and watches." },
          { id: "KI2", name: "The climb", text: "You fight your way up a moving float, deck by deck, and get thrown off a lot. The biggest test of movement." },
          { id: "KI3", name: "Your own masks", text: "He wears the masks you've been carrying and uses their powers. Different in every run, and the hardest to make fair." }
        ] },
        { type: "list", id: "bossrules", title: "Rules for every boss", items: [
          { id: "BF1", name: "Posters tell you who's next", star: true, text: "The walls of the act show the coming boss, so your last doors can prepare for it." },
          { id: "BF2", name: "Easier ones first", star: true, text: "The first boss is the Judges, La Ursa or the Block. The second is the Entrudo, the House or the Doll." },
          { id: "BF3", name: "The crowd keeps coming", star: true, text: "A few normal enemies at all times, so builds that live from kills still work and the candle has a second source." },
          { id: "BF4", name: "90 seconds with a good build", star: true, text: "About three minutes with a bad one. Never a wall of health." },
          { id: "BF5", name: "They change after you've beaten them three times", star: true, text: "One new trick each, like the Judges bringing a fourth chair. The book writes it down." },
          { id: "BF6", name: "One drop nobody else has", star: true, text: "The ones listed above. Small, strange and only for that run." },
          { id: "BF7", name: "Every weapon must be able to win", star: true, text: "Before a boss is done, the headless players beat it with each weapon and no parts. If one can't, the boss changes." }
        ] }
      ]
    },

    {
      id: "enemies", nav: "Enemies", title: "A body for every enemy",
      intro: "Health is counted in whip cracks: with the middle of the whip, then with the last metre. All of it is without parts. I also gave them names like you asked for the items. Two needed one anyway, because Knot is now a whip rig and Leech is a magazine load.",
      blocks: [
        { type: "list", id: "normals", title: "The eight normal ones", layout: "table", cols: ["What they do", "What you can do with it", "Cracks, middle / tip"], items: [
          { id: "EE1", name: "Reveller", star: true, f: ["Walks at you and claws. More than half of any room.", "Anything. It falls apart where you hit it.", "2 / 1"] },
          { id: "EE2", name: "Latecomer", tag: "was Sprinter", star: true, f: ["Still running to catch the parade. Straight line, no brakes.", "They come in rows, so one crack takes them all. Step aside and they hit each other.", "1 / 1"] },
          { id: "EE3", name: "Fire-Eater", tag: "was Spitter", star: true, f: ["Stands still, takes a breath you can hear, blows a slow ball of fire in a high curve.", "Crack them during the breath and they swallow it and burst.", "2 / 1"] },
          { id: "EE4", name: "Big Head", star: true, f: ["Slow, under a giant papier-mâché head. Headbutts.", "The best thing to bounce on. Slam three times and the head breaks off, so you can throw it.", "9 / 3"] },
          { id: "EE5", name: "Underfoot", tag: "was Crawler", star: true, f: ["Half a body. Low, quiet, grabs your ankle and ends your slide.", "Slide over it and it's gone, with a little speed for you.", "1 / 1"] },
          { id: "EE6", name: "Stilt Walker", star: true, f: ["Tall and thin, stabs from above, steps over walls.", "Trip it with the second attack. It falls the way you pull and crushes whoever is there.", "5 / 2"] },
          { id: "EE7", name: "Good Arm", tag: "was Thrower", star: true, f: ["Throws wax balls, then bottles, then its own arm.", "Everything it throws can be hit back. Out of arms, it runs away.", "3 / 1"] },
          { id: "EE8", name: "Huddle", tag: "was Knot", star: true, f: ["Three people sharing one costume. Heavy, hits in threes.", "Splits into three when it dies: more kills, more candle. Best saved for when you're almost out.", "6 / 2"] }
        ] },
        { type: "list", id: "specials", title: "Special types, one or two per room", layout: "table", cols: ["What they do", "What you can do with it"], items: [
          { id: "EV1", name: "Front Door", tag: "was Shield", star: true, f: ["Carries a house door in front. Nothing gets through.", "Drop onto the door from above and it's a ramp. Knock on it and the owner looks out."] },
          { id: "EV2", name: "Paper Bird", tag: "was Flyer", star: true, f: ["Circles above and dives at you when you stand still.", "Bounce on it to get your gear back in the air."] },
          { id: "EV3", name: "Hugger", tag: "was Leech", star: true, f: ["Jumps on your back and drinks the candle.", "Only a slam gets it off. It bursts into wax: a big refill."] },
          { id: "EV4", name: "Standard-Bearer", tag: "was Totem", star: true, f: ["Nobody near the banner can die.", "Pull the banner down and everyone near gets faster, you included."] },
          { id: "EV5", name: "The Newlyweds", tag: "was Couple", star: true, f: ["Joined by a long veil that cuts. Kill both within 2 seconds, or the other stands up again.", "Drag one through the crowd with the whip and the veil does the work."] },
          { id: "EV6", name: "The Balcony", tag: "was Sniper, a maybe", f: ["Aims from a window. The shutters open before every shot.", "Its shots go through other enemies. Jump in through the window for a door of its own."] },
          { id: "EV7", name: "Short Fuse", tag: "was Bomber, a maybe", f: ["Runs in covered in firecrackers, crackling louder and louder.", "Kick or throw it back into the crowd."] },
          { id: "EV8", name: "The Trombone", tag: "new", star: true, f: ["While it plays, every enemy attacks on the beat, and faster.", "That also means you know exactly when. Leave it for last if you can dance."] },
          { id: "EV9", name: "The Sweeper", tag: "new", star: true, f: ["Cleans up the street for Wednesday: blood, bodies and dropped teeth.", "It takes away what makes you slide. Kill it and everything it swept comes out at once."] }
        ] },
        { type: "list", id: "enemyrules", title: "Rules for every enemy", items: [
          { id: "ER1", name: "One sound and one pose before every attack", star: true, text: "Always the same for that type, at least half a second before. You can play with your back to them." },
          { id: "ER2", name: "At most three attack at once", star: true, text: "The others move, block and threaten. A room of 60 stays readable, and it's one number in a file." },
          { id: "ER3", name: "Whatever hurts you is red or pink", star: true, text: "Yellow is only ever for things that help, as you decided." },
          { id: "ER4", name: "Health comes in whole hits", star: true, text: "Damage upgrades matter because they save one hit on somebody. A bonus that never changes a number of hits is a wasted card." },
          { id: "ER5", name: "Tougher means dressed up", star: true, text: "In act 2 they wear more, and in act 3 more still. Each layer is something new they do, and you see it from far away." },
          { id: "ER6", name: "They're afraid of a slam", text: "Normal enemies near your shadow scatter while you fall. Looks great, but makes slams hit fewer of them." }
        ] },
        { type: "choice", id: "RE", title: "When is a room over?", q: "Hunting the last enemy is the worst minute of many shooters.", options: [
          { id: "RE1", name: "When four in five are dead", star: true, text: "The doors light up and the rest lose heart. You can stay and farm them, but the candle keeps burning." },
          { id: "RE2", name: "When everyone is dead", text: "Clean and final. The last three walk to you, so you never have to search." },
          { id: "RE3", name: "Whenever you like", text: "The doors are open from the start, and every kill makes the reward behind them better. The most freedom, and the easiest to break." }
        ] },
        { type: "choice", id: "CR", title: "Where's the line with real traditions?", q: "The papangu, the bear and the dolls are street play, made to be laughed with. The lancers of maracatu and its court are also people's faith. You may know this far better than I do.", options: [
          { id: "CR1", name: "Seen, never fought", star: true, text: "Now and then a maracatu crosses the end of the street. The enemies step aside for it, and it's the one parade that isn't cursed." },
          { id: "CR2", name: "Leave them out", text: "The safest, and the game loses one of the strongest images of the place." },
          { id: "CR3", name: "Anything can be an enemy", text: "I'd advise against it." }
        ] }
      ]
    },

    {
      id: "firstmap", nav: "First map", title: "A town on a hill",
      intro: "You enter from the low side, by the water, and the parade is at the top. Going up costs effort, and every time you come back down you're the fastest thing in town. The King's float climbs the other side the whole time, so you always see how long you have.",
      blocks: [
        { type: "table", id: "acts", title: "Three acts", cols: ["", "Low Town", "The Slopes", "The Avenue"], rows: [
          ["The place", "Docks, alleys, clothes on lines", "Steep streets, stairs, church roofs", "Grandstands, float sheds, lights"],
          ["What it teaches", "Slide, jump, distance", "Slam, slopes, height", "Everything at once, at full speed"],
          ["New enemies", "Reveller, Latecomer, Fire-Eater, Underfoot", "Stilt Walker, Good Arm, Big Head", "Huddle, and two special types per room"],
          ["The light", "Lamps on the water, dusk", "Fires on the hill, night", "Too many lights, red sky"],
          ["Ends with", "The Judges, La Ursa or the Block", "The Entrudo, the House or the Doll", "The King"]
        ] },
        { type: "choice", id: "MA", title: "How is it put together?", options: [
          { id: "MA1", name: "Handmade rooms in a new order", star: true, text: "Each act picks from its own rooms, and each room has a few variants: a blocked stair, high water, no lamps. You learn rooms, not routes. A fast player would see about 19 rooms in a run, so it needs around six per act. The eleven below are the first half." },
          { id: "MA2", name: "One fixed town", text: "Always the same streets. You master every corner, and only doors and enemies change. The least work, and it gets old first." },
          { id: "MA3", name: "Built by the computer", text: "Endless, but rooms where movement flows are hard enough to make by hand." }
        ] },
        { type: "rooms", id: "rooms", title: "Rooms, from above", intro: "The lighter, the higher, and the number is the height in metres. Arrows are ramps and stairs, pointing up. Blue is water. A yellow gap is a way in or out.", items: [
          { id: "RM1", name: "The Bandstand", act: "Low Town", star: true, text: "A square with a stage in the middle. The first room of the game: everything you need to know about height is one jump away.",
            plan: [["b",3,3,7,3,1.4],["b",30,3,7,3,1.4],["b",3,18,7,3,1.4],["b",30,18,7,3,1.4],["b",15,8,10,8,2.8],["r",11,10,4,4,"e"],["b",18.5,10.5,3,3,6.4],["g",0,10,"w"],["g",39,6,"e"],["g",18,23,"s"]] },
          { id: "RM2", name: "The Fish Quay", act: "Low Town", star: true, text: "Boats that rock as you land on them, posts to swing from, and water that costs you candle.",
            plan: [["w",0,12,40,12],["b",4,14,8,4,1.4],["b",16,16,8,4,1.4],["b",28,14,8,4,1.4],["p",14,14],["p",26,19],["b",2,2,9,5,2.8],["b",27,2,11,5,2.8],["r",11,2,5,5,"w"],["g",0,8,"w"],["g",39,8,"e"]] },
          { id: "RM3", name: "Clothesline Yard", act: "Low Town", star: true, text: "Small, two floors, sheets that hide who's behind them. Awnings bounce you to the upper floor.",
            plan: [["b",2,2,36,4,6.4],["b",2,18,36,4,6.4],["b",2,6,5,12,2.8],["b",33,6,5,12,2.8],["l",7,9,33,9],["l",7,12,33,12],["l",7,15,33,15],["r",7,6.5,6,2,"w"],["g",18,0,"n"],["g",18,23,"s"]] },
          { id: "RM4", name: "The Cane Field", act: "Open pocket, after act 1", star: true, text: "Wide, flat, and the cane is taller than you. Enemies show only as moving leaves. The stall is here, and good farming.",
            plan: [["c",3,2,14,8],["c",22,2,15,9],["c",3,14,11,8],["c",19,15,18,7],["b",16,10.5,4,3,1.4],["g",0,11,"w"],["g",39,12,"e"]] },
          { id: "RM5", name: "The Long Stairs", act: "The Slopes", star: true, text: "You arrive at the bottom and they hold the top. Fighting up is work. Then you turn around, and the ramps on both sides are the reward.",
            plan: [["b",26,2,12,20,6.4],["b",16,7,10,10,2.8],["r",20,2,6,5,"e"],["r",20,17,6,5,"e"],["r",10,9,6,6,"e"],["r",23,9.5,3,5,"e"],["g",0,11,"w"],["g",39,11,"e"]] },
          { id: "RM6", name: "The Church Roof", act: "The Slopes", star: true, text: "Two sloping roofs and a tower. Slam on the bell and everyone in the room is stunned for a second.",
            plan: [["b",4,5,24,14,2.8],["r",4,5,24,5,"s"],["r",4,14,24,5,"n"],["b",4,10,24,4,6.4],["b",30,8,7,8,10.4],["p",33.5,9.6],["g",0,2,"w"],["g",39,21,"e"]] },
          { id: "RM7", name: "Three Terraces", act: "The Slopes", star: true, text: "Gardens stacked down the hill. Jump from one to the next and every fall is speed for the one below.",
            plan: [["b",1,1,12,22,10.4],["b",13,1,10,22,6.4],["b",23,1,8,22,2.8],["r",13,3,4,3,"w"],["r",23,18,4,3,"w"],["g",0,11,"w"],["g",39,11,"e"]] },
          { id: "RM8", name: "Cemetery Hill", act: "Open pocket, after act 2", star: true, text: "One long slope with tombs as jumps. Somewhere in the fence there's a house with its door already open.",
            plan: [["r",2,2,28,20,"w"],["b",8,5,3,2,1.4],["b",15,6.5,3,2,1.4],["b",10,16,3,2,1.4],["b",21,5,3,2,1.4],["b",22,16,3,2,1.4],["b",33,2,5,5,2.8],["g",0,11,"w"],["g",39,14,"e"]] },
          { id: "RM9", name: "The Float Shed", act: "The Avenue", star: true, text: "Half-built floats on rails. Push one with a hammer or a slam and it flattens whatever is in the way.",
            plan: [["b",3,3,10,5,2.8],["b",18,3,14,5,6.4],["b",6,16,14,5,6.4],["b",26,16,10,5,2.8],["l",1,5.5,39,5.5],["l",1,18.5,39,18.5],["g",0,11,"w"],["g",39,11,"e"]] },
          { id: "RM10", name: "The Stands", act: "The Avenue", star: true, text: "Grandstands on both sides, so the whole room is a half-pipe. The best place in the game to show what you can do.",
            plan: [["b",1,0.5,38,3,6.4],["r",1,3.5,38,6,"n"],["r",1,14.5,38,6,"s"],["b",1,20.5,38,3,6.4],["g",0,11,"w"],["g",39,11,"e"]] },
          { id: "RM11", name: "The Club", act: "The Avenue", star: true, text: "A ballroom that burned down and kept dancing. A balcony all around, a chandelier to drop, and a floor that gets slipperier as you work.",
            plan: [["b",1,1,38,3,2.8],["b",1,20,38,3,2.8],["b",1,4,4,16,2.8],["b",35,4,4,16,2.8],["p",20,12],["r",5,8,5,3,"w"],["r",30,13,5,3,"e"],["g",18,0,"n"],["g",18,23,"s"]] }
        ] },
        { type: "list", id: "routes", title: "The ways between rooms", intro: "Ten to fifteen seconds each, with the candle paused and nobody in the way. They're for enjoying what you've learned.", items: [
          { id: "RT1", name: "Rooftops", star: true, text: "Gaps that need more speed the higher you go. The low road is always possible and always slower." },
          { id: "RT2", name: "The big slope", star: true, text: "Straight down through the middle of town, full of flags and corners. You arrive in the next room at full speed." },
          { id: "RT3", name: "The runaway cart", star: true, text: "Jump on, ride, and jump off in time." },
          { id: "RT4", name: "Awnings", star: true, text: "Bounce from shop to shop. Your best time leaves a ghost, as in the grey room." },
          { id: "RT5", name: "The bell drop", text: "A long fall down the inside of a tower. All of it becomes speed if you land it." }
        ] }
      ]
    },

    {
      id: "next", nav: "Next", title: "What I build next",
      intro: "Your grey room reports come first either way, since every later room depends on how it feels.",
      blocks: [
        { type: "choice", id: "NS", title: "After that?", options: [
          { id: "NS1", name: "The candle test", star: true, text: "Revellers, Latecomers and Fire-Eaters in the Bandstand and the Clothesline Yard. The candle, level-ups with three cards, and the Neighbour. It answers whether you want one more go." },
          { id: "NS2", name: "More grey room", text: "Stay on movement and the two weapons until you can't put it down." },
          { id: "NS3", name: "Another design round", text: "The revolver's 20 or so parts, money and prices, and what's in the workshop." }
        ] }
      ]
    }
  ]
};
if (typeof module !== "undefined") module.exports = BOARD;
