// Single source for the board (index.html) and for ../IDEAS.md (run: node build.mjs).
// Round 3. Earlier rounds are in archive/. IDs are never reused between rounds.
var BOARD = {
  round: 3,

  agreed: [
    ["World", "A dark carnival: dark, filthy, chunky, very gory, and mostly serious."],
    ["Look", "Crunchy retro 3D, mixed with some of the bad tape style."],
    ["Clock", "Kills buy time, inside a run of about 20 minutes, with endless mode after a win. More modes can come later."],
    ["First map", "A chain of closed arenas with wide-open pockets."],
    ["Level-ups", "Automatic, with no menu."],
    ["Magazines", "A shape plus a load. All 4 shapes and 5 loads stay."],
    ["Rarity", "Parts and other items come in rarities."],
    ["First weapons", "Shotgun, katana, gauntlets and war hammer. Nine more are kept for later, and three are on maybe."],
    ["Mutations", "Recipe page, Catalyst in the loadout, then a bench in act 3."],
    ["Tomes", "Slots are bought in the loadout and can start filled. Nine tomes kept."],
    ["Gear", "Hook, Dash, Double jump, Skates, Wall claws, Ghost step and Pogo."],
    ["Doors", "Part, Magazine, Inscription, Vault, Workbench, Double door and Cursed door."],
    ["Exits", "Leave after each boss, or push on and risk the money."],
    ["Enemies", "Mostly normal ones, with one or two special types per room."],
    ["Unlocking", "Playing makes things available, then money buys them."]
  ],
  dropped: [
    "all six other worlds", "tome doors, courses and unmarked doors", "skipping rooms", "the Loan perk", "the Collector enemy", "Gravity flip, Trade places, Burrow, Freeze frame, Sled and Twin doors"
  ],

  sections: [
    {
      id: "world", nav: "World", title: "Seven dark carnivals",
      intro: "The first three grow out of the carnival you liked. The other four share its mood in a different place. All of them explain why killing buys you time. They can be mixed: the tape can wrap around any of the others.",
      blocks: [
        { type: "worlds", id: "worlds", title: "Worlds", items: [
          { id: "N12", key: "parade", name: "The last parade",
            pitch: "During a plague, a city made a deal: while the drums play, nobody dies. That was ninety years ago. The masks have grown into the faces, the bodies are falling apart, and the parade can't stop.",
            facts: [["Kills buy time", "You carry the only candle that still burns down. Every death you give them melts back into it."], ["At 20 minutes", "Ash Wednesday dawn. The King of the parade comes for the candle."], ["Weapon", "Costume and butcher work: brass horns as barrels, drum mallets, flagpoles."], ["Money", "Gold teeth."], ["The crowd", "Dancers who beg you to finish it while they claw at you."], ["First map", "The avenue: floats, grandstands, side alleys, the square."]],
            materials: [["Rotten marigold", "#D98A1B"], ["Cracked papier-mâché", "#B7A58C"], ["Wet street", "#2B2036"], ["Candle wax", "#F0DDA8"], ["Old blood", "#7A1226"]],
            refs: ["The giant puppets of Olinda, left in the rain", "J. Borges woodcuts", "Ensor, Christ's Entry into Brussels", "The dancing plague of 1518"],
            sound: "A tired samba drum line that speeds up as you kill" },
          { id: "N13", key: "tape", name: "The carnival tape", star: true,
            pitch: "An old video tape of a carnival that never happened. Everyone who watched it is somewhere in the crowd now. You put it in and press play.",
            facts: [["Kills buy time", "The tape is running out. Every kill rewinds it a few seconds."], ["At 20 minutes", "The recording ends, and what was behind the camera walks into the shot."], ["Weapon", "It glitches between versions of itself. New parts are recorded over old ones."], ["Money", "Clean footage. Leave through an exit and you keep what you filmed."], ["The crowd", "The same few people over and over, more damaged with each copy."], ["First map", "The parade again, with places where the tape was recorded over by something else."]],
            materials: [["Dead channel blue", "#2436C9"], ["Tracking noise", "#C9CDDD"], ["Red bleed", "#E8344A"], ["Sodium street light", "#E69A3A"], ["Black plastic", "#15161F"]],
            refs: ["Late-80s home video", "Ringu (1998)", "Late PS1 horror", "Post Void, for speed and noise"],
            sound: "Drum line on a warped tape, pitch dropping as time runs out" },
          { id: "N14", key: "meat", name: "Farewell to meat",
            pitch: "Before the long fast, the city must eat all its meat. It ran out of animals years ago. The butchers are priests now, and the floats are made of what's left.",
            facts: [["Kills buy time", "You're starving. Every kill feeds you."], ["At 20 minutes", "The fasting bell. The Head Butcher locks the doors and sharpens up."], ["Weapon", "Slaughterhouse tools, sewn together and still twitching."], ["Money", "Prime cuts, wrapped in paper."], ["The crowd", "Diners who never got full."], ["First map", "Market, slaughterhouse, banquet hall, and a float with ribs for walls."]],
            materials: [["Raw red", "#A81E24"], ["Fat", "#EFC7AE"], ["Dirty white tile", "#C9C4B4"], ["Hook steel", "#6C7278"], ["Butcher paper", "#B98D5E"]],
            refs: ["Francis Bacon's carcass paintings", "Bruegel, The Fight Between Carnival and Lent", "Delicatessen (1991)", "Night markets"],
            sound: "Cleavers on wood as percussion, low brass" },
          { id: "N15", key: "drowned", name: "The drowned fair",
            pitch: "They flooded the valley to build a dam and never told the fair. The lights are still on down there, and the rides are still full.",
            facts: [["Kills buy time", "You walk inside a bubble of air. It shrinks, and every kill lets out a last breath."], ["At 20 minutes", "The dam gives way."], ["Weapon", "Ride machinery: pistons, pressure gauges, harpoons."], ["Money", "Ride tokens and wedding rings."], ["The crowd", "Families, swollen, still queuing."], ["First map", "Ferris wheel, bumper cars, hall of mirrors, the control room."]],
            materials: [["Black water", "#07262B"], ["Bulb yellow", "#F2C14B"], ["Algae", "#3E7D5E"], ["Rusted carousel", "#A2522B"], ["Drowned skin", "#A9B8A6"]],
            refs: ["Pripyat's unused fairground", "Villages lost under reservoirs", "BioShock, for light through water", "Carnival of Souls (1962)"],
            sound: "A fairground organ heard through deep water, heavy sub-bass" },
          { id: "N16", key: "strings", name: "The string theatre",
            pitch: "A puppet theatre the size of a city. The puppets are people. Something above the lights is pulling, and it has just found your strings.",
            facts: [["Kills buy time", "Your strings are being wound in. Each one you cut gives you slack."], ["At 20 minutes", "The hand comes down."], ["Weapon", "Stage carpentry: winches, trapdoors, sandbags, saws."], ["Money", "Glass eyes."], ["The crowd", "Marionettes with real teeth. Cut the strings and they crawl."], ["First map", "Stage, backstage, the workshop, the catwalks above."]],
            materials: [["Curtain red", "#8E1B22"], ["Old varnish", "#7A4A22"], ["Bone string", "#E5DAC0"], ["Dust", "#8C8172"], ["Stage light", "#F0CF7A"]],
            refs: ["Jan Švankmajer's films", "The Brothers Quay", "Sicilian armoured puppets", "Little Nightmares, for scale"],
            sound: "Creaking wood in rhythm, a music box played too fast" },
          { id: "N17", key: "wax", name: "The wax procession",
            pitch: "Once a year a mountain town carries its saints through the streets. The saints are wax poured over real people. This year they climbed down.",
            facts: [["Kills buy time", "Wax is creeping up your body. The heat of a kill melts some off."], ["At 20 minutes", "The Mother of the procession arrives, burning."], ["Weapon", "Bells, candlesticks, iron railings."], ["Money", "Silver offerings shaped like body parts."], ["The crowd", "Half-poured villagers who drip as they run."], ["First map", "Steep streets, the bell tower, the wax works, the crypt."]],
            materials: [["Dirty wax", "#D9C48F"], ["Candle flame", "#FFB13D"], ["Wet slate", "#343A44"], ["Tarnished silver", "#8F969C"], ["Votive red", "#A3242C"]],
            refs: ["Old anatomical wax models", "Goya, A Procession of Flagellants", "House of Wax (1953)", "Blasphemous, for its iconography"],
            sound: "Cracked bells and a slow choir over fast kicks" },
          { id: "N18", key: "ride", name: "The dark ride",
            pitch: "A cheap ghost train at a travelling fair. The cart goes in through the mouth. The track never comes back out, and the props stopped being plywood a while ago.",
            facts: [["Kills buy time", "The ride runs on blood. Stop feeding it and the lights go out, and you don't want that."], ["At 20 minutes", "You reach the last room, which was built for you."], ["Weapon", "Ride parts: springs, motors, pop-up arms."], ["Money", "Tickets."], ["The crowd", "Staff in rubber masks. It isn't rubber."], ["First map", "One long track through themed rooms, with maintenance tunnels between them."]],
            materials: [["UV pink", "#FF4FA3"], ["UV green", "#6FE39A"], ["Black plywood", "#17102E"], ["Rubber skin", "#B0715B"], ["Track grease", "#3A3440"]],
            refs: ["Hand-painted ghost train fronts", "The Funhouse (1981)", "Blood (1997), its carnival level", "UV-lit fairground murals"],
            sound: "A broken loop of recorded laughter turned into breakbeats" }
        ] },
        { type: "mood", id: "mood" },
        { type: "choice", id: "LK", title: "How do we join retro and tape?", q: "Same scene, four mixes. The danger is readability: if the picture is too broken, you can't aim.", visual: "looks", options: [
          { id: "RS6", name: "Picture rots with the clock", star: true, text: "Lots of time left means clean retro. Running out means tearing and noise, worst at the edges. You read your clock without looking at a number. Here, time runs out from left to right." },
          { id: "RS7", name: "Tape at the edges", text: "The centre, where you aim, is always clean. The borders are always bad tape." },
          { id: "RS8", name: "Both, always", text: "One constant look with a medium amount of tape." },
          { id: "RS9", name: "Tape only for moments", text: "Clean retro in play. Tape takes over when you're hit, when you die, and on boss entrances." }
        ] },
        { type: "list", id: "mix", title: "Pieces you could take from any world", items: [
          { id: "MW1", name: "Tomes are masks", star: true, text: "You hang them from your belt. They grow and get uglier as they level, and a full build looks like a trophy rack." },
          { id: "MW2", name: "The King of the parade", star: true, text: "The final boss is there from minute one, a float on the horizon that is always a bit closer." },
          { id: "MW3", name: "Literal parade judges", text: "The Judge boss is a panel of three who hold up what is forbidden. Kill one and that rule is gone." },
          { id: "MW4", name: "Costume workshop as the hub", star: true, text: "An underground shed where floats are built. Your unlocks fill it up over time." },
          { id: "MW5", name: "The crowd remembers", text: "Blood and bodies stay where they fell for the whole run, and in endless mode they pile up into terrain." }
        ] }
      ]
    },

    {
      id: "clock", nav: "Clock", title: "Kills buy time, for 20 minutes",
      intro: "You picked a clock fed by kills and also liked a fixed 20 minutes. They work together: a small clock you keep alive, inside a big one that ends the run. I modelled it first, because this rule can punish weak builds badly.",
      blocks: [
        { type: "clock", id: "clockmodel", title: "Try the numbers" },
        { type: "choice", id: "CK", title: "How do the two clocks fit?", options: [
          { id: "CK1", name: "Small clock inside a big one", star: true, text: "A clock of about a minute that kills refill. At 20 minutes the final boss arrives wherever you are. Win, and the big clock disappears: that's endless." },
          { id: "CK2", name: "Only the small one", text: "No fixed length. The run lasts as long as you can feed it, and bosses come by distance." },
          { id: "CK3", name: "Two separate modes", text: "The normal run has a fixed 20 minutes. Kills buying time is its own, harder mode." }
        ] },
        { type: "choice", id: "CZ", title: "What happens when it hits zero?", options: [
          { id: "CZ1", name: "You start to bleed", star: true, text: "Health drains until you kill again. Scary, but one good move saves you." },
          { id: "CZ2", name: "Something comes for you", text: "An enemy you can't kill enters the room and leaves once you've bought enough time." },
          { id: "CZ3", name: "You die", text: "Simple and brutal." }
        ] },
        { type: "list", id: "clockrules", title: "Rules that keep it fair", items: [
          { id: "CG1", name: "Last-gasp bonus", star: true, text: "Under 15 seconds, kills give double time. In the model, this is what saves a struggling player." },
          { id: "CG2", name: "Paused at doors", star: true, text: "The clock stops while you choose rewards and on the routes between arenas." },
          { id: "CG3", name: "Faster each act", star: true, text: "Time drains faster as the run goes on, so strong builds still feel pressure." },
          { id: "CG4", name: "Overflow becomes money", star: true, text: "Kills with a full clock pay out instead. Great players sit at a full clock, so give them a reason to keep pushing." },
          { id: "CG5", name: "Bosses bleed time", star: true, text: "Every chunk of boss health gives time, so a boss fight never starves you." },
          { id: "CG6", name: "Bigger enemy, more time", text: "Tougher enemies give more seconds, so slow heavy weapons aren't at a disadvantage." }
        ] },
        { type: "list", id: "modes", title: "Game modes for later", items: [
          { id: "GM1", name: "Endless", star: true, text: "Opens when you win. Three rooms and a boss on repeat, worse each time." },
          { id: "GM2", name: "Slow burn", text: "Only the 20-minute clock. For people who don't enjoy the pressure." },
          { id: "GM3", name: "Boss night", text: "Every boss in a row, with three rewards between each." },
          { id: "GM4", name: "One candle", text: "The clock starts full and kills never refill it. How far can you get?" },
          { id: "GM5", name: "Open fair", text: "One big open map, closer to Megabonk." }
        ] },
        { type: "table", id: "timeline", title: "One run on paper", intro: "Fights and routes add up to about 20 minutes. Kill counts are first guesses.", cols: ["Time", "What happens", "Normal enemies", "Special types"], rows: [
          ["0:00", "Act 1: three rooms, three doors", "About 40 per room", "0 or 1"], ["5:15", "First boss, then the first exit", "Comes with the boss", "None"],
          ["6:30", "Act 2: two rooms and an open pocket", "About 65 per room", "1"], ["11:45", "Second boss, then the second exit", "Comes with the boss", "None"],
          ["13:00", "Act 3: three rooms and the mutation bench", "About 90 per room", "2"], ["18:15", "Third boss, then the last exit", "Comes with the boss", "1"], ["19:30", "The finale", "Everyone", "All of them"]
        ] }
      ]
    },

    {
      id: "weapon", nav: "Weapons", title: "The workbench, bigger",
      intro: "Ten parts for each of your four weapons, with rarities. Each part now fits in one place on the weapon, so you always know what replaces what, and the model stays readable.",
      blocks: [
        { type: "bench", id: "bench" },
        { type: "choice", id: "PS", title: "How many parts can a weapon hold?", options: [
          { id: "PS1", name: "Five places, three open", star: true, text: "One part per place. You start with three places open, and each of the first two bosses opens another. Late builds explode in power." },
          { id: "PS2", name: "Five places, all open", text: "Simpler. The limit is what you find." },
          { id: "PS3", name: "Four free slots", text: "Any part in any slot, even two that do nearly the same thing. More broken combinations, messier models." },
          { id: "PS4", name: "No limit, but weight", text: "Add as many as you like. Every part slows you a little." }
        ] },
        { type: "choice", id: "RA", title: "What does rarity mean?", options: [
          { id: "RA1", name: "Rarer means stranger", star: true, text: "A common part is useful, a rare one adds a new behaviour, and a legendary changes how you play. A legendary isn't simply a bigger number, so commons stay good. One legendary part per weapon." },
          { id: "RA2", name: "Same item, stronger copy", text: "Like Hades: any item can appear as common, rare or legendary with better numbers." },
          { id: "RA3", name: "Both", text: "Each item has its own rarity, and the workbench can polish it up to three times for better numbers." }
        ] },
        { type: "table", id: "odds", title: "Chance of each rarity, by act", intro: "First guess. Cursed items sit outside this and come mostly from cursed doors: very strong, always with a drawback.", cols: ["Act", "Common", "Rare", "Legendary"], rows: [["1", "75%", "23%", "2%"], ["2", "55%", "38%", "7%"], ["3", "35%", "50%", "15%"]] },
        { type: "choice", id: "FW", title: "Three of your four first weapons are melee", q: "Shotgun is the only gun, in a shooter. That can be the game's identity, but flying and distant enemies need an answer.", options: [
          { id: "FW1", name: "Keep the four, give melee reach", star: true, text: "Each melee weapon gets at least one part that hits far away. They're in the lists below: Crescent, Winch, Loose Neck and Homecoming." },
          { id: "FW2", name: "Add the minigun", text: "Five weapons. It's also the best way to test magazine shapes like Belt." },
          { id: "FW3", name: "Swap the hammer for the revolver", text: "Two guns and two melee. The hammer comes right after." }
        ] },
        { type: "list", id: "p-shotgun", title: "Shotgun parts", layout: "table", cols: ["Fits", "What it does"], items: [
          { id: "SG1", name: "Kickback", tier: "Rare", f: ["Muzzle", "Every shot pushes you the other way."] },
          { id: "SG2", name: "Reverse Choke", tier: "Rare", f: ["Muzzle", "Shots pull you to what you hit."] },
          { id: "SG3", name: "Long Tom", tier: "Common", f: ["Barrel", "Tight spread that goes through enemies."] },
          { id: "SG4", name: "Rubber Shot", tier: "Rare", f: ["Barrel", "Pellets bounce off walls."] },
          { id: "SG5", name: "Both Barrels", tier: "Common", f: ["Action", "Hold to fire everything loaded at once."] },
          { id: "SG6", name: "Loose Screw", tier: "Cursed", f: ["Action", "Double damage. One shot in ten goes off backwards, into you."] },
          { id: "SG7", name: "Bruiser", tier: "Common", f: ["Stock", "A melee bash that breaks shields and loads a shell."] },
          { id: "SG8", name: "Widow Maker", tier: "Legendary", f: ["Stock", "You hold a single shell. It kills any normal enemy it touches, however many that is."] },
          { id: "SG9", name: "Spur", tier: "Common", f: ["Underside", "Sliding into an enemy stabs it and loads a shell."] },
          { id: "SG10", name: "Meat Grinder", tier: "Legendary", f: ["Underside", "Slide over bodies to grind them into ammo. The more you grind, the bigger the next shot."] }
        ] },
        { type: "list", id: "p-katana", title: "Katana parts", layout: "table", cols: ["Fits", "What it does"], items: [
          { id: "KT1", name: "Crescent", tier: "Rare", f: ["Edge", "Slashes fly off the blade as waves."] },
          { id: "KT2", name: "Bone Saw", tier: "Common", f: ["Edge", "Cuts bleed, and enemies that move bleed faster."] },
          { id: "KT3", name: "Falling Star", tier: "Rare", f: ["Tip", "Attacking in the air dashes you into the enemy."] },
          { id: "KT4", name: "Needlepoint", tier: "Common", f: ["Tip", "A thrust that goes through everyone in a line."] },
          { id: "KT5", name: "Return to Sender", tier: "Rare", f: ["Guard", "Slashes send shots back."] },
          { id: "KT6", name: "Open Wound", tier: "Cursed", f: ["Guard", "Each cut costs you a little health and hits far harder. Kills give it back."] },
          { id: "KT7", name: "Quiet Blade", tier: "Common", f: ["Grip", "The longer you move without attacking, the bigger the next cut."] },
          { id: "KT8", name: "Shadow Hand", tier: "Legendary", f: ["Grip", "Half a second later, a second pair of hands repeats every cut where you made it."] },
          { id: "KT9", name: "Draw Cut", tier: "Common", f: ["Sheath", "The first cut after a slide is always critical."] },
          { id: "KT10", name: "Headsman", tier: "Legendary", f: ["Sheath", "Weak enemies lose their head, and it flies at the next one."] }
        ] },
        { type: "list", id: "p-gauntlets", title: "Gauntlet parts", layout: "table", cols: ["Fits", "What it does"], items: [
          { id: "GT1", name: "Bowling", tier: "Rare", f: ["Knuckles", "Punched enemies fly and kill whoever they hit."] },
          { id: "GT2", name: "Brass", tier: "Common", f: ["Knuckles", "Every third punch breaks shields and stuns."] },
          { id: "GT3", name: "Clap", tier: "Rare", f: ["Palms", "Slams add a shockwave between your hands."] },
          { id: "GT4", name: "Grab", tier: "Common", f: ["Palms", "Hold a weak enemy as a shield, then throw it."] },
          { id: "GT5", name: "Uppercut", tier: "Common", f: ["Wrists", "Takes you and the target into the air."] },
          { id: "GT6", name: "Winch", tier: "Rare", f: ["Wrists", "Your fist flies 15 m on a chain and drags you or them."] },
          { id: "GT7", name: "Piston", tier: "Common", f: ["Elbows", "Hold to charge a punch that launches you with it."] },
          { id: "GT8", name: "Bare Bones", tier: "Cursed", f: ["Elbows", "Twice as fast, but punching anything armoured hurts you."] },
          { id: "GT9", name: "Too Many Hands", tier: "Legendary", f: ["Fingers", "Arms torn from the dead float beside you and copy your punches."] },
          { id: "GT10", name: "Pickpocket", tier: "Common", f: ["Fingers", "Punches knock money out of enemies."] }
        ] },
        { type: "list", id: "p-hammer", title: "War hammer parts", layout: "table", cols: ["Fits", "What it does"], items: [
          { id: "HM1", name: "Meteor", tier: "Rare", f: ["Head", "No limit on damage from falling."] },
          { id: "HM2", name: "Church Bell", tier: "Legendary", f: ["Head", "Hits ring. Each ring also hurts everyone the last one hurt, until you miss."] },
          { id: "HM3", name: "Tenderiser", tier: "Common", f: ["Face", "Each hit makes the target take more damage from everything."] },
          { id: "HM4", name: "Nail Head", tier: "Rare", f: ["Face", "Hits drive enemies into the ground and hold them there."] },
          { id: "HM5", name: "Aftershock", tier: "Rare", f: ["Neck", "The ground keeps breaking in the direction you hit."] },
          { id: "HM6", name: "Loose Neck", tier: "Cursed", f: ["Neck", "The head flies off 20 m with every swing. You're unarmed until it comes back."] },
          { id: "HM7", name: "Pole Vault", tier: "Common", f: ["Handle", "Hit the floor to launch yourself."] },
          { id: "HM8", name: "Long Handle", tier: "Common", f: ["Handle", "Attacking in the air spins you, hitting all around."] },
          { id: "HM9", name: "Homecoming", tier: "Rare", f: ["Pommel", "Throw the hammer and it drags you along behind it."] },
          { id: "HM10", name: "Unpaid Debt", tier: "Legendary", f: ["Pommel", "All damage you take is stored and added to your next slam."] }
        ] },
        { type: "table", id: "families", title: "Magazine shapes by weapon family", intro: "Mostly shared, never forced to match. Weapons with fewer shapes get stronger loads, so variety and power balance out.", cols: ["Family", "Shared shapes", "Only here", "Balance"], rows: [
          ["Shotguns", "Drum, Stub, Belt, Twin", "Tube", "5 shapes, normal loads"],
          ["Automatics", "Drum, Belt, Twin", "Ramp and Helix", "5 shapes, normal loads"],
          ["Revolver", "Stub, Twin", "Loaded Die", "3 shapes, loads 25% stronger"],
          ["Blades", "Great, Short, Chain, Split", "Glass", "5 shapes, normal loads"],
          ["Gauntlets", "None", "Lead, Wraps and Open Hand", "3 shapes, loads 25% stronger"],
          ["Hammers", "None", "Anvil and Twin Head", "2 shapes, loads 50% stronger"]
        ] },
        { type: "list", id: "newshapes", title: "New shapes", items: [
          { id: "MS5", name: "Tube", tier: "Common", text: "Shotguns. Load one shell at a time, and shoot whenever you like. You're never stuck reloading." },
          { id: "MS6", name: "Ramp", tier: "Common", text: "Automatics. The longer you hold, the faster it fires." },
          { id: "MS7", name: "Helix", tier: "Rare", text: "Automatics. A huge magazine where the last ten bullets do triple damage." },
          { id: "MS8", name: "Loaded Die", tier: "Rare", text: "Revolver. One random shot in each cylinder does six times the damage." },
          { id: "MS9", name: "Glass", tier: "Rare", text: "Blades. Double damage, but it breaks after 20 cuts and takes 4 s to regrow." },
          { id: "MS10", name: "Lead", tier: "Common", text: "Gauntlets. Slow and heavy. Every punch staggers." },
          { id: "MS11", name: "Wraps", tier: "Common", text: "Gauntlets. Light and fast, and punching keeps you in the air." },
          { id: "MS12", name: "Open Hand", tier: "Rare", text: "Gauntlets. Punches become grabs and throws." },
          { id: "MS13", name: "Anvil", tier: "Common", text: "Hammers. Half the swings, three times the weight." },
          { id: "MS14", name: "Twin Head", tier: "Common", text: "Hammers. Hits in front of you and behind you." }
        ] },
        { type: "list", id: "newloads", title: "New loads", items: [
          { id: "ML6", name: "Rot", tier: "Rare", text: "Any weapon. A wound that keeps growing, and bursts when they die." },
          { id: "ML7", name: "Confetti", tier: "Rare", text: "Shotguns. Kills burst into razor paper that hangs in the air and cuts." },
          { id: "ML8", name: "Rust", tier: "Common", text: "Blades. Ignores armour and eats shields." },
          { id: "ML9", name: "Bell", tier: "Common", text: "Gauntlets and hammers. Hits stun everyone close to the target." },
          { id: "ML10", name: "Tracer", tier: "Common", text: "Automatics. The first hit marks a target and the rest curve towards it." }
        ] },
        { type: "list", id: "mutations", title: "Mutations for the first four", intro: "Event Horizon and Constellation are already in. These complete the set, so each weapon has two.", items: [
          { id: "MX7", name: "Brood Mother", text: "Shotgun with Meat Grinder and Rot. The gun eats bodies and lays shells that crawl off to find enemies." },
          { id: "MX8", name: "Tax Collector", text: "Katana with Headsman and Glass. Every head you take becomes a shard that orbits you and cuts." },
          { id: "MX9", name: "Puppeteer", text: "Gauntlets with Winch and Too Many Hands. Everyone you punch gets a string. Swing one and you swing them all." },
          { id: "MX10", name: "Applause", text: "Gauntlets with Clap and Open Hand. Two giant hands follow yours and crush whatever is between them." },
          { id: "MX11", name: "Cathedral", text: "Hammer with Church Bell and Anvil. It grows with every kill in the air, and comes down with you." },
          { id: "MX12", name: "Sinkhole", text: "Hammer with Aftershock and Meteor. The floor falls away, taking the crowd with it." }
        ] }
      ]
    },

    {
      id: "gear", nav: "Gear", title: "Three seats left",
      intro: "Seven pieces are in. These twelve compete for the last three: some join two of your maybes, and some are exceptions that aren't really about movement. Four of your kept pieces also work in the toy, so you can feel them.",
      blocks: [
        { type: "toy", id: "toy" },
        { type: "list", id: "gear3", title: "Contenders", limit: 3, layout: "table", cols: ["What it does", "In good hands", "Passive bonus"], items: [
          { id: "G21", name: "Kite", tag: "Glider + Sail", f: ["Glide. While it's open, any push moves you twice as far.", "Ride explosions and your own recoil across the map.", "+10% damage from the air"] },
          { id: "G22", name: "Bone rail", tag: "Rail thrower + Springboard", star: true, f: ["Draw a short rail out of the ground. Its end throws you upward.", "Enemies on the rail get dragged and cut. Build traps as well as routes.", "+20% slide length"] },
          { id: "G23", name: "Blast tether", tag: "Blast boots + Bungee", f: ["Stake a point and run. Let go and it explodes and pulls you back.", "Stretch it through a crowd so the return trip goes straight through them.", "Your own explosions hurt you 50% less"] },
          { id: "G24", name: "Heart in a jar", tag: "Anchor, exception", star: true, f: ["Leave your heart on the floor and press to snap back to it.", "It beats faster when enemies are near. If they break it, you lose the bonus for that room.", "+30% max health"] },
          { id: "G25", name: "Stilts", tag: "exception", f: ["You're very tall. Weak enemies pass under you, and you can't slide at all.", "Slams come from higher up and hit twice as hard.", "+20% weapon reach"] },
          { id: "G26", name: "Paint tin", tag: "exception", star: true, f: ["Throw paint. Painted floor is frictionless and painted walls can be run on.", "Paint your perfect line early, then use it all fight. Enemies slip on it.", "+10% base speed on any paint or blood"] },
          { id: "G27", name: "Passenger", tag: "exception", f: ["A corpse strapped to your back, with a small gun, shooting behind you.", "It fires at whatever you fly past, so speed makes it stronger.", "+10% experience"] },
          { id: "G28", name: "Tightrope", tag: "new", f: ["Tie a rope between two walls. Walk on it or bounce off it.", "At neck height, enemies running at you lose their heads.", "+10% jump height"] },
          { id: "G29", name: "Crowd surf", tag: "new", f: ["Land on a crowd and they carry you where you look.", "The bigger the crowd, the faster you go.", "+15% pickup range"] },
          { id: "G30", name: "Firecrackers", tag: "new", f: ["A string of them drops behind your slide.", "Double back through your own trail and each one pushes you faster.", "+10% explosion size"] },
          { id: "G31", name: "Ballast", tag: "exception", f: ["You're heavy. Nothing pushes you, and slams break weak floors.", "Break the floor under a fight to drop everyone into the next one.", "+20% max health, -5% base speed"] },
          { id: "G32", name: "Pocket float", tag: "exception", f: ["Call a small parade float that rolls where you look, with you on top.", "Jump off while it's moving and it ploughs on without you.", "+10% damage while standing on something that moves"] }
        ] }
      ]
    },

    {
      id: "tomes", nav: "Tomes", title: "Room for a wall of tomes",
      intro: "You want builds with more than six tomes, without making other builds impossible to afford. That means solving three things: where tomes come from, what a slot costs, and how you go past the limit.",
      blocks: [
        { type: "choice", id: "TF", title: "Where do tomes come from now?", q: "You cut tome doors, but empty slots still need filling.", options: [
          { id: "TF1", name: "Special enemies wear them", star: true, text: "The one or two special enemies in a room may carry a tome you can see. Kill the carrier to take it. A room can offer something without using up a door, and it makes special enemies worth hunting." },
          { id: "TF2", name: "Bosses give several", text: "After each boss you fill as many empty slots as you like from a big selection." },
          { id: "TF3", name: "Draft them all at the start", text: "Before the first room, you fill every slot from random hands." },
          { id: "TF4", name: "Buy them on the way", text: "A stall on the route sells tomes for the money you'd otherwise take home." }
        ] },
        { type: "choice", id: "TP", title: "What does a tome slot cost?", options: [
          { id: "TP1", name: "Cheaper in bulk", star: true, text: "1 slot for 1 point, 3 for 2 points, 6 for 4 points. Going all in on tomes leaves enough for a weapon, gear and one or two more things." },
          { id: "TP2", name: "Always 1 point each", text: "Simple, but six slots eat more than half your loadout." },
          { id: "TP3", name: "Everyone gets two free", text: "Then 1 point each. Safer for new players, but a build with no tomes gives something up." }
        ] },
        { type: "list", id: "tomesmore", title: "Ways past six", items: [
          { id: "TX1", name: "Graduation", tier: "Endgame", star: true, text: "A tome at level 8 with both inscriptions is finished. It leaves its slot, and you keep its base effect for the rest of the run." },
          { id: "TX2", name: "Walking Shelf", tier: "Wildcard", star: true, text: "Three more tome slots, up to nine. Your weapon loses two of its five places." },
          { id: "TX3", name: "Binding", tier: "Workbench", star: true, text: "Fuse two level 8 tomes into one slot. You keep both base effects and choose two of their inscriptions." },
          { id: "TX4", name: "Cursed slot", tier: "Cursed door", star: true, text: "One more slot, as many times as you dare. Each costs 10% of your max health." },
          { id: "TX5", name: "Seventh Seal", tier: "Relic", text: "Bring it home alive and you can always buy a seventh slot, for 2 points." },
          { id: "TX6", name: "Loose pages", tier: "Always", text: "A tome with no slot still works at half strength until the next boss, then it's gone." },
          { id: "TX7", name: "Endless shelf", tier: "Endless", text: "One more slot for every boss in endless mode." }
        ] },
        { type: "list", id: "points", title: "Keeping every build affordable", items: [
          { id: "BP1", name: "The rule of six", star: true, text: "The heart of any build must cost 6 points or less, so 4 are always free. We check each new item against this." },
          { id: "BP2", name: "Nothing is loadout-only", star: true, text: "Anything a build depends on can also be found in a run. Points buy certainty, never access." },
          { id: "BP3", name: "Paid to give up", star: true, text: "Leaving a whole category empty gives something back. No gear: +10% base speed. No perks: one free ban." },
          { id: "BP4", name: "Points 11 and 12", text: "Unlocked after winning. Each one comes with a handicap you choose." }
        ] },
        { type: "loadouts", id: "loadouts", title: "Does it hold up?", intro: "Four extreme builds using bulk slot prices. All fit in 10 points.", items: [
          { name: "The Shelf", note: "Nine tomes", rows: [["Katana", 1], ["6 tome slots", 4], ["Wildcard: Walking Shelf", 1], ["Falcon in the first slot", 1], ["Dash", 2], ["Perk: Early Bird", 1]] },
          { name: "The Pilot", note: "All movement", rows: [["Gauntlets", 1], ["Wildcard: Two Gears", 1], ["Double jump", 2], ["Dash", 2], ["3 tome slots", 2], ["Perk: Soft Landing", 1], ["Perk: Light Bag", 1]] },
          { name: "The Mutant", note: "Chasing one mutation", rows: [["Shotgun", 1], ["Catalyst", 3], ["Starting part: Reverse Choke", 2], ["Wildcard: Gunsmith", 1], ["1 tome slot", 1], ["Hook", 2]] },
          { name: "The Gambler", note: "Leaves 4 points for rerolls", rows: [["War hammer", 1], ["Skates", 2], ["3 tome slots", 2], ["Wildcard: All In", 1], ["4 rerolls", 4]] }
        ] }
      ]
    },

    {
      id: "unlock", nav: "Unlocks", title: "Earn it, then buy it",
      intro: "Doing something in a run puts it on sale. Money buys it. You always know the next goal, and nothing appears before you've met the thing it changes.",
      blocks: [
        { type: "list", id: "unlocks", title: "The first unlocks", layout: "table", cols: ["Do this", "This goes on sale"], items: [
          { id: "UL1", name: "Gear", f: ["Reach the first boss.", "The gear slot, with Dash. It's cheap, so everyone has it by run 2 or 3."] },
          { id: "UL2", name: "Perks", f: ["Beat the first boss.", "The perk slots and three perks."] },
          { id: "UL3", name: "Tome slots", f: ["Get any tome to level 8.", "Three slots, and starting with a tome you've used."] },
          { id: "UL4", name: "Starting parts", f: ["Fill every open place on a weapon.", "Starting a run with a part you've found."] },
          { id: "UL5", name: "Exit perks", f: ["Leave through an exit with money.", "Insurance and Light Bag."] },
          { id: "UL6", name: "Wildcards", f: ["Beat the second boss.", "The wildcard slot and two wildcards."] },
          { id: "UL7", name: "Recipe book", f: ["Find a mutation bench.", "The book, then the Catalyst."] },
          { id: "UL8", name: "Chosen difficulty", f: ["Win once.", "Handicaps, and endless mode for free."] }
        ] },
        { type: "choice", id: "PO", title: "How many points does a new player have?", options: [
          { id: "PO1", name: "All 10 from the start", star: true, text: "There's little to spend them on at first, and unspent points become rerolls. New players get extra help without being told." },
          { id: "PO2", name: "Grows from 4 to 10", text: "Clear sense of growth, but early runs feel tight." }
        ] }
      ]
    },

    {
      id: "enemies", nav: "Enemies", title: "The crowd",
      intro: "The bulk of every room is made of these: simple, readable and satisfying to kill in large numbers. In a room of 65, only two to four enemies would be special.",
      blocks: [
        { type: "list", id: "normals", title: "Normal enemies", layout: "table", cols: ["How it behaves", "Why it's fun to kill"], items: [
          { id: "EN1", name: "Reveller", star: true, f: ["Walks at you and claws. More than half of any room.", "Falls apart differently depending on where you hit."] },
          { id: "EN2", name: "Sprinter", star: true, f: ["Runs in a straight line and dies to anything.", "Comes in rows, made for a single shot."] },
          { id: "EN3", name: "Spitter", star: true, f: ["Stands still and lobs slow, glowing shots.", "The shots hurt other enemies too."] },
          { id: "EN4", name: "Big Head", star: true, f: ["Slow, with a giant papier-mâché head that soaks up damage.", "The best thing in the game to bounce on."] },
          { id: "EN5", name: "Crawler", f: ["Half a body. Low, quiet and hard to see.", "Sliding kills it."] },
          { id: "EN6", name: "Stilt walker", f: ["Tall and thin, and hits from above.", "Cut the legs and it crushes whoever is below."] },
          { id: "EN7", name: "Thrower", f: ["Throws bottles, and then its own limbs.", "Kill it mid-throw and it blows up."] },
          { id: "EN8", name: "Knot", f: ["Three revellers grown together.", "Splits into three when it dies: more kills, more time."] }
        ] },
        { type: "choice", id: "GO", title: "How far does the gore go?", q: "You set it to the maximum. This decides whether it's decoration or part of the game.", options: [
          { id: "GO1", name: "Gore you can use", star: true, text: "Blood makes floors slippery, so you slide further. Bodies can be ground up, thrown or jumped from. The messier the room, the faster you are." },
          { id: "GO2", name: "Everywhere, but only visual", text: "Everything comes apart and it all stays, with no effect on play." },
          { id: "GO3", name: "Gore heals", text: "Being close when something bursts heals you, like Ultrakill. It works, but it's their signature." }
        ] }
      ]
    }
  ],

  bench: {
    places: [
      ["Muzzle", ["SG1", "SG2"]], ["Barrel", ["SG3", "SG4"]], ["Action", ["SG5", "SG6"]], ["Stock", ["SG7", "SG8"]], ["Underside", ["SG9", "SG10"]]
    ],
    shapes: ["Drum", "Stub", "Belt", "Twin", "Tube"],
    loads: ["Ember", "Spark", "Magnet", "Quake", "Leech", "Rot", "Confetti"],
    react: {
      "Drum+Ember": ["Slow Roast", "Fires never go out while you keep shooting."],
      "Drum+Spark": ["Power Line", "Each hit from the same magazine adds one more jump."],
      "Drum+Magnet": ["Black Hole", "The last quarter of the magazine drags the whole room to one point."],
      "Drum+Quake": ["Riot", "Shoves add up until enemies are stuck to the walls."],
      "Drum+Leech": ["Long Drink", "Emptying the whole magazine heals you past your maximum."],
      "Drum+Rot": ["Plague", "Rot spreads to anyone who touches a sick enemy."],
      "Drum+Confetti": ["Grand Finale", "The last shell makes every cloud of paper in the room cut again."],
      "Stub+Ember": ["Matchbox", "Each reload sets fire to everything next to you."],
      "Stub+Spark": ["Static", "Each reload charges the next shot with a lightning bolt."],
      "Stub+Magnet": ["Yank", "The first shot pulls the target right up to you."],
      "Stub+Quake": ["Door Knock", "The first shot turns the target into a projectile."],
      "Stub+Leech": ["Sip", "Reloading next to an enemy heals you."],
      "Stub+Rot": ["Fresh Wound", "Rot from the first shot grows three times as fast."],
      "Stub+Confetti": ["Surprise", "Each reload throws a ring of razor paper around you."],
      "Belt+Ember": ["Furnace", "Heat doesn't stop you. The hotter the gun, the bigger the fire."],
      "Belt+Spark": ["Overload", "Overheating lets out a storm of lightning."],
      "Belt+Magnet": ["Vortex", "Enemies float for as long as you keep firing."],
      "Belt+Quake": ["Jackhammer", "Constant fire keeps pushing everything back, you included."],
      "Belt+Leech": ["Transfusion", "Healing cools the gun."],
      "Belt+Rot": ["Compost", "Bodies that burst nearby cool the gun."],
      "Belt+Confetti": ["Ticker Tape", "Constant fire leaves a curtain of paper that cuts whoever crosses it."],
      "Twin+Ember": ["Backburn", "The first shot lights them and the second sets it off."],
      "Twin+Spark": ["Bridge", "Lightning runs between the two hits."],
      "Twin+Magnet": ["Collision", "The two enemies you hit slam into each other."],
      "Twin+Quake": ["One-Two", "The first shot lifts, the second spikes them down."],
      "Twin+Leech": ["Double Dose", "Hitting two different enemies heals twice as much."],
      "Twin+Rot": ["Second Opinion", "The second shot bursts the rot the first one planted."],
      "Twin+Confetti": ["Crossfire", "The two clouds fly at each other and shred what's between."],
      "Tube+Ember": ["Stoker", "Every shell you load feeds the fires already burning."],
      "Tube+Spark": ["Live Feed", "Loading a shell shocks whoever is closest."],
      "Tube+Magnet": ["Undertow", "Every shell you load drags everyone a step closer."],
      "Tube+Quake": ["Knock Knock", "Load one shell between shots and the next shove doubles."],
      "Tube+Leech": ["Drip", "Loading a shell near a body heals you a little."],
      "Tube+Rot": ["Bedside Manner", "Every shell you load makes all rot in the room worse."],
      "Tube+Confetti": ["Party Popper", "Shells loaded in the air burst into razor paper below you."]
    }
  }
};
if (typeof module !== "undefined") module.exports = BOARD;
