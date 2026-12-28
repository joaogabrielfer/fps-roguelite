//! One running game. A frontend creates a [`Sim`], calls [`Sim::step`] and reads what happened.
//! That is the whole interface: the raylib window and the headless JSON frontend both use only this.

use crate::collide::Solid;
use crate::data::{BlowKind, Data, MapDef, Movement, Weapon};
use crate::enemy::{self, Ball, Enemy, Hunt};
use crate::player::{Input, Player, flat};
use crate::gifts::{self, Tooth};
use crate::items::{self, Grave};
use crate::night::Night;
use crate::run::{self, Card, End, Phase, Run};
use crate::weapon::{self, Arms};
use crate::{DT, HZ, Rng, candle, map};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Things that aren't done with the hands. They are part of the replay.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Command {
    Weapon(String),
    /// Adds this many chasing dummies around you.
    Crowd(u32),
    ClearCrowd,
    /// Goes to a named place on the map.
    Place(String),
    /// Goes to the start of the course, or begins the run again.
    Restart,
    /// What the next run is like: how long, and how hard.
    Night(Night),
    /// Starts a run with this weapon.
    Run(String),
    /// Goes to this map as the next room of the run, for testing.
    Visit(String),
    /// Goes straight to a room of the run, for testing. The first is 0.
    Room(u32),
    /// Takes a card. The first is 0.
    Pick(usize),
    /// Takes none of them, or walks away from the stall or the smith. A level-up can't be refused.
    Leave,
    /// Talks to whoever is here.
    Talk,
    /// Gives you something, for testing: `{"part":"needle"}`, `{"mask":"eel"}`.
    Give(gifts::Thing),
    /// At the smith's: a part from the sack goes on. `at` is the place, when it fits more than one.
    /// With a full weapon, `instead` is the one that comes off.
    PutOn {
        part: String,
        #[serde(default)]
        instead: Option<String>,
        #[serde(default)]
        at: Option<String>,
    },
    /// At the smith's: a part goes into the sack.
    TakeOff(String),
    /// At the smith's: a part for a few teeth, from the weapon or the sack.
    Sell(String),

    // To try things out, in the grey room or in the middle of a run. Without a run the first one puts you in `Phase::Practice`.
    /// Gives you anything there is, at once. `rank` is only for cards: 0 Worn, 1 Fine, 2 Royal.
    Try {
        what: gifts::Thing,
        #[serde(default)]
        rank: usize,
    },
    /// Takes one thing off again. For a card that is all of its kind.
    TakeBack(gifts::Thing),
    /// A mask you wear goes to this level.
    MaskLevel { mask: String, level: u32 },
    /// This part of your full health, up to 1.
    Health(f32),
    /// The candle at this part of its size.
    Candle(f32),
    /// How much water lies on the ground, from 0 to 1. Slides get longer on it. The weather itself is only a picture.
    Wet(f32),
    /// The music hits a beat now. Without any, the rules count for themselves.
    Beat,
    /// Where you died last time and what lies there. Before a run.
    Grave(Grave),
    /// Exactly this many teeth.
    Teeth(u32),
    /// This many of a kind of enemy, around you.
    Add { kind: String, count: u32 },
    /// Everyone here dies, and nobody else comes. In a run that ends the room.
    Kill,
    /// Everybody of a kind, or simply everybody, loses this part of the health they have left. For trying out bosses.
    Wound { part: f32, kind: Option<String> },
    /// Nothing hurts you and the candle doesn't burn.
    Safe(bool),
    /// The next level-up, now. Only in a run.
    LevelUp,
    /// What is behind the doors, once the room is over.
    Doors(Vec<crate::data::DoorKind>),
    /// What you'd choose from behind such a door, right now.
    Offer(crate::data::DoorKind),
    /// The weaponsmith's table, right now.
    Smith,
    /// Takes everything off again, in the grey room.
    Bare,

    /// Chooses the second attack of a weapon, by its name in the weapon's file.
    Second { weapon: String, name: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Timed {
    Slide,
    Jump,
}

/// What happened during a step. Frontends turn these into sound, effects and reports.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Event {
    Jump { from_slide: bool, perfect: bool },
    LeftGround,
    /// Kicked off a wall that faces this way.
    WallKick { at: Vec3, n: Vec3 },
    Slam,
    /// `fall` is how hard, `gained` how much speed it gave.
    Land { fall: f32, slam: bool, gained: f32 },
    /// How early (negative) or late (positive) a press was against the landing.
    Timing { what: Timed, ms: f32, good: bool },
    Bounce { enemy: u32 },
    Attack { second: bool },
    Line { from: Vec3, to: Vec3, wall: Option<Vec3>, enemy: bool, second: bool },
    FloorHop,
    /// The end of a line cracked, and hurt everyone this close to it.
    Snap { at: Vec3, wide: f32 },
    Caught { enemy: u32 },
    Threw { enemy: u32 },
    Hit { enemy: u32, damage: f32, sweet: bool, crit: bool, at: Vec3 },
    /// `crash`: it died from being knocked about, which feeds the candle more.
    /// `thrown`: it died from being thrown, or from being hit by somebody who was.
    Kill { enemy: u32, at: Vec3, push: Vec3, crash: bool, thrown: bool },
    /// What they had on their head flies off, and that was all.
    Pot { enemy: u32, at: Vec3, push: Vec3 },
    /// The shell cracked, and that was all, or it broke together with who was in it.
    Cracked { enemy: u32, at: Vec3 },
    /// Somebody tall came down like a tree, from `at` this far in this direction.
    Topple { enemy: u32, at: Vec3, dir: Vec3, length: f32 },
    /// You went into somebody at this speed.
    Ram { enemy: u32, at: Vec3, speed: f32 },
    /// Somebody who was flying hit another one, or a wall or the floor.
    Crash { enemy: u32, at: Vec3, speed: f32, into: Option<u32> },
    /// Somebody you sent flying hit somebody, and that put a shell in.
    Loaded,
    /// Kicked the ground, and everyone this close goes up.
    Stomp { at: Vec3, wide: f32 },
    /// A heavy slam sent a wave out over the ground this far.
    Shock { at: Vec3, wide: f32, hard: f32 },
    /// Pallbearers picked you up over the crowd.
    Carried { at: Vec3 },
    /// Something burning sticks to somebody.
    Lit { enemy: u32 },
    /// You sent a ball of fire back.
    Returned { at: Vec3 },
    /// You and the one you caught hit each other in the middle.
    Met { enemy: u32, at: Vec3 },
    Reloading,
    Reloaded,
    /// A reload that was stopped halfway, to shoot with what is in there.
    Closed,
    /// You look closer now, or stopped.
    Closer { on: bool },
    /// The hammer goes back for a shot that finds somebody, and whom it has.
    Cocking,
    Marked { enemy: u32 },
    /// A shot can't be loaded up any further.
    Cocked,
    /// A shot of yours went on from this wall, or came again from here.
    Ricochet { at: Vec3 },
    Echo { at: Vec3 },
    /// Kills without a miss. One more than it takes: that was the shot.
    Hand { count: u32 },
    Gate { index: usize, seconds: f32 },
    Lap { seconds: f32, best: bool },
    /// Fell out of the map and was put back.
    Fell,
    /// Landed on something that throws you up.
    Spring,

    // The rest only happens in a run.
    Room { number: u32 },
    Wave,
    Came { enemy: u32, at: Vec3 },
    /// An attack is coming.
    Warn { enemy: u32, what: BlowKind, at: Vec3 },
    Swing { enemy: u32, hit: bool },
    Spat { enemy: u32, at: Vec3 },
    /// Fire. `yours` only hurts enemies, the other kind only you.
    Burst { at: Vec3, wide: f32, yours: bool },
    Harmed { damage: f32, from: Vec3 },
    Cards,
    Took { card: Card },
    Left,
    /// A part went onto the weapon, at this place.
    Fitted { part: String, place: String },
    /// A part came off the weapon. `Stowed` or `Sold` says where it went.
    CameOff { part: String, place: String },
    /// A part went into the sack, which now has this many of `room`.
    Stowed { part: String, have: usize, room: usize },
    /// The sack was full, and this one fell out.
    Lost { part: String },
    Sold { part: String, got: u32 },
    /// Nothing happened: the sack is full, or else the weapon.
    NoRoom { sack: bool },
    /// You sent a float off, or it reached the end of its rails.
    Shoved { at: Vec3, speed: f32 },
    Buffer { at: Vec3, speed: f32 },
    /// You passed a way home, and now they all wear this mask of yours.
    Borrowed { mask: String },
    /// The boss gets up once more.
    GotUp { at: Vec3 },
    /// It lost a third of its life and breaks free. The next round begins after a moment.
    BreaksFree { at: Vec3, round: u32 },
    /// The water rises, or runs off a bit, to this height. You stand in it.
    Rising { to: f32 },
    Drains { to: f32 },
    Wet { at: Vec3 },
    /// A ball you hit is back where it came from.
    Back { enemy: u32, at: Vec3 },
    /// The drums stopped, or began again.
    Silence { on: bool },
    /// The King's staff on the floor.
    Quake { at: Vec3, wide: f32 },
    /// Somebody big is in this room, or only walks by.
    Small { enemy: u32, calm: bool },
    /// You hit the one who only walked by.
    Angry { enemy: u32, at: Vec3 },
    /// It fell.
    SmallDown { at: Vec3 },
    /// The ball on its chain sets off, from this side, and meets somebody.
    Heave { at: Vec3, side: f32 },
    Clang { at: Vec3 },
    /// A wooden floor you slammed through: its middle, and how large it was.
    Through { at: Vec3, size: Vec3 },
    /// You did what a judge forbids.
    Broke { rule: crate::data::Rule },
    /// A judge jumps down from its seat, or climbs back up.
    JudgeDown { enemy: u32, at: Vec3 },
    JudgeUp { enemy: u32, at: Vec3 },
    /// A judge on the ground is about to attack in its own way.
    JudgeWarn { enemy: u32, rule: crate::data::Rule, at: Vec3 },
    /// Its sign hit the ground, and a wave runs out.
    SignSlam { at: Vec3, wide: f32 },
    /// Its sign went round in a circle above your knees.
    SignSweep { at: Vec3, wide: f32, hit: bool },
    /// The last leg of the stand is gone,
    Creak { at: Vec3 },
    /// and now it's down.
    Collapsed { at: Vec3 },
    /// You pulled yourself to somebody who doesn't move.
    Hauled { enemy: u32, at: Vec3 },
    /// Not enough teeth for that.
    Poor,
    Door { kind: crate::data::DoorKind },
    /// Church Key: what was behind a door you didn't take.
    ChurchKey { kind: crate::data::DoorKind },
    Teeth { got: u32 },
    /// A mask reached a new level.
    Grew { mask: String, level: u32 },
    /// It would have hurt you, but something stopped it.
    Blocked { from: Vec3 },
    /// You spin the whip around you.
    Spin { at: Vec3 },
    /// The dead arms come for a blow a moment late.
    CopyHands { at: Vec3 },
    /// A slam landed on your hands.
    Handstand { at: Vec3 },
    /// The Piston is full of steam.
    Whistle { at: Vec3 },
    /// The Piston drags you forward.
    Launch { at: Vec3 },
    /// You slammed on a bell.
    Bell { at: Vec3 },
    /// So loud that everybody stops.
    Bang { at: Vec3 },
    /// The Bell Cord rings the next note of the tune, counted from 0.
    BellNote { note: u32 },
    /// The Tailwhip swept from one yaw to another, both in radians.
    Tail { from: f32, to: f32, range: f32 },
    /// The hook of the Reverse Choke bit into somebody, and the rope pulls you there.
    Grapple { enemy: u32, at: Vec3 },
    /// A Fish Hook tore out.
    Torn { enemy: u32, at: Vec3 },
    /// A shot went through the Glass Eye's glowing spot.
    Glass { enemy: u32, at: Vec3 },
    Neighbour { here: bool },
    /// They reached you and pulled at the mask. Now they come again from far away.
    Pulled,
    /// Everyone is dead and the exits are open.
    Cleared,
    Over { end: End },

    // What items do.
    /// A hit in time with the music. With `count` the same as `of`, everyone around you is pushed away.
    Drum { count: u32, of: u32 },
    /// The rooster, from where one of the last ones is.
    Crow { enemy: u32, at: Vec3 },
    /// You fly along behind somebody.
    Along,
    /// Your second attack is ready again at once.
    Again,
    /// A wound went over to the one with the other ring.
    Shared { from: Vec3, to: Vec3 },
    /// Everybody goes down on their knees.
    Kneel,
    /// The candle went out, and burns on for a moment.
    Stub,
    /// The Cork is out, and the blood on the ground gave you this much health.
    Uncorked { by: f32 },
    /// You found what you wrote to yourself.
    Letter { card: Card },
    /// You burn the candle on purpose, or stopped after so many seconds.
    Burn { on: bool, long: f32 },
    /// You pressed the button for burning. `row` counts the presses in this row.
    BurnPress { row: u32 },
    /// You wanted to, but there isn't enough of it.
    Fizzle,
    /// Somebody stands in a fire.
    Singed { enemy: u32, damage: f32, at: Vec3 },
    /// Fire around you.
    Flare { at: Vec3, wide: f32, what: candle::Flare },
    /// You put it out. Nobody sees you.
    Snuffed,
    /// Letting go threw you this hard.
    Comet { hard: f32 },
    Dash { from: Vec3, dir: Vec3, copy: bool },
    Boing { at: Vec3 },
    /// You found something that only shows in good light.
    Offering { at: Vec3, teeth: u32 },
}

#[derive(Default)]
pub struct Hurt {
    pub damage: f32,
    pub push: Vec3,
    pub sweet: bool,
    pub crit: bool,
    pub knock: bool,
    /// It comes from flying into something, not from a weapon.
    pub crash: bool,
    /// It comes from standing in a fire.
    pub burn: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Lap {
    pub running: bool,
    pub ticks: u32,
    /// The gate to pass next.
    pub next: usize,
    pub last: Option<u32>,
    pub best: Option<u32>,
}

/// Cloning a `Sim` is cheap and gives a full saved state.
#[derive(Clone)]
pub struct Sim {
    pub data: Arc<Data>,
    pub solid: Arc<Solid>,
    pub map: String,
    pub seed: u64,
    pub tick: u64,
    pub player: Player,
    pub arms: Arms,
    /// The weapons you aren't holding.
    pub bag: Vec<Arms>,
    pub enemies: Vec<Enemy>,
    pub balls: Vec<Ball>,
    pub teeth: Vec<Tooth>,
    /// Ground that burns.
    pub fires: Vec<crate::candle::Fire>,
    /// What hangs on your whip, with Ball and Chain.
    pub iron: Option<crate::heavy::Iron>,
    pub run: Option<Run>,
    /// The floats of this map, in its order.
    pub carts: Vec<crate::rails::Cart>,
    pub lap: Lap,
    /// The second attacks you chose, by weapon.
    pub seconds: std::collections::BTreeMap<String, String>,
    /// Those weapons with it built in.
    kit: std::collections::BTreeMap<String, Weapon>,
    /// For trying things out: nothing hurts you and the candle doesn't burn.
    pub safe: bool,
    /// What the next run is like.
    pub night: Night,
    /// Where you died last time.
    pub grave: Option<Grave>,
    /// The tick of the last beat.
    pub(crate) beat: u64,
    pub rng: Rng,
    /// What happened in the last step.
    pub events: Vec<Event>,
    next_id: u32,
}

impl Sim {
    pub fn new(data: Arc<Data>, map_id: &str, seed: u64) -> Result<Sim, String> {
        let def = data.maps.get(map_id).ok_or_else(|| {
            format!("there is no map \"{map_id}\", only: {}", data.maps.keys().cloned().collect::<Vec<_>>().join(", "))
        })?;
        let solid = Arc::new(map::build(def)?);
        let weapon = if data.weapons.contains_key("whip") { "whip" } else { data.weapons.keys().next().unwrap() };
        let mut sim = Sim {
            player: Player::new(def.spawn.at, def.spawn.yaw.to_radians()),
            arms: Arms::new(weapon, &data),
            bag: vec![],
            solid,
            map: map_id.into(),
            seed,
            tick: 0,
            enemies: vec![],
            balls: vec![],
            teeth: vec![],
            fires: vec![],
            iron: None,
            run: None,
            carts: vec![],
            lap: Lap::default(),
            seconds: Default::default(),
            kit: Default::default(),
            safe: false,
            night: Night::default(),
            grave: None,
            beat: 0,
            rng: Rng::new(seed),
            events: vec![],
            next_id: 1,
            data: data.clone(),
        };
        for e in &def.enemy {
            sim.add_enemy(&e.kind, e.at, e.yaw.to_radians());
        }
        Ok(sim)
    }

    /// A real run, not only things to try out.
    pub fn in_run(&self) -> bool {
        self.run.as_ref().is_some_and(|r| !r.practice)
    }
    /// The part of the night you're in.
    pub fn act(&self) -> &crate::data::ActDef {
        let all = &self.data.run.act;
        &all[self.run.as_ref().map_or(0, |r| r.place().act).min(all.len() - 1)]
    }
    /// How many may attack at the same time here.
    pub fn attackers(&self) -> usize {
        // Without a light nobody sees you.
        if self.run.as_ref().is_some_and(|r| r.flame.out > 0.0) {
            return 0;
        }
        self.data.run.room.at_once(self.run.as_ref().map_or(0, |r| r.fights)) + if crate::night::wears(self, "buzzard") { 2 } else { 0 }
    }

    pub fn map_def(&self) -> &MapDef {
        &self.data.maps[&self.map]
    }

    /// Swaps in edited data while playing. Everything keeps its place unless the map itself changed.
    pub fn set_data(&mut self, data: Arc<Data>) -> Result<(), String> {
        let def = data.maps.get(&self.map).ok_or("the current map was removed")?;
        let fallen = self.run.as_ref().and_then(|r| r.boss.as_ref()).is_some_and(|b| matches!(&b.kind, crate::boss::Kind::Judges(j) if j.fallen.is_some()));
        let mut solid = map::built(def, fallen)?;
        if solid.moved.len() == self.solid.moved.len() {
            solid.moved = self.solid.moved.clone();
        }
        let solid = Arc::new(solid);
        self.enemies.retain(|e| data.enemies.contains_key(&e.kind));
        if !data.weapons.contains_key(&self.arms.weapon) {
            self.arms = Arms::new(data.weapons.keys().next().unwrap(), &data);
        }
        self.bag.retain(|a| data.weapons.contains_key(&a.weapon));
        self.solid = solid;
        if self.run.as_ref().is_some_and(|r| r.phase == run::Phase::Clear) {
            gifts::open(self);
        }
        self.data = data;
        self.fit();
        run::refresh(self);
        run::walk_again(self);
        Ok(())
    }

    /// The weapon in your hand, with everything a run did to it.
    pub fn weapon(&self) -> Option<&Weapon> {
        match &self.run {
            Some(r) => Some(&r.gear),
            None => self.kit.get(&self.arms.weapon).or(self.data.weapons.get(&self.arms.weapon)),
        }
    }
    /// Puts the chosen second attacks on the weapons.
    fn fit(&mut self) {
        let all = self.seconds.keys().filter_map(|w| Some((w.clone(), weapon::chosen(&self.data, &self.seconds, w)?)));
        self.kit = all.collect();
    }
    /// How you move right now.
    pub fn movement(&self) -> &Movement {
        self.run.as_ref().map_or(&self.data.movement, |r| &r.legs)
    }

    pub(crate) fn add_enemy(&mut self, kind: &str, at: Vec3, yaw: f32) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        let mut e = Enemy::new(id, kind, &self.data.enemies[kind], at, yaw);
        e.shell = self.layer().is_some_and(|l| l.shell);
        self.enemies.push(e);
        id
    }

    pub fn enemy(&self, id: u32) -> Option<&Enemy> {
        self.enemies.iter().find(|e| e.id == id)
    }
    pub fn enemy_mut(&mut self, id: u32) -> Option<&mut Enemy> {
        self.enemies.iter_mut().find(|e| e.id == id)
    }

    /// Everyone who is up and about, without those who only sit there.
    pub fn crowd(&self) -> usize {
        self.enemies.iter().filter(|e| e.alive() && !e.calm() && !self.data.enemies[&e.kind].fixed()).count()
    }
    /// Only a few are left and nobody else comes.
    pub(crate) fn last_ones(&self) -> bool {
        self.run.as_ref().is_some_and(|r| r.coming() == 0 && r.boss.is_none()) && self.crowd() <= self.data.run.room.last
    }

    /// Advances the game by one tick.
    pub fn step(&mut self, input: &Input, commands: &[Command]) {
        let mut input = input.clean();
        self.events.clear();
        self.tick += 1;
        for c in commands {
            self.command(c);
            if matches!(c, Command::Place(_) | Command::Restart | Command::Run(_) | Command::Room(_) | Command::Visit(_)) {
                // Arriving somewhere also decides where you look, whatever the hands were doing.
                (input.yaw, input.pitch) = (self.player.yaw, 0.0);
            }
        }
        // First you choose, then whoever waits here comes in.
        if self.run.as_ref().is_some_and(|r| r.intro.is_some() && !r.waits()) {
            crate::intro::step(self, &input);
            return;
        }
        if self.run.as_ref().is_some_and(Run::waits) {
            if self.run.as_ref().is_some_and(|r| r.intro.is_some()) {
                // The key you chose with doesn't skip who comes in.
                self.player.held = input.buttons;
            }
            return;
        }
        let data = self.data.clone();
        let mut m = self.movement().clone();
        if self.run.as_ref().is_some_and(|r| r.has(crate::data::Stat::Speed) && r.since_kill < 3.0) {
            m.run.soft_cap *= 1.5;
        }
        if crate::night::wears(self, "penitent") && self.enemies.iter().any(|e| e.alive() && e.pos.distance(self.player.pos) < 5.0) {
            m.run.speed *= 0.85;
        }
        if let Some(r) = &self.run {
            let falls = !self.player.on_ground && self.player.vel.y < 0.0 && !self.player.slamming;
            if falls && self.arms.since_attack.min(self.arms.since_second) < 0.7 {
                m.air.gravity *= 1.0 - r.power("buzzard");
            }
            self.player.blur = r.stitched("blur") && self.player.speed() > 15.0;
        }
        let pressed = input.buttons & !self.player.held;
        let released = self.player.held & !input.buttons;
        crate::boss::before(self);
        crate::rails::before(self);
        let along = items::before(self, &input, pressed, &mut m);
        crate::glide::before(self, &input, pressed, &mut m);
        candle::before(self, &input, pressed, released, &mut m);
        self.player.step(&input, &m, &self.solid.clone(), &mut self.events);
        candle::moved(self, &input);
        crate::glide::catch(self, &input);
        if along {
            items::fly_along(self);
        }
        self.stomp();
        crate::heavy::floors(self);
        crate::heavy::slamwave(self);
        self.ram();
        self.bell();
        weapon::step(self, &input, pressed);
        crate::heavy::step(self);
        crate::rails::step(self);
        crate::boss::step(self);
        crate::small::step(self);
        let floor = self.map_def().floor;
        if self.in_run() {
            enemy::fight(self);
        }
        let most = self.attackers();
        let ghost = candle::seen(self);
        let last = self.last_ones() && ghost.is_none();
        let you = ghost.as_ref().unwrap_or(&self.player);
        let hunt = self.run.as_ref().filter(|r| !r.practice).map(|r| {
            let (nav, field) = r.nav();
            let busy = self.enemies.iter().filter(|e| matches!(e.act, enemy::Act::Wind(_) | enemy::Act::Rush { .. })).count();
            let fast = if crate::night::wears(self, "runaway") { 1.25 } else { 1.0 };
            let rises = if crate::night::wears(self, "fallen") { 2.0 } else { 1.0 };
            Hunt { nav, field, full: busy >= most, last, you, fast, rises, slow: r.power("penitent") }
        });
        enemy::step_all(&mut self.enemies, &data, &self.solid, you.pos, &mut self.rng, floor, hunt);
        crate::stilt::fall(self);
        self.thrown();
        self.fuses();
        crate::weapon::hooks(self);
        crate::revolver::killed(self);
        self.make_room();
        self.course();
        if self.player.pos.y < floor {
            let s = self.map_def().spawn;
            self.go(s.at, s.yaw);
            self.lap.running = false;
            self.events.push(Event::Fell);
        }
        run::step(self);
        let flies = self.data.movement.crash.flies;
        for e in &mut self.enemies {
            e.vel = e.vel.clamp_length_max(flies);
        }
    }

    fn command(&mut self, c: &Command) {
        match c {
            Command::Night(n) => self.night = n.clean(&self.data),
            Command::Run(w) => run::start(self, w),
            Command::Pick(i) => run::pick(self, *i),
            Command::Leave => gifts::leave(self),
            Command::Talk => gifts::knock(self),
            Command::PutOn { part, instead, at } => gifts::work(self, gifts::Work::PutOn { part, instead: instead.as_deref(), at: at.as_deref() }),
            Command::TakeOff(p) => gifts::work(self, gifts::Work::TakeOff(p)),
            Command::Sell(p) => gifts::work(self, gifts::Work::Sell(p)),
            Command::Try { what, rank } => gifts::try_out(self, what, *rank),
            Command::TakeBack(what) => gifts::take_back(self, what),
            Command::MaskLevel { mask, level } => gifts::set_level(self, mask, *level),
            Command::Health(part) => {
                if let Some(r) = self.run.as_mut().filter(|_| part.is_finite()) {
                    r.health = (r.most_health * part.min(1.0)).max(1.0);
                }
            }
            Command::Candle(part) => {
                if let Some(r) = self.run.as_mut().filter(|_| part.is_finite()) {
                    r.wax = part.clamp(0.0, r.most_wax);
                }
            }
            Command::Wet(much) => {
                if much.is_finite() {
                    self.player.wet = much.clamp(0.0, 1.0);
                }
            }
            Command::Beat => self.beat = self.tick,
            Command::Grave(g) => self.grave = Some(g.clone()).filter(|g| g.at.is_finite()),
            Command::Teeth(n) => {
                if let Some(r) = &mut self.run {
                    r.teeth = *n;
                }
            }
            // Somebody big comes in through a door, and only one.
            Command::Add { kind, .. } if self.in_run() && self.data.enemies.get(kind).is_some_and(|e| e.small) => {
                crate::small::come(self, kind);
                crate::intro::start(self);
            }
            Command::Add { kind, count } => self.surround(kind, *count),
            Command::Kill => {
                run::empty(self);
                let all: Vec<u32> = self.enemies.iter().filter(|e| e.alive()).map(|e| e.id).collect();
                for id in all {
                    let damage = self.enemy(id).map_or(0.0, |e| e.health);
                    self.hurt(id, Hurt { damage, ..Default::default() });
                }
            }
            Command::Wound { part, kind } => {
                let all: Vec<(u32, f32)> = self.enemies.iter().filter(|e| e.alive() && kind.as_ref().is_none_or(|k| *k == e.kind)).map(|e| (e.id, e.health * part)).collect();
                for (id, damage) in all {
                    self.hurt(id, Hurt { damage, ..Default::default() });
                }
            }
            Command::Safe(yes) => self.safe = *yes,
            Command::LevelUp => run::level_up(self),
            Command::Offer(kind) => run::offer(self, *kind),
            Command::Smith => {
                if self.run.as_ref().is_some_and(|r| !r.practice && r.cards.is_empty()) {
                    crate::gifts::lay_out(self);
                }
            }
            Command::Doors(all) => {
                if let Some(r) = self.run.as_mut().filter(|r| !r.practice && !all.is_empty()) {
                    for (i, d) in r.doors.iter_mut().enumerate() {
                        *d = all[i % all.len()];
                    }
                }
            }
            Command::Bare => {
                if !self.in_run() && self.run.take().is_some() {
                    self.teeth.clear();
                    let most = self.weapon().map_or(0, |w| w.magazine);
                    self.arms.loaded = self.arms.loaded.min(most);
                }
            }
            Command::Give(what) if self.in_run() => {
                gifts::give(self, what);
                run::refresh(self);
            }
            Command::Give(_) => {}
            Command::Second { weapon, name } => {
                self.let_go();
                self.seconds.insert(weapon.clone(), name.clone());
                self.fit();
                if let Some(r) = self.run.as_mut().filter(|r| !r.practice && r.weapon == *weapon) {
                    r.forced = Some(name.clone());
                }
                run::refresh(self);
            }
            Command::Room(n) if self.in_run() => {
                let n = (*n).min(200);
                crate::night::stretch(self, n as usize);
                run::enter(self, n, 0.0)
            }
            Command::Visit(map) if self.in_run() => run::visit(self, map),
            Command::Room(_) | Command::Visit(_) => {}
            Command::Restart if self.in_run() => {
                let main = self.run.as_ref().and_then(|r| r.quirks.main.clone());
                let w = main.unwrap_or(self.arms.weapon.clone());
                run::start(self, &w)
            }
            // The other one hangs on your back.
            Command::Weapon(w) if self.run.as_ref().is_some_and(|r| r.quirks.main.is_some()) && self.bag.iter().any(|a| a.weapon == *w) => self.hold(w),
            // One weapon for each run, and no shortcuts.
            _ if self.in_run() => {}
            Command::Weapon(w) => self.hold(w),
            Command::Crowd(n) => {
                if let Some(kind) = ["runner", "dummy"].into_iter().find(|k| self.data.enemies.contains_key(*k)) {
                    self.surround(kind, *n);
                }
            }
            Command::ClearCrowd => {
                self.let_go();
                self.enemies.retain(|e| !e.crowd)
            }
            Command::Place(id) => {
                if let Some(p) = self.map_def().place.iter().find(|p| p.id == *id).cloned() {
                    self.lap.running = false;
                    self.go(p.at, p.yaw);
                }
            }
            Command::Restart => {
                let s = self.map_def().course.as_ref().map_or(self.map_def().spawn, |c| c.start);
                self.lap.running = false;
                self.go(s.at, s.yaw);
            }
        }
    }

    /// Takes another weapon into your hand. The one you had goes on your back.
    pub(crate) fn hold(&mut self, w: &str) {
        let Some(def) = self.data.weapons.get(w).filter(|_| self.arms.weapon != w) else { return };
        let draw = def.draw;
        self.let_go();
        let next = match self.bag.iter().position(|a| a.weapon == w) {
            Some(i) => self.bag.remove(i),
            None => Arms::new(w, &self.data),
        };
        // With what a run did to its magazine.
        let shells = self.arms.loaded;
        let mut old = std::mem::replace(&mut self.arms, next).put_away(&self.data);
        if self.in_run() {
            old.loaded = shells;
        }
        old.cooldown = old.cooldown.min(2.0);
        old.again = old.again.min(2.0);
        self.arms.hopped |= old.hopped;
        self.arms.cooldown = self.arms.cooldown.max(draw);
        self.bag.push(old);
        gifts::change_weapon(self);
    }

    /// Puts this many of them around you, where there is room.
    fn surround(&mut self, kind: &str, n: u32) {
        let Some(d) = self.data.enemies.get(kind) else { return };
        let half = Vec3::new(d.width, d.height, d.width) * 0.5;
        for _ in 0..n.min(500) {
            for _ in 0..20 {
                let (s, c) = libm::sincosf(self.rng.range(0.0, std::f32::consts::TAU));
                let r = self.rng.range(8.0, 24.0);
                let at = self.player.pos + Vec3::new(s * r, half.y + 0.5, c * r);
                // Not inside a wall, and not on the other side of one.
                let to = at - self.player.middle(&self.data.movement);
                if self.solid.trace(at - to, to, half * 0.5).t >= 1.0 && self.solid.inside(at, half).is_none() {
                    let id = self.add_enemy(kind, at - Vec3::Y * half.y, 0.0);
                    self.enemy_mut(id).unwrap().crowd = true;
                    break;
                }
            }
        }
    }

    fn let_go(&mut self) {
        self.arms.meeting = 0.0;
        if let Some(e) = self.arms.holding.take().and_then(|id| self.enemy_mut(id)) {
            e.grabbed = false;
        }
    }

    pub(crate) fn go(&mut self, at: Vec3, yaw: f32) {
        self.let_go();
        self.iron = None;
        let held = self.player.held;
        self.player = Player::new(at, yaw.to_radians());
        self.player.held = held;
    }

    /// Falling onto an enemy throws you back up.
    fn stomp(&mut self) {
        if self.player.on_ground || self.player.vel.y > -3.0 {
            return;
        }
        let data = self.data.clone();
        let s = &data.movement.slam;
        let legs = self.movement().clone();
        let feet = self.player.pos;
        let mut best: Option<(u32, f32)> = None;
        for e in self.enemies.iter().filter(|e| e.alive() && e.since_bounce > 0.25 && !e.grabbed) {
            let d = &data.enemies[&e.kind];
            let side = e.beside(d, feet);
            let high = if e.tip.is_some_and(|t| t.landed) { d.width } else { d.height };
            let above = feet.y - (e.pos.y + high);
            if side < d.width * 0.5 + s.reach && above < 0.35 && above > -high * 0.8 && best.is_none_or(|b| side < b.1)
            {
                best = Some((e.id, side));
            }
        }
        let Some((id, _)) = best else { return };
        let slam = self.player.slamming;
        let fall = (-self.player.vel.y).min(self.player.earned(feet.y, &data.movement));
        self.player.bounce(&data.movement);
        self.enemy_mut(id).unwrap().since_bounce = 0.0;
        self.events.push(Event::Bounce { enemy: id });
        let kind = &data.enemies[&self.enemy(id).unwrap().kind];
        let whole = self.run.as_ref().map_or(kind.health, |r| r.small.as_ref().filter(|s| s.id == id).map_or(kind.health * r.tough(&data), |s| s.most));
        let breaks = if kind.slams > 0.0 { whole / kind.slams + 1.0 } else { 0.0 };
        let harder = if self.run.as_ref().is_some_and(|r| r.item("bone_stilts")) { crate::items::much(&data, "bone_stilts", 2) } else { 1.0 };
        let damage = if slam { s.damage.max(breaks) * harder } else { 0.0 };
        if let Some(e) = self.enemy_mut(id).filter(|_| slam) {
            // All of you from above counts as two.
            e.shaken += 1.0;
        }
        self.hurt(id, Hurt { damage, push: Vec3::NEG_Y * 6.0, sweet: false, crit: false, knock: slam, crash: slam, burn: false });
        let d = &legs.ram;
        if slam && fall > d.land_from {
            let mut hits = vec![];
            let near = |e: &Enemy, reach: f32| {
                let to = flat(e.pos - feet);
                (e.alive() && !e.grabbed && e.since_ram > d.again && to.length() < reach + 0.8 && (e.pos.y - feet.y).abs() < 2.4).then_some(to)
            };
            self.ring(fall, Some(id), &mut hits, &near);
            self.knock(hits, 0.0);
        }
    }

    pub fn hurt(&mut self, id: u32, h: Hurt) {
        let data = self.data.clone();
        if h.damage > 0.0
            && let Some(other) = items::shares(self, id)
        {
            self.share(id, other, h.damage);
        }
        let second = self.arms.now_second;
        let (spares, soft) = (crate::boss::spares(self, id), crate::boss::soft(self, id));
        // No hit takes a boss past the end of its round.
        let damage = crate::boss::cap(self, id, h.damage * soft);
        let part = crate::small::swallows(self, id);
        let shell = self.layer().map_or(0.0, |l| l.hard);
        let Some(e) = self.enemies.iter_mut().find(|e| e.id == id && e.alive()) else { return };
        let d = &data.enemies[&e.kind];
        if !h.crash {
            e.second = second;
        }
        // The shell takes the first hit, but it doesn't hold them in their place. A hard one goes through all of it.
        let mut h = h;
        if h.damage > 0.0 && std::mem::take(&mut e.shell) {
            e.since_hurt = 0.0;
            self.events.push(Event::Cracked { enemy: id, at: e.middle(d) });
            if h.damage < shell {
                h.damage = 0.0;
            } else {
                e.pot = false;
            }
        }
        // Somebody big takes a few blows before they fall. Until then they only stumble.
        let falls = h.knock && h.damage > 0.0 && !e.keeps(d, 1.0);
        let push = if h.knock && !falls && !d.stays() { flat(h.push) * 0.6 } else { h.push };
        e.vel += push / d.weight;
        if push.y > 1.0 {
            e.on_ground = false;
        }
        if h.damage <= 0.0 || damage <= 0.0 {
            return;
        }
        // The pot takes the first one.
        if std::mem::take(&mut e.pot) {
            e.since_hurt = 0.0;
            let at = e.pos + Vec3::Y * d.height;
            self.events.push(Event::Pot { enemy: id, at, push: h.push });
            return;
        }
        e.health -= damage;
        if spares && e.health < 1.0 {
            // They fall down, and get up again.
            (e.health, e.down) = (1.0, e.down.max(2.2));
        }
        e.since_hurt = 0.0;
        // Hit while taking a breath: they swallow it.
        let blow = d.attack.as_ref().filter(|a| a.kind == BlowKind::Spit && a.swallow > 0.0);
        let swallowed = blow.filter(|_| matches!(e.act, enemy::Act::Wind(_))).cloned();
        if swallowed.is_some() && !spares {
            // Somebody big only chokes on it.
            (e.health, e.act) = (part.map_or(0.0, |p| e.health - p), enemy::Act::Rest(1.6));
        }
        if falls {
            e.down = e.down.max(0.9);
        }
        let at = e.middle(d);
        self.events.push(if h.burn { Event::Singed { enemy: id, damage, at } } else { Event::Hit { enemy: id, damage, sweet: h.sweet, crit: h.crit, at } });
        if e.health <= 0.0 {
            // Running into somebody isn't throwing them. What they hit after that is.
            let rammed = h.crash && e.since_ram == 0.0;
            let thrown = (e.thrown || h.crash) && !rammed;
            e.health = 0.0;
            e.dead_for = 0.0;
            e.grabbed = false;
            e.hooked = None;
            e.stuck = 0.0;
            e.act = enemy::Act::None;
            self.events.push(Event::Kill { enemy: id, at, push: h.push, crash: h.crash, thrown });
            if h.crit {
                run::crit_kill(self, at, h.damage);
            }
            if let Some((_, wide, damage)) = self.enemy_mut(id).and_then(|e| e.fuse.take()) {
                run::blast(self, at, wide, damage);
            }
            if let Some(a) = swallowed {
                run::blast(self, at, a.swallow, a.swallow_damage);
            }
            self.leaves(id);
        } else if let Some(a) = swallowed.filter(|_| part.is_some()) {
            run::blast(self, at, a.swallow, a.swallow_damage);
        }
    }

    /// What is left of somebody: those who were inside, and what was tied to them.
    fn leaves(&mut self, id: u32) {
        let data = self.data.clone();
        let Some(e) = self.enemy(id) else { return };
        let (d, at, yaw, dress) = (&data.enemies[&e.kind], e.pos, e.yaw, e.dress as usize);
        let mut i = 0;
        for (kind, n) in &d.splits {
            for _ in 0..*n {
                let (s, c) = libm::sincosf(yaw + i as f32 * 2.1);
                i += 1;
                let id = self.add_enemy(kind, at + Vec3::Y * 0.1, yaw);
                let tough = self.run.as_ref().map_or(1.0, |r| r.tough(&data));
                if let Some(e) = self.enemy_mut(id) {
                    (e.crowd, e.act, e.vel) = (true, enemy::Act::Rest(0.7), Vec3::new(s * 4.5, 4.5, c * 4.5));
                    e.health *= tough;
                }
                self.events.push(Event::Came { enemy: id, at });
            }
        }
        if let Some(b) = dress.checked_sub(1).and_then(|i| d.dress.get(i)).filter(|b| b.bang[0] > 0.0 && self.in_run()) {
            self.balls.push(Ball { at: at + Vec3::Y * d.height * 0.6, vel: Vec3::Y * 5.0, damage: b.bang[0], burst: b.bang[1], age: 0.0, yours: false, home: None, wax: false });
        }
    }

    /// The one with the other ring is hurt as much.
    fn share(&mut self, from: u32, to: u32, damage: f32) {
        let middle = |id: u32| self.enemy(id).map(|e| e.middle(&self.data.enemies[&e.kind]));
        let (Some(a), Some(b), Some(r)) = (middle(from), middle(to), &mut self.run) else { return };
        r.quirks.sharing = true;
        self.events.push(Event::Shared { from: a, to: b });
        self.hurt(to, Hurt { damage, ..Default::default() });
        if let Some(r) = &mut self.run {
            r.quirks.sharing = false;
        }
    }

    /// Sliding or landing into people knocks them away, into each other if there is anyone to hit.
    fn ram(&mut self) {
        let data = self.data.clone();
        let m = &self.movement().clone();
        let d = &m.ram;
        let (feet, vel, speed) = (self.player.pos, flat(self.player.vel), self.player.speed());
        // Who, how fast they fly and in which direction, and how hard it was.
        let mut hits: Vec<(u32, Vec3, f32)> = vec![];
        let close = |e: &Enemy, reach: f32| {
            let def = &data.enemies[&e.kind];
            let to = flat(e.pos - feet);
            let side = to.length() - (def.width + m.body.width) * 0.5;
            let up = feet.y - e.pos.y;
            (e.alive() && !e.grabbed && e.since_ram > d.again && side < reach && up < def.height && up > -m.body.slide_height).then_some(to)
        };
        if self.player.sliding && self.player.on_ground && speed > d.from {
            let ahead = vel / speed;
            for e in &self.enemies {
                let Some(to) = close(e, d.reach).filter(|to| to.dot(ahead) > 0.0) else { continue };
                let dir = (ahead * 2.0 + to.normalize_or_zero()).normalize_or(ahead);
                hits.push((e.id, dir * speed * d.push, speed));
            }
        }
        // Ballast has its own wave from every slam, wider and harder the higher it was.
        let heavy_wave = self.run.as_ref().is_some_and(|r| r.stands());
        let stilt = self.run.as_ref().is_some_and(|r| r.item("bone_stilts"));
        let landed = self.events.iter().find_map(|e| match e {
            Event::Land { fall, slam, .. } if (*slam && !heavy_wave) || self.player.sliding => Some((fall * self.player.pays, *slam)),
            _ => None,
        });
        if let Some((fall, slam)) = landed.filter(|(f, _)| *f > d.land_from) {
            let fall = if slam && stilt { fall * crate::items::much(&self.data, "bone_stilts", 2) } else { fall };
            self.ring(fall, None, &mut hits, &close);
        }
        self.knock(hits, speed);
    }

    /// A slam on a bell: nobody attacks for a while.
    fn bell(&mut self) {
        if !self.events.iter().any(|e| matches!(e, Event::Land { slam: true, .. })) {
            return;
        }
        let at = self.player.pos;
        let on = self.solid.brushes.iter().any(|b| b.bell && (at.y - b.max.y).abs() < 0.3 && at.x > b.min.x - 0.3 && at.x < b.max.x + 0.3 && at.z > b.min.z - 0.3 && at.z < b.max.z + 0.3);
        if on {
            for e in self.enemies.iter_mut().filter(|e| e.alive()) {
                e.act = enemy::Act::Rest(2.5);
            }
            self.events.push(Event::Bell { at });
        }
    }

    /// A hard landing here, without you in it.
    pub(crate) fn wave(&mut self, at: Vec3, fall: f32) {
        let again = self.movement().ram.again;
        let mut hits = vec![];
        let near = |e: &Enemy, reach: f32| {
            let to = flat(e.pos - at);
            (e.alive() && !e.grabbed && e.since_ram > again * 0.5 && to.length() < reach * 1.3 + 0.8 && (e.pos.y - at.y).abs() < 2.4).then_some(to)
        };
        self.ring(fall, None, &mut hits, &near);
        self.events.push(Event::Burst { at: at + Vec3::Y * 0.3, wide: self.movement().ram.land_reach * 1.3, yours: true });
        self.knock(hits, 0.0);
    }

    /// Everyone around a hard landing flies outwards.
    fn ring(&self, fall: f32, but: Option<u32>, hits: &mut Vec<(u32, Vec3, f32)>, close: &dyn Fn(&Enemy, f32) -> Option<Vec3>) {
        let d = &self.movement().ram;
        for e in &self.enemies {
            let Some(to) = close(e, d.land_reach).filter(|_| but != Some(e.id) && hits.iter().all(|h| h.0 != e.id)) else { continue };
            let less = 1.0 - 0.4 * (to.length() / (d.land_reach + 1.0)).min(1.0);
            hits.push((e.id, to.normalize_or(self.player.look().with_y(0.0).normalize_or(Vec3::X)) * fall * d.land_push * less, fall * less));
        }
    }

    fn knock(&mut self, hits: Vec<(u32, Vec3, f32)>, speed: f32) {
        let data = self.data.clone();
        let d = &self.movement().ram.clone();
        let shove = self.run.as_ref().map_or(1.0, |r| 1.0 + r.get(crate::data::Stat::Shove));
        let all: Vec<u32> = hits.iter().map(|h| h.0).collect();
        let cos = libm::cosf(d.help.to_radians());
        for (id, push, hard) in hits {
            let Some(e) = self.enemy(id) else { continue };
            let at = e.middle(&data.enemies[&e.kind]);
            // A bit of help: towards somebody else, if there is one nearly in the way.
            let straight = push.normalize_or_zero();
            let other = self
                .enemies
                .iter()
                .filter(|o| o.alive() && !o.grabbed && !all.contains(&o.id))
                .map(|o| flat(o.pos - e.pos))
                .filter(|to| to.length() < 9.0 && to.normalize_or_zero().dot(straight) > cos)
                .min_by(|a, b| a.length().total_cmp(&b.length()));
            let dir = other.map_or(straight, |to| to.normalize_or(straight));
            let weight = data.enemies[&e.kind].weight;
            let most = data.movement.crash.most;
            let e = self.enemy_mut(id).unwrap();
            e.since_ram = 0.0;
            let stands = e.keeps(&data.enemies[&e.kind], (hard / 9.0).floor()) && !data.enemies[&e.kind].stays();
            if stands {
                // Too big to go flying at once. They stumble back.
                e.vel += dir * (push.length() * shove).min(most) * 0.6 / weight;
            } else {
                e.vel = (dir * (push.length() * shove).min(most) + Vec3::Y * d.lift) / weight;
                e.on_ground = false;
                e.down = e.down.max(d.down);
                e.fling();
            }
            self.events.push(Event::Ram { enemy: id, at, speed: hard });
            if self.run.as_ref().is_some_and(|r| r.part("spur") && self.arms.loaded < r.gear.magazine) {
                self.arms.loaded += 1;
                self.events.push(Event::Loaded);
            }
            let damage = d.least + (hard - d.from).max(0.0) * d.damage;
            self.hurt(id, Hurt { damage, push: Vec3::ZERO, sweet: false, crit: false, knock: !stands, crash: true, burn: false });
        }
        if !all.is_empty() {
            candle::rammed(self);
        }
        if !all.is_empty() && self.player.on_ground {
            let now = self.player.speed();
            let left = (speed * d.keeps.powi(all.len() as i32)).max(d.from.min(speed));
            if now > left {
                let k = left / now;
                self.player.vel.x *= k;
                self.player.vel.z *= k;
            }
        }
    }

    /// Whoever flies hurts those they hit and themselves, more the faster it was. Those they hit fly on.
    fn thrown(&mut self) {
        let data = self.data.clone();
        let c = &data.movement.crash;
        let grip = self.run.as_ref().map_or(1.0, |r| crate::items::crash_power(&data, r));
        let mut hits = vec![];
        let mut walls = vec![];
        for (i, t) in self.enemies.iter().enumerate().filter(|(_, e)| e.thrown || e.crash > 0.0) {
            let td = &data.enemies[&t.kind];
            if t.crash > 0.0 {
                walls.push((t.id, t.crash, t.middle(td), t.into_wall));
            }
            if !t.thrown {
                continue;
            }
            for e in self.enemies.iter().filter(|e| e.alive() && !e.grabbed && e.id != t.id && !t.thrown_hits.contains(&e.id)) {
                let d = &data.enemies[&e.kind];
                let reach = (td.width + d.width) * 0.5 + 0.35;
                if flat(e.pos - t.pos).length() < reach && (e.middle(d).y - t.middle(td).y).abs() < d.height {
                    let speed = (t.vel - e.vel).length();
                    let damage = (c.hurts(speed) * grip).max(t.thrown_least);
                    if damage > 0.0 {
                        hits.push((i, t.id, e.id, speed, damage, t.vel, e.middle(d)));
                    }
                }
            }
        }
        let nail = self.run.as_ref().is_some_and(|r| r.item("coffin_nail"));
        for (id, speed, at, wall) in walls {
            self.events.push(Event::Crash { enemy: id, at, speed, into: None });
            self.hurt(id, Hurt { damage: c.hurts(speed) * grip, push: Vec3::ZERO, sweet: false, crit: false, knock: true, crash: true, burn: false });
            if nail && wall
                && let Some(e) = self.enemy_mut(id).filter(|e| e.alive())
            {
                e.stuck = crate::items::much(&data, "coffin_nail", 0);
                (e.vel, e.thrown, e.down, e.hop) = (Vec3::ZERO, false, 0.0, None);
                e.on_ground = false;
                e.act = enemy::Act::None;
            }
        }
        for (i, from, id, speed, damage, vel, at) in hits {
            let t = &mut self.enemies[i];
            t.thrown_hits.push(id);
            t.vel *= c.keeps;
            // Nobody gets hit by the same one twice, not even by way of somebody else.
            let mut seen = t.thrown_hits.clone();
            seen.push(from);
            self.events.push(Event::Crash { enemy: from, at, speed, into: Some(id) });
            // They go as fast as the hardest hit makes them. Many hits at once don't add up.
            let go = (flat(vel) * c.passes).clamp_length_max(c.most);
            let weight = data.enemies[&self.enemy(id).unwrap().kind].weight;
            let now = self.enemy(id).unwrap().vel;
            let push = if flat(now).dot(go.normalize_or_zero()) < go.length() / weight { (go + Vec3::Y * 4.0) - now * weight } else { Vec3::ZERO };
            let (loads, second) = self.enemy(from).map_or((0, false), |e| (e.loads, e.second));
            if let Some(e) = self.enemy_mut(id) {
                e.second = second;
            }
            if loads > 0 {
                let most = self.weapon().map_or(0, |w| w.magazine);
                if self.arms.loaded < most {
                    self.arms.loaded = (self.arms.loaded + loads).min(most);
                    self.events.push(Event::Loaded);
                }
            }
            self.hurt(id, Hurt { damage, push, sweet: false, crit: false, knock: true, crash: true, burn: false });
            if let Some(e) = self.enemy_mut(id).filter(|e| !e.thrown) {
                e.fling();
                e.loads = loads;
                e.thrown_hits = seen;
            }
            self.hurt(from, Hurt { damage: damage * c.back, push: Vec3::ZERO, sweet: false, crit: false, knock: true, crash: true, burn: false });
        }
    }

    /// What burns on people goes off.
    fn fuses(&mut self) {
        let mut off = vec![];
        for e in self.enemies.iter_mut().filter(|e| e.alive()) {
            if let Some(f) = &mut e.fuse {
                f.0 -= DT;
                if f.0 <= 0.0 {
                    off.push((e.id, f.1, f.2));
                    e.fuse = None;
                }
            }
        }
        for (id, wide, damage) in off {
            let Some(e) = self.enemy(id) else { continue };
            let at = e.middle(&self.data.enemies[&e.kind]);
            run::blast(self, at, wide, damage);
        }
    }

    /// Enemies step out of your way instead of stopping you dead.
    fn make_room(&mut self) {
        let p = &self.player;
        let r = self.data.movement.body.width * 0.5;
        let stands = self.run.as_ref().is_some_and(|r| r.stands());
        let mut out = Vec3::ZERO;
        for e in self.enemies.iter_mut().filter(|e| e.alive() && !e.grabbed) {
            let d = &self.data.enemies[&e.kind];
            let away = flat(e.pos - p.pos);
            let min = r + d.width * 0.5;
            let l = away.length();
            if l < min && p.pos.y < e.pos.y + d.height && p.pos.y + 1.0 > e.pos.y {
                let dir = if l > 0.01 { away / l } else { Vec3::X };
                if d.stays() && !(stands && d.small) {
                    // These don't, so you do.
                    out -= dir * (min - l);
                    continue;
                }
                let push = ((min - l) * 30.0 + flat(p.vel).dot(dir).max(0.0) * 0.6).min(14.0);
                let now = e.vel.dot(dir);
                if now < push {
                    e.vel += dir * (push - now);
                }
            }
        }
        if out != Vec3::ZERO {
            let m = &self.data.movement;
            let free = self.solid.trace(p.middle(m), out, p.half(m)).t;
            let n = out.normalize();
            self.player.pos += out * (free - 0.01).max(0.0);
            self.player.vel -= n * self.player.vel.dot(n).min(0.0);
        }
    }

    fn course(&mut self) {
        let data = self.data.clone();
        let Some(c) = &data.maps[&self.map].course else { return };
        let mid = self.player.middle(&data.movement);
        let inside = |i: usize| {
            let g = &c.gate[i];
            let d = (mid - (g.at + Vec3::Y * g.size.y * 0.5)).abs();
            d.x < g.size.x * 0.5 && d.y < g.size.y * 0.5 && d.z < g.size.z * 0.5
        };
        if self.lap.running {
            self.lap.ticks += 1;
        }
        // Standing in the start gate keeps the clock at zero.
        if inside(0) {
            self.lap = Lap { running: true, ticks: 0, next: 1, ..self.lap };
            return;
        }
        if !self.lap.running || self.lap.next >= c.gate.len() || !inside(self.lap.next) {
            return;
        }
        let (index, seconds) = (self.lap.next, self.lap.ticks as f32 / HZ as f32);
        self.events.push(Event::Gate { index, seconds });
        self.lap.next += 1;
        if self.lap.next == c.gate.len() {
            // Not with things from a run on you.
            let best = self.run.is_none() && self.lap.best.is_none_or(|b| self.lap.ticks < b);
            self.lap.running = false;
            self.lap.last = Some(self.lap.ticks);
            if best {
                self.lap.best = Some(self.lap.ticks);
            }
            self.events.push(Event::Lap { seconds, best });
        }
    }

    /// Things that must always be true. Headless runs check this after every step.
    pub fn check(&self) -> Result<(), String> {
        let p = &self.player;
        if !(p.pos.is_finite() && p.vel.is_finite()) {
            return Err(format!("the player's position or speed isn't a number: {} {}", p.pos, p.vel));
        }
        if p.vel.length() > 200.0 {
            return Err(format!("the player moves at {:.0} m/s", p.vel.length()));
        }
        let m = &self.data.movement;
        if let Some(b) = self.solid.inside(p.middle(m), p.half(m) - Vec3::splat(0.03)) {
            let b = &self.solid.brushes[b];
            return Err(format!("the player at {} is inside solid \"{}\" {}", p.pos, b.id, b.look));
        }
        if !(0.0..=9.0).contains(&self.arms.held_for) || self.arms.loaded > 1000 {
            return Err("the weapon is in an impossible state".into());
        }
        if let Some(id) = self.arms.holding
            && self.enemy(id).is_none()
        {
            return Err(format!("the weapon holds enemy {id}, which doesn't exist"));
        }
        if let Some(r) = &self.run {
            let fine = r.health.is_finite() && r.wax.is_finite() && (0.0..=r.most_wax).contains(&r.wax);
            if !fine || (r.health <= 0.0 && !matches!(r.phase, Phase::Over(_))) {
                return Err(format!("the run is in an impossible state: health {}, candle {}", r.health, r.wax));
            }
        }
        for e in &self.enemies {
            if !(e.pos.is_finite() && e.vel.is_finite()) {
                return Err(format!("enemy {}'s position or speed isn't a number", e.id));
            }
            if e.vel.length() > 200.0 {
                return Err(format!("enemy {} moves at {:.0} m/s", e.id, e.vel.length()));
            }
            if e.health < 0.0 {
                return Err(format!("enemy {} has {} health", e.id, e.health));
            }
            let def = &self.data.enemies[&e.kind];
            if let (Some(tip), Some(f)) = (e.tip, def.fall)
                && e.alive()
                && tip.age > f.time + f.lies + f.rises + 1.0
            {
                return Err(format!("enemy {} ({}) lies there for {:.0} s and doesn't get up", e.id, e.kind, tip.age));
            }
            if e.grabbed && self.arms.holding != Some(e.id) {
                return Err(format!("enemy {} is held by nothing", e.id));
            }
        }
        Ok(())
    }

    /// A number that is the same only if the whole game is the same.
    pub fn fingerprint(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        let mut add = |v: u64| h = (h ^ v).wrapping_mul(0x0000_0100_0000_01b3);
        let mut vec = |v: Vec3| v.to_array().map(|f| add(f.to_bits() as u64));
        vec(self.player.pos);
        vec(self.player.vel);
        for e in &self.enemies {
            vec(e.pos);
            vec(e.vel);
            vec(Vec3::new(e.health, e.down, e.id as f32));
        }
        run::print(self, |v| {
            vec(v);
        });
        for arms in self.bag.iter().chain([&self.arms]) {
            add(arms.loaded as u64);
            add(arms.cooldown.to_bits() as u64);
            add(arms.again.to_bits() as u64);
        }
        add(self.rng.0);
        add(self.tick);
        h
    }

    pub fn seconds(&self) -> f32 {
        self.tick as f32 * DT
    }
}
