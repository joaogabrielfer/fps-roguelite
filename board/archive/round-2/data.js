// Single source for the board (index.html) and for ../IDEAS.md (run: node build.mjs).
// Keep IDs stable: saved picks and reports refer to them.
var BOARD = {
  round: 2,

  agreed: [
    ["First version", "One map, one run. New maps and Hades-style discovery come later."],
    ["Movement", "Height becomes speed and speed becomes height. Slide, jump and slam, with soft speed cap, slopes, enemy bounces and simple air control."],
    ["Movement gear", "10 pieces at launch, each with a small passive bonus so none is the obvious best. Wall kick is gear, not a base move."],
    ["Maps", "Ultrakill-style levels, mixed with more open stretches and maybe some open maps."],
    ["Progress in a run", "You get stronger by killing more. Kills are never graded."],
    ["Weapon", "One per run. Parts belong to one weapon, magazines are shared by its whole family, and every change shows on the model."],
    ["Magazines", "One upgrade affects every shot in the magazine. No planning which bullet comes next."],
    ["Mutations", "Late game, very strong, unlocked between runs and needing something equipped."],
    ["Tomes", "They level by doing the thing they are about. The base effect grows with level, and each has 2 slots for rarer upgrades without levels."],
    ["Few or many tomes", "Your loadout decides. Few tomes means better odds for the upgrade you want."],
    ["Doors", "They show their reward before you enter, as in Hades, with more kinds of reward."],
    ["Money", "Feeds progress between runs. Losing keeps only part of it, and pushing on risks it."],
    ["Loadout", "10 points and everything costs. Wildcards, bans, upgrade packs, and leftover points become rerolls. Unlocked slowly."],
    ["Weapon mastery", "Some items only unlock by doing specific things."],
    ["Healing", "Health comes from aggression, never from backing off."]
  ],

  dropped: [
    "score, multipliers and kill styles",
    "choosing the order of individual rounds",
    "the living weapons, debt casino, deadly TV show and dead god worlds"
  ],

  sections: [
    {
      id: "world", nav: "World and mood", title: "Seven new worlds",
      intro: "Each one had to explain four things the game already needs: a clock, a weapon that keeps changing, money you can lose, and maps that can vary. Wear one and the whole board changes with it.",
      blocks: [
        { type: "worlds", id: "worlds", title: "Worlds", items: [
          { id: "N5", key: "strip", name: "Strip crew", star: true,
            pitch: "Heavens go out of date. When people stop believing in one, a demolition crew is sent to knock it down. You are the crew.",
            facts: [["Clock", "You set the charges when you walk in. They go off in 20 minutes."], ["Weapon", "Power tools, bolted together on the job with whatever the place is made of."], ["Money", "Gold leaf, marble and copper you strip from the walls. You only sell what you carry out."], ["First map", "A marble paradise with half its columns already gone."], ["Later maps", "Any afterlife ever imagined: feast halls, reed fields, a cloud suburb, an arcade heaven."], ["Enemies", "Caretakers, saints and doormen who refuse to leave."]],
            materials: ["Hi-vis orange", "Cracked marble", "Gold leaf", "Hazard tape", "Dust in floodlights"],
            refs: ["Piranesi's imaginary prisons", "Building site signage", "Baroque church ceilings", "Hades, for how gods can be funny"],
            sound: "Jackhammer rhythms under a church organ" },
          { id: "N6", key: "storm", name: "Storm looters",
            pitch: "A hurricane that never ended carries a whole town in the air. You jump in to rob it.",
            facts: [["Clock", "The eye is closing. When the wall reaches you, it's over."], ["Weapon", "Built from debris: mailboxes, engine blocks, road signs."], ["Money", "Safes, jewellery, televisions. Leaving means jumping out with your bag."], ["First map", "A suburban street in orbit: houses, a bridge, a bus, all turning."], ["Later maps", "The harbour, the airport, the zoo."], ["Enemies", "Other looters who stayed too long, and the weather itself."]],
            materials: ["Tornado green", "Wet asphalt", "Peeling siding", "Sodium light", "Torn tarpaulin"],
            refs: ["Twister (1996)", "Storm chaser footage", "Just Cause, for sheer altitude", "Emergency broadcast screens"],
            sound: "Breakbeats, wind, and a warning siren in key" },
          { id: "N7", key: "lost", name: "Lost property",
            pitch: "Everything ever lost ends up in one endless depot. You work the night shift, and tonight it's being cleared out.",
            facts: [["Clock", "Closing time. The lights go off aisle by aisle."], ["Weapon", "A shotgun with a trombone slide, an umbrella and someone's chandelier."], ["Money", "Claim tickets. You keep what gets past the front desk."], ["First map", "Shelves tall as cathedrals, with conveyor belts as roads."], ["Later maps", "Lost luggage, lost pets, lost cities, lost years."], ["Enemies", "Things that were lost on purpose."]],
            materials: ["Filing-cabinet green", "Paper tags", "Lilac carpet", "Brass keys", "Fluorescent tubes"],
            refs: ["Brazil (1985)", "Control, for the strange office", "Airport baggage halls", "I Spy picture books"],
            sound: "Lift music that slowly turns into drum and bass" },
          { id: "N8", key: "library", name: "The burning library",
            pitch: "This library holds every book nobody finished writing, and it's on fire. You go in to save the good ones.",
            facts: [["Clock", "The fire climbs one floor at a time."], ["Weapon", "Each part comes from a different genre: a western barrel, a space-opera magazine."], ["Money", "Rescued pages. Anything you drop burns."], ["First map", "The reading room, where shelves fall and become ramps."], ["Later maps", "Each wing is a genre: horror, noir, fairy tale, war."], ["Enemies", "Characters whose endings were never written, and they blame you."]],
            materials: ["Oxblood leather", "Burning paper edge", "Brass ladder", "Wet ink", "Ember light"],
            refs: ["Borges, The Library of Babel", "The Name of the Rose", "Gustave Doré engravings", "Alan Wake 2, for stories breaking in"],
            sound: "Frantic strings over distorted kicks" },
          { id: "N9", key: "carnival", name: "Carnival without end",
            pitch: "One city's carnival never stopped. The floats grew, the masks stuck to the faces, and the party eats whoever slows down.",
            facts: [["Clock", "Dawn. If the sun rises while you're inside, you join the parade."], ["Weapon", "Costume work: feathers, brass horns, fireworks, papier-mâché."], ["Money", "Jewels pulled from the floats."], ["First map", "A parade avenue where the arenas are moving floats."], ["Later maps", "The beach, the hillside, the costume warehouse, the drowned block."], ["Enemies", "Giant puppets, masked dancers, a drum line that attacks in time."]],
            materials: ["Wet confetti", "Papier-mâché", "Sequins", "Trumpet brass", "Firework smoke"],
            refs: ["The giant puppets of Olinda", "J. Borges woodcuts", "Black Orpheus (1959)", "Sunset Overdrive, for joyful colour"],
            sound: "Full samba drum line pushed to 170 bpm" },
          { id: "N10", key: "spring", name: "Twenty-minute spring",
            pitch: "A plant the size of a city blooms once in a lifetime, for twenty minutes. Everything alive wants the pollen, and so do you.",
            facts: [["Clock", "The bloom: bud, flower, fruit, rot. The map changes at each stage."], ["Weapon", "Grafted. Branches, thorns and pods grow out of the gun."], ["Money", "Seeds. You plant them at home, so your hub is a garden that grows."], ["First map", "Inside the flower: petals as ramps, stems as rails."], ["Later maps", "Other species: a fungus, a tidal kelp, a cactus that blooms at night."], ["Enemies", "Pollinators, parasites, rival gardeners."]],
            materials: ["Petal skin", "Greenhouse iron", "Pollen haze", "Sap", "Rotting fruit"],
            refs: ["Annihilation (2018)", "Ernst Haeckel's plates", "Pikmin, for scale", "Time-lapse flower footage"],
            sound: "Bright, sticky techno that decays as the flower does" },
          { id: "N11", key: "fall", name: "The long fall",
            pitch: "Someone pushed a skyscraper off the edge of the world. It lands in twenty minutes. There's a lot of good stuff inside.",
            facts: [["Clock", "Look out of any window: the ground is getting closer."], ["Weapon", "Office and rooftop hardware, bolted together in free fall."], ["Money", "Vaults and penthouses. Your exit is a parachute, and heavy bags fall faster."], ["First map", "The tower itself, tilting as it falls, so walls become floors."], ["Later maps", "A falling ship, a falling train, a falling city block."], ["Enemies", "Tenants, security, and people who have made peace with it."]],
            materials: ["Open sky", "Mirror glass", "Office carpet", "Parachute red", "Loose paper"],
            refs: ["High-Rise (2015)", "Mirror's Edge, for clean colour", "Skydiving footage", "Portal, for falling as a tool"],
            sound: "Fast, airy jungle with a bass note that keeps rising" }
        ] },
        { type: "mood", id: "mood" },
        { type: "choice", id: "RS", title: "How should it look?", q: "These are the same scene from the world you're wearing, drawn five ways.", visual: "styles", options: [
          { id: "RS1", name: "Flat and bold", text: "Clean shapes, big colour. Easiest to read at speed.", star: true },
          { id: "RS2", name: "Crunchy retro", text: "Low resolution and dithering, late-90s 3D." },
          { id: "RS3", name: "Ink outline", text: "Heavy black lines, comic-book shadows." },
          { id: "RS4", name: "Printed", text: "Halftone dots and misaligned ink, like a cheap poster." },
          { id: "RS5", name: "Bad tape", text: "Colour bleed, scanlines and noise." }
        ] },
        { type: "sliders", id: "sliders", title: "Tune the mood", items: [
          { id: "V1", name: "Tone", left: "Deadpan serious", right: "Openly silly" },
          { id: "V2", name: "Light", left: "Dark", right: "Bright" },
          { id: "V3", name: "Surfaces", left: "Clean", right: "Filthy" },
          { id: "V4", name: "Shapes", left: "Sleek", right: "Chunky" },
          { id: "V5", name: "Gore", left: "None", right: "Everywhere" },
          { id: "V6", name: "Story", left: "Barely there", right: "As much as Hades" }
        ] }
      ]
    },

    {
      id: "gear", nav: "Movement gear", title: "Twenty pieces of gear, ten survive",
      intro: "G1 to G10 are from last round and G11 to G20 are new. Every piece has a passive bonus that works even when you never press the button. The stronger the button, the smaller the bonus.",
      blocks: [
        { type: "list", id: "gear", title: "Gear", limit: 10, layout: "table", cols: ["Easy use", "Mastery use", "Passive bonus"], items: [
          { id: "G1", name: "Hook", f: ["Pull yourself to a point.", "Let go at the bottom of the swing to keep the speed.", "+5% air control"] },
          { id: "G2", name: "Dash", f: ["Quick burst that dodges damage.", "Dash during a slam to turn the whole fall sideways.", "+5% base speed"] },
          { id: "G3", name: "Double jump", f: ["A second jump.", "Enemy bounces give it back, so you may never land.", "+10% jump height"] },
          { id: "G4", name: "Blast boots", f: ["An explosion under your feet.", "Launch yourself and a crowd together, then shoot them in the air.", "Your own explosions hurt you 50% less"] },
          { id: "G5", name: "Skates", f: ["Almost no friction on the ground.", "Endless speed for anyone who can steer it.", "+10% reload speed while sliding"] },
          { id: "G6", name: "Anchor", f: ["Drop a point, press again to snap back to it.", "You keep your speed on return, so you can loop through a fight.", "+15% max health"] },
          { id: "G7", name: "Glider", f: ["Fall slowly.", "Dive for speed, pull up for height.", "+10% damage from the air"] },
          { id: "G8", name: "Rail thrower", f: ["Place a short rail and grind it.", "Draw your own route through the arena.", "+20% slide length"] },
          { id: "G9", name: "Gravity flip", f: ["Fall towards the ceiling for 2 s.", "Slam up, flip back, slam down with double the fall.", "+10% slam speed"] },
          { id: "G10", name: "Springboard", f: ["Throw down a bounce pad.", "Enemies bounce too, right into your aim.", "+10% damage to airborne enemies"] },
          { id: "G11", isNew: true, name: "Wall claws", f: ["Kick off walls, or hang for a second.", "Alternate between two walls to climb without losing speed.", "+10% base speed"] },
          { id: "G12", isNew: true, name: "Trade places", f: ["Swap positions with the enemy you aim at.", "You also swap speeds. Leave them flying at a wall.", "+15% pickup range"] },
          { id: "G13", isNew: true, name: "Burrow", f: ["A slam takes you under the floor for a moment.", "Steer underground and burst out below a crowd.", "+15% slam area"] },
          { id: "G14", isNew: true, name: "Bungee", f: ["Tie yourself to a point with elastic.", "Run away from it, then let it fire you back like a slingshot.", "+10% air control"] },
          { id: "G15", isNew: true, name: "Ghost step", f: ["Slide through enemies.", "Above a certain speed, thin walls count too.", "+10% slide speed"] },
          { id: "G16", isNew: true, name: "Freeze frame", f: ["Stop dead in the air for a second.", "Your speed is saved, and released wherever you look.", "+10% reload speed"] },
          { id: "G17", isNew: true, name: "Sail", f: ["Open it and any push moves you twice as far.", "Ride enemy explosions across the map.", "+20% push from your own weapon"] },
          { id: "G18", isNew: true, name: "Sled", f: ["Grab a weak enemy and ride it like a sled.", "Jump off and it becomes a projectile at your speed.", "+10% max health"] },
          { id: "G19", isNew: true, name: "Twin doors", f: ["Place two linked doors.", "Put one below you and fall forever, gaining speed.", "Gear recharges 15% faster"] },
          { id: "G20", isNew: true, name: "Pogo", f: ["Hold jump to keep bouncing.", "Each bounce on an enemy goes higher, up to three.", "+15% jump height"] }
        ] },
        { type: "list", id: "balance", title: "Rules against a fixed best build", items: [
          { id: "BR1", name: "Strong button, small bonus", text: "Applies to gear, perks and weapon variants. Weak-looking items get the best passives, so they earn a place in odd builds.", star: true },
          { id: "BR2", name: "Nothing is good alone", text: "The biggest effects always need a second item. The question becomes what it goes with, not whether it's good.", star: true },
          { id: "BR3", name: "Fresh crate", text: "Weapons and gear you haven't used lately earn extra money until you win with them.", star: true },
          { id: "BR4", name: "Rotating discount", text: "Each day, a few loadout items cost 1 point less." }
        ] }
      ]
    },

    {
      id: "run", nav: "The run", title: "Time instead of score",
      intro: "With no score, killing faster is the whole reward: more kills in the same time means more levels. That makes good movement pay off without grading anyone. All five clocks below can be tested in the same grey room by swapping the rules.",
      blocks: [
        { type: "choice", id: "TM", title: "What does the clock do?", q: "Pick a favourite, or none if you want to feel them first.", options: [
          { id: "TM1", name: "One clock for the whole run", star: true, text: "You have about 20 minutes, and enemies get harder every minute. Move on quickly to reach more doors, or stay and farm. At zero, the boss comes to you wherever you are. Works in tight arenas and open maps alike." },
          { id: "TM2", name: "A clock in each room", text: "75 seconds per arena. Enemies return as fast as you kill them. When time ends, the doors open. The cheapest to build, so a good first test." },
          { id: "TM3", name: "Kills buy time", text: "The clock always drains and each kill gives seconds back. The most intense, but a weak build collapses quickly." },
          { id: "TM4", name: "Something is chasing you", text: "The level is being eaten behind you. Your lead is your time to loot. Exciting, but it discourages exploring." },
          { id: "TM5", name: "Beat the room fast", text: "Fixed enemies. Finish under 40 s for three rewards, under 70 s for two, otherwise one. The most like Ultrakill, but rewards those who already play well." }
        ] },
        { type: "choice", id: "MP", title: "What shape is the first map?", options: [
          { id: "MP1", name: "Chain with open pockets", star: true, text: "Six to eight closed arenas joined by movement routes, with two wide-open areas in the middle to farm in." },
          { id: "MP2", name: "Open centre", text: "One big arena with sealed rooms around the edge. You return to the centre between each, and it gets worse every time." },
          { id: "MP3", name: "Straight down", text: "A vertical shaft. Each arena is a floor and slamming through it takes you to the next." },
          { id: "MP4", name: "Three laps", text: "The same loop three times. Each lap it's more broken and new routes open, so you master one place." }
        ] },
        { type: "choice", id: "LV", title: "What does the steady level-up give?", q: "Kills fill a bar. This is the flat growth under the special rewards.", options: [
          { id: "LV1", name: "Automatic", star: true, text: "Each level improves your weapon's basic numbers on the spot, with a sound and a flash and no menu. You choose the focus in your loadout: damage, speed or handling." },
          { id: "LV2", name: "Saved for the door", text: "Levels pile up during the fight and you spend them all at the next door." },
          { id: "LV3", name: "Grab one of three", text: "Three orbs appear at different heights. You take one by flying through it. No menu, and it tests movement." }
        ] },
        { type: "list", id: "doors", title: "What can be behind a door?", intro: "In open areas the same rewards sit on visible landmarks. Touch one, and a timed fight starts around it.", items: [
          { id: "D1", name: "Part", text: "Choose 1 of 3 for your weapon." },
          { id: "D2", name: "Magazine", text: "A new shape or a new load." },
          { id: "D3", name: "Tome", text: "Choose 1 of 3, if you have a free slot." },
          { id: "D4", name: "Inscription", text: "A rare upgrade for a tome you already hold." },
          { id: "D5", name: "Training", text: "Two levels for one tome." },
          { id: "D6", name: "Gear upgrade", text: "A twist for your movement gear, such as a second hook charge." },
          { id: "D7", name: "Vault", text: "Only money, and a lot of it." },
          { id: "D8", name: "Workbench", text: "Swap, copy or fuse parts." },
          { id: "D9", name: "Course", text: "No enemies. A movement route against the clock, with better prizes for faster times." },
          { id: "D10", name: "Double door", text: "A miniboss guarding two rewards." },
          { id: "D11", name: "Cursed door", text: "A great reward with a handicap until the next boss." },
          { id: "D12", name: "Unmarked door", text: "Could be anything, including something found nowhere else." }
        ] },
        { type: "list", id: "runextras", title: "Run rules from last round, adjusted", items: [
          { id: "R5", name: "About 20 minutes", text: "Three acts with a boss each.", star: true },
          { id: "R6", name: "Menus only at doors", text: "Special rewards wait at the door. In open areas, landmarks stop the enemies while you choose.", star: true },
          { id: "R9", name: "Skip a room", text: "Walk past a reward to save time, and get a small bonus on the next one." },
          { id: "R11", name: "Endless after winning", text: "Keep going to see how far the build gets." }
        ] }
      ]
    },

    {
      id: "weapon", nav: "Weapons", title: "The workbench",
      intro: "Build a shotgun. Parts are unique to it and take 3 slots. The magazine is shared with every gun and is made of a shape and a load, and each pairing behaves differently.",
      blocks: [
        { type: "bench", id: "bench" },
        { type: "choice", id: "MG", title: "How should magazines work?", q: "In all of these, every shot in the magazine is the same.", options: [
          { id: "MG1", name: "Shape plus load", star: true, text: "One slot for how it feeds (drum, belt) and one for what it does (fire, magnet). 4 shapes and 5 loads already give 20 behaviours, and you can see both on the gun. This is what the bench uses." },
          { id: "MG2", name: "One magazine", text: "A single slot. Finding the same one again levels it up. The simplest, with fewer surprises." },
          { id: "MG3", name: "Two loads, mixed", text: "No shapes. Any two loads combine into a named reaction. More chemistry, less change in how the gun feels." },
          { id: "MG4", name: "Alternate on reload", text: "You carry two magazines and each reload switches. The first sets enemies up, the second finishes them. A little rhythm, no planning." },
          { id: "MG5", name: "Stack everything", text: "No limit. Every magazine you find adds its effect. The most like Vampire Survivors, and the messiest." }
        ] },
        { type: "list", id: "shapes", title: "Shapes", intro: "Melee weapons get a blade version of each.", layout: "table", cols: ["On a gun", "On a blade"], items: [
          { id: "MS1", name: "Drum", f: ["Twice the ammo, slower reload.", "Greatblade: longer reach, slower swing."] },
          { id: "MS2", name: "Stub", f: ["Tiny magazine, near-instant reload, strong first shot.", "Short blade: very fast, strong first cut."] },
          { id: "MS3", name: "Belt", f: ["Never reloads, but overheats.", "Chain blade: the combo never ends, but overheats."] },
          { id: "MS4", name: "Twin", f: ["Fires two shots at a time.", "Split blade: every cut lands twice."] }
        ] },
        { type: "list", id: "loads", title: "Loads", items: [
          { id: "ML1", name: "Ember", text: "Burns, and the fire spreads." },
          { id: "ML2", name: "Spark", text: "Jumps to nearby enemies." },
          { id: "ML3", name: "Magnet", text: "Pulls enemies towards the hit." },
          { id: "ML4", name: "Quake", text: "Shoves, and hitting a wall hurts them." },
          { id: "ML5", name: "Leech", text: "Heals you when you hit from close range." }
        ] },
        { type: "list", id: "weapons", title: "Weapon roster", intro: "Each has its own link to movement. Keep the ones you'd most want to play, and the top three become the first version.", layout: "weapons", items: [
          { id: "A1", name: "Shotgun", star: true, link: "Recoil", parts: "Kickback pushes you with every shot. Both Barrels fires everything at once. Reverse Choke pulls you to the target." },
          { id: "A2", name: "Katana", star: true, link: "Lunges", parts: "Falling Star dashes into enemies from the air. Return to Sender reflects shots. Quiet Blade grows the longer you wait." },
          { id: "A3", name: "Revolver", link: "Slide aiming", parts: "Dead Eye slows time while you slide. Fan the Hammer empties it in a second. Trick Shot bounces misses to a target." },
          { id: "A4", name: "Nailgun", link: "Builds terrain", parts: "Pin nails enemies to walls. Ladder makes nails climbable. Recall brings every nail flying back." },
          { id: "A5", name: "Rocket launcher", link: "Rocket jumps", parts: "Rodeo lets you ride a rocket. Cluster splits in the air. Soft Shell pushes you with no damage." },
          { id: "A6", name: "Bow", link: "Speed charges it", parts: "Zipline flies you to the arrow. Rain turns high shots into volleys. Heavy Draw adds your speed to damage." },
          { id: "A7", name: "Railgun", link: "One huge kick", parts: "Slingshot launches you backwards. Needle refunds kills. Charged Slide charges only while sliding." },
          { id: "A8", name: "Gauntlets", link: "Enemies as projectiles", parts: "Uppercut takes you both up. Bowling makes punched enemies kill others. Clap adds a shockwave to slams." },
          { id: "A9", name: "War hammer", link: "Fall height is damage", parts: "Meteor removes the limit on slam damage. Pole Vault launches you off the floor. Aftershock keeps the ground breaking." },
          { id: "A10", name: "Saw launcher", link: "Pulls you along", parts: "Grinder rides walls on the blade. Yo-yo brings blades back. Lawnmower leaves blades behind your slide." },
          { id: "A11", name: "Throwing knives", star: true, link: "Teleports", parts: "Swap teleports you to a knife. Puppet trades places with a stabbed enemy. Fan throws the whole hand." },
          { id: "A12", name: "Chain scythe", link: "Swinging", parts: "Orbit swings you around an enemy. Harvest finishes weak ones after a full circle. Drag trails enemies behind you." },
          { id: "A13", name: "Minigun", link: "Hover", parts: "Downdraft holds you up while firing down. Spin Cycle turns speed into fire rate. Meltdown makes overheating explode." },
          { id: "A14", name: "Flamethrower", link: "Jetpack", parts: "Afterburner pushes you. Trail sets fire to your slide. Backdraft inhales the fire and lets it go." },
          { id: "A15", name: "Disc", link: "Catch and throw", parts: "Hot Potato grows with each catch. Platform lets you jump off it. Orbiters circle you when you miss a catch." },
          { id: "A16", name: "Cannon", link: "You are the ammo", parts: "Human Shell fires you. Passenger loads an enemy. Chain Shot ties enemies together." }
        ] },
        { type: "choice", id: "MU", title: "How do you reach a mutation?", options: [
          { id: "MU1", name: "Recipe, catalyst, bench", star: true, text: "Find the recipe page in a run. Equip a Catalyst in your loadout for 3 points. Collect the right parts, and mutate at a bench in act 3. Every step is a commitment, which is why it can be so strong." },
          { id: "MU2", name: "Only past the exit", text: "Mutation benches exist only after the last safe exit, so you must already be risking your money." },
          { id: "MU3", name: "Mastery prize", text: "Finish every challenge for a weapon to unlock its one mutation, then equip it for 4 points." },
          { id: "MU4", name: "Pure discovery", text: "Nothing hints at them. The right combination just transforms, and the book records it." }
        ] },
        { type: "list", id: "mutations", title: "Mutations to react to", items: [
          { id: "MX1", name: "Helicopter", text: "Shotgun with Kickback, Both Barrels and a Drum. The gun spins above your head, holds you up and hits everything below." },
          { id: "MX2", name: "Event Horizon", text: "Shotgun with Reverse Choke and Magnet. One shell, and the room folds into a point." },
          { id: "MX3", name: "Constellation", text: "Katana with Falling Star and a Split blade. Each airborne kill leaves a star. When you land, every line between them cuts." },
          { id: "MX4", name: "Power Grid", text: "Nailgun with Recall and Spark. Your nails join into live wires across the arena." },
          { id: "MX5", name: "Everywhere", text: "Knives with Swap and Quake. In one second, you appear and slam at every knife you've thrown." },
          { id: "MX6", name: "Full House", text: "Cannon with Passenger and Ember. Load five enemies and fire them all, burning." }
        ] }
      ]
    },

    {
      id: "tomes", nav: "Tomes", title: "Tomes that learn how you play",
      intro: "A tome has a level that grows by doing its thing, up to 8, and the base effect grows with it. It also has 2 inscription slots for rarer upgrades that have no level and do stranger things.",
      blocks: [
        { type: "odds", id: "odds" },
        { type: "choice", id: "TS", title: "How much is decided before the run?", options: [
          { id: "TS1", name: "Buy slots, start with some", star: true, text: "Each tome slot costs 1 point, from 0 to 6. For 1 more point, a slot starts with a tome you choose. The rest are found behind doors. The loadout gives you a direction and the run fills it in." },
          { id: "TS2", name: "Bring a shelf", text: "Choose 6 tomes before the run. Only those can appear, in random order." },
          { id: "TS3", name: "Draft at the start", text: "The first room offers three hands of two tomes. Pick one and build from there." },
          { id: "TS4", name: "One is yours", text: "Everyone starts with exactly one chosen tome. All others are found." }
        ] },
        { type: "list", id: "tomes", title: "Tomes", layout: "tomes", items: [
          { id: "T2", name: "Falcon", by: "Airborne kills", base: "Fall slower while shooting, from 10% to 80%.", ins: ["Kills in the air recharge your gear", "After 2 s in the air, your next shot does triple damage", "Airborne kills leave updrafts"] },
          { id: "T3", name: "Snake", by: "Kills while sliding", base: "Slides last longer, from 10% to 80%.", ins: ["Slide up walls", "Starting a slide shakes off fire and grabs", "Your slide leaves a poison trail"] },
          { id: "T4", name: "Comet", by: "Slam hits", base: "Bigger slam area, from 10% to 100%.", ins: ["Slams refill your magazine", "Slams open a pit that swallows weak enemies", "A second shockwave follows the first"] },
          { id: "T5", name: "Miser", by: "Money collected", base: "More damage for the money you're carrying.", ins: ["Money absorbs hits before health", "Your money grows 5% per door", "With an empty magazine, you fire coins"] },
          { id: "T6", name: "Gambler", by: "Critical hits", base: "Critical chance, from 3% to 24%.", ins: ["Crits can crit again", "The first shot on each enemy always crits", "Rewards may double, or vanish"] },
          { id: "T7", name: "Glass Heart", by: "Damage dealt below half health", base: "More damage the lower your health.", ins: ["The first hit in each room does nothing", "Getting hit explodes around you", "Always 1 health, always double damage"] },
          { id: "T8", name: "Butcher", by: "Kills within 3 m", base: "Close kills heal more.", ins: ["Healing can go over your maximum", "Weak enemies die at a touch", "Close kills pull the next enemy in"] },
          { id: "T9", name: "Metronome", by: "Perfect landings", base: "A perfect landing speeds up your weapon for a moment.", ins: ["Shots on the beat of the music hit twice", "Two perfect landings in a row recharge your gear", "Perfect landings stun nearby enemies"] },
          { id: "T10", name: "Undertaker", by: "Any kill", base: "Bodies explode, with a growing radius.", ins: ["Explosions set off other bodies", "Bodies you slide over give experience", "Every 20th body gets up and fights for you"] },
          { id: "T11", name: "Empty Hand", by: "Emptying magazines", base: "Faster reload, from 5% to 40%.", ins: ["The first shot after a reload fires twice", "Reloading in the air holds you there", "Throw the empty magazine as a grenade"] },
          { id: "T12", name: "Tailwind", by: "Distance covered at high speed", base: "Your speed adds to damage.", ins: ["Run through weak enemies to kill them", "At top speed, enemies aim worse", "Your wake drags pickups along"] },
          { id: "T13", name: "Mirror", by: "Its neighbour levelling up", base: "Copies the base effect of the tome on its left, from 20% to 60%.", ins: ["Also copies the one on its right", "Copies one inscription", "Its neighbour levels twice as fast"] }
        ] }
      ]
    },

    {
      id: "loadout", nav: "Loadout and perks", title: "Ten points",
      intro: "Agreed last round, so this is about the contents. With rounds gone, this is also where the deckbuilding lives: you choose which packs of upgrades can appear, ban what you don't want, and decide how many tomes share your luck.",
      blocks: [
        { type: "loadouts", id: "loadouts", items: [
          { name: "Skyhunter", note: "Has a clear plan", rows: [["Katana", 1], ["Hook", 2], ["Starting part: Falling Star", 2], ["Tome slot with Falcon", 2], ["Empty tome slot", 1], ["Perk: Second Wind", 2]] },
          { name: "Librarian", note: "Lets the run decide", rows: [["Revolver", 1], ["Dash", 2], ["Tome slot with Miser", 2], ["4 empty tome slots", 4], ["Perk: Window Shopper", 1]] },
          { name: "Purist", note: "No tomes, chasing a mutation", rows: [["Shotgun", 1], ["Blast boots", 2], ["Starting part: Kickback", 2], ["Catalyst", 3], ["Wildcard: Gunsmith", 1], ["Ban", 1]] }
        ] },
        { type: "list", id: "perks", title: "Perks", items: [
          { id: "P1", name: "Second Wind", cost: 2, text: "The first time you'd die, you get 5 seconds to make a kill and survive." },
          { id: "P2", name: "Soft Landing", cost: 1, text: "More generous timing for perfect landings." },
          { id: "P3", name: "Loan", cost: 1, text: "Start with money, and pay it back with interest after act 1." },
          { id: "P4", name: "Window Shopper", cost: 1, text: "Doors also show what the next room offers." },
          { id: "P5", name: "Collector", cost: 2, text: "The first part of each act offers 5 choices instead of 3." },
          { id: "P6", name: "Grudge", cost: 1, text: "The enemy type that last killed you gives double experience." },
          { id: "P7", name: "Showoff", cost: 2, text: "Enemies drop no health. Perfect landings heal you instead." },
          { id: "P8", name: "Early Bird", cost: 1, text: "The first door you open in each act has a second reward." },
          { id: "P9", name: "Insurance", cost: 1, text: "Keep 20% more of your money when you die." },
          { id: "P10", name: "Light Bag", cost: 1, text: "Move faster the less money you carry." }
        ] },
        { type: "list", id: "wildcards", title: "Wildcards", intro: "Each costs 1 point and breaks a rule.", items: [
          { id: "W1", name: "Two Gears", text: "Carry a second piece of movement gear." },
          { id: "W2", name: "Akimbo", text: "Two weapons that share 3 part slots." },
          { id: "W3", name: "Gunsmith", text: "A fourth part slot, but only 3 tome slots at most." },
          { id: "W4", name: "Deep Ink", text: "Tomes take 3 inscriptions, but you can hold only 2 tomes." },
          { id: "W5", name: "All In", text: "No safe exits, double money." }
        ] },
        { type: "choice", id: "ON", title: "How does the loadout open up for a new player?", options: [
          { id: "ON1", name: "One piece per run", star: true, text: "Run 1 is just a weapon. Then gear, perks, tome slots, wildcards and packs arrive one at a time over the first ten runs, each with a moment to try it. Points grow from 4 to 10 along the way." },
          { id: "ON2", name: "Ready-made kits", text: "Start with three complete loadouts. Editing them unlocks after a few runs." },
          { id: "ON3", name: "You buy the slots", text: "Money unlocks each category in the order you like." }
        ] }
      ]
    },

    {
      id: "meta", nav: "Between runs", title: "Money you can lose",
      intro: "Leaving early has to earn less per minute than pushing on. Otherwise the best strategy is to repeat the first act, and that's a boring game.",
      blocks: [
        { type: "choice", id: "EX", title: "How do you take the money out?", options: [
          { id: "EX1", name: "Exit after each boss", star: true, text: "Leave with everything, or continue for richer rooms. Die and you keep 30%. Three clear, tense decisions per run." },
          { id: "EX2", name: "Send part of it home", text: "Hidden drop points let you bank half of what you carry, but using one takes time and attracts enemies." },
          { id: "EX3", name: "Exits that close", text: "Several exits are open from the start and shut as the clock runs. Stay too long and only the last boss remains." },
          { id: "EX4", name: "It waits where you fell", text: "Die and your money stays in that room. Reach it on your next run and it's yours again." }
        ] },
        { type: "list", id: "metalist", title: "What the money and the runs feed", items: [
          { id: "H1", name: "Options over raw power", star: true, text: "Money unlocks new weapons, gear, tomes and packs. It never buys plain damage." },
          { id: "H3", name: "Weapon mastery", star: true, text: "Challenges such as 'kill 5 enemies in one airtime' unlock that weapon's strangest parts." },
          { id: "H7", name: "Recipe book", star: true, text: "An unlock of its own. Before you have it, mutations are only rumours." },
          { id: "H9", name: "Relics", star: true, text: "Rare finds that only count if you get out alive. They open new maps and story." },
          { id: "H4", name: "Hub as playground", star: true, text: "Ramps, rails and dummies to practise on, with secrets for good movement." },
          { id: "H5", name: "Time trials", text: "Race your own ghost through the hub." },
          { id: "H6", name: "Chosen difficulty", text: "After a win, add handicaps for better rewards." },
          { id: "H8", name: "Daily run", text: "The same seed and loadout for everyone." },
          { id: "H10", name: "Regulars", text: "Characters who come back, remember your runs and ask for odd things." }
        ] }
      ]
    },

    {
      id: "enemies", nav: "Enemies and bosses", title: "Enemies ask a question",
      intro: "Each tests one thing about how you move, and each can be used against the others. Reworked without score.",
      blocks: [
        { type: "list", id: "enemies", title: "Enemies", layout: "table", cols: ["What it asks", "How you use it"], items: [
          { id: "E2", name: "Fodder", f: ["Nothing. They come in crowds.", "Experience, health and things to bounce on."] },
          { id: "E3", name: "Sniper", f: ["Can you break its line of sight?", "Its shots go through other enemies."] },
          { id: "E4", name: "Shield", f: ["Can you get above or behind it?", "The shield works as a ramp."] },
          { id: "E5", name: "Flyer", f: ["Can you reach it?", "A stepping stone that recharges your gear."] },
          { id: "E6", name: "Bomber", f: ["Can you leave in time?", "Kick it into the crowd."] },
          { id: "E7", name: "Leech", f: ["Can you slam? It holds on until you do.", "It bursts into health."] },
          { id: "E8", name: "Totem", f: ["Can you cross the arena? It protects the rest.", "Breaking it gives everyone near a burst of speed, you included."] },
          { id: "E12", isNew: true, name: "Collector", f: ["Can you catch it? It steals pickups and runs.", "Kill it to get everything back, plus what others dropped."] },
          { id: "E13", isNew: true, name: "Couple", f: ["Can you kill both within 2 seconds?", "A beam joins them, and it hurts other enemies."] }
        ] },
        { type: "list", id: "bosses", title: "Bosses", intro: "Each changes a rule, and you know which one is coming.", items: [
          { id: "BO1", name: "The Judge", text: "Forbids one thing at a time: no ground, no reloading, no standing still. Break the rule and it hits you." },
          { id: "BO2", name: "The Tide", text: "The floor rises and kills. The fight climbs with it." },
          { id: "BO3", name: "The Thief", text: "Takes one of your parts and uses it. Hit it hard enough to get it back early." },
          { id: "BO4", name: "The Twin", text: "Repeats your own movement from 5 seconds ago, shooting." },
          { id: "BO5", isNew: true, name: "The Crowd", text: "One boss made of 300 small enemies. It shrinks as you kill, and gets faster." },
          { id: "BO6", isNew: true, name: "The Landlord", text: "Owns the arena. Walls, ramps and doors move to box you in." }
        ] }
      ]
    },

    {
      id: "first", nav: "First playable", title: "What to build first",
      intro: "Three steps, each answering one question before the next begins.",
      blocks: [
        { type: "list", id: "steps", title: "Steps", items: [
          { id: "Z1", name: "Grey room", star: true, text: "Slide, jump, slam, slopes and one shotgun. Is moving around fun with no enemies?" },
          { id: "Z2", name: "Clock test", star: true, text: "The same room with fodder and two more enemies. Try three of the clocks. Which one makes you want another go?" },
          { id: "Z3", name: "One full run", star: true, text: "One map, 3 weapons, 4 pieces of gear, 6 tomes, 4 shapes and 5 loads, 6 enemies, 1 boss and 1 exit decision. Do two runs feel different?" }
        ] }
      ]
    }
  ],

  bench: {
    parts: [
      { id: "kick", name: "Kickback", text: "Every shot pushes you the other way." },
      { id: "both", name: "Both Barrels", text: "Hold to fire everything loaded at once." },
      { id: "choke", name: "Reverse Choke", text: "Shots pull you to what you hit." },
      { id: "rubber", name: "Rubber Shot", text: "Pellets bounce off walls." },
      { id: "long", name: "Long Tom", text: "Tight spread that goes through enemies." },
      { id: "spur", name: "Spur", text: "Sliding into an enemy stabs it and loads a shell." }
    ],
    shapes: ["Drum", "Stub", "Belt", "Twin"],
    loads: ["Ember", "Spark", "Magnet", "Quake", "Leech"],
    react: {
      "Drum+Ember": ["Slow Roast", "Fires never go out while you keep shooting."],
      "Drum+Spark": ["Power Line", "Each hit from the same magazine adds one more jump."],
      "Drum+Magnet": ["Black Hole", "The last quarter of the magazine drags the whole room to one point."],
      "Drum+Quake": ["Riot", "Shoves add up until enemies are stuck to the walls."],
      "Drum+Leech": ["Long Drink", "Emptying the whole magazine heals you past your maximum."],
      "Stub+Ember": ["Matchbox", "Each reload sets fire to everything next to you."],
      "Stub+Spark": ["Static", "Each reload charges the next shot with a lightning bolt."],
      "Stub+Magnet": ["Yank", "The first shot pulls the target right up to you."],
      "Stub+Quake": ["Door Knock", "The first shot turns the target into a projectile."],
      "Stub+Leech": ["Sip", "Reloading next to an enemy heals you."],
      "Belt+Ember": ["Furnace", "Heat doesn't stop you. The hotter the gun, the bigger the fire."],
      "Belt+Spark": ["Overload", "Overheating lets out a storm of lightning."],
      "Belt+Magnet": ["Vortex", "Enemies float for as long as you keep firing."],
      "Belt+Quake": ["Jackhammer", "Constant fire keeps pushing everything back, you included."],
      "Belt+Leech": ["Transfusion", "Healing cools the gun."],
      "Twin+Ember": ["Backburn", "The first shot lights them and the second sets it off."],
      "Twin+Spark": ["Bridge", "Lightning runs between the two hits."],
      "Twin+Magnet": ["Collision", "The two enemies you hit slam into each other."],
      "Twin+Quake": ["One-Two", "The first shot lifts, the second spikes them down."],
      "Twin+Leech": ["Double Dose", "Hitting two different enemies heals twice as much."]
    }
  }
};
if (typeof module !== "undefined") module.exports = BOARD;
