//! `cargo check-map`: can a level be played? It plays the real game, without a
//! window and without enemies: from every place the player can get to it tries
//! walks and jumps, and looks where they end. It finds
//! - traps: places with no way back to the start,
//! - ways to fall out of the map,
//! - cracks where the player is squeezed between two solids and never stands still,
//! - pieces with room to stand on that nobody can get to,
//! - joints where a runner trips: two solids of the same height side by side,
//! - and, as a hint, pieces that need a very exact jump.

use std::collections::BTreeSet;
use std::collections::btree_map::{BTreeMap, Entry};
use std::fmt;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use tinr_engine::physics::collision::broad_phase::Aabb;
use tinr_engine::physics::collision::collide::Contacts;
use tinr_engine::physics::collision::sat::contact;
use tinr_engine::prelude::*;

use super::load::{FromLevel, StartLevel};
use crate::GamePlugin;
use crate::characters::player::Player;
use crate::characters::runner::Runner;
use crate::constants::Constants;

/// What was found out about a level. Every problem is one line of text, with the
/// position to look for in the level file.
#[derive(Debug, Default)]
pub struct Report {
    pub places: usize,
    pub moves: usize,
    pub traps: Vec<String>,
    pub falls: Vec<String>,
    pub cracks: Vec<String>,
    pub unreached: Vec<String>,
    pub trips: Vec<String>,
    pub hard: Vec<String>,
}

impl Report {
    /// Hard jumps are only a hint: the level can be played.
    pub fn is_ok(&self) -> bool {
        [&self.traps, &self.falls, &self.cracks, &self.unreached, &self.trips]
            .iter()
            .all(|problems| problems.is_empty())
    }
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "{} places to stand, {} walks and jumps tried", self.places, self.moves)?;
        for (mark, problems, fine) in [
            ("TRAP", &self.traps, "there is a way back to the start from everywhere"),
            ("FALLS", &self.falls, "nobody falls out of the map"),
            ("CRACK", &self.cracks, "nobody gets squeezed in a crack"),
            ("NOBODY", &self.unreached, "everything with room to stand on can be reached"),
            ("TRIPS", &self.trips, "nobody trips over a joint"),
            ("hard", &self.hard, "no jump has to be very exact"),
        ] {
            if problems.is_empty() {
                writeln!(f, "  ok      {fine}")?;
            }
            for problem in problems {
                writeln!(f, "  {mark:7} {problem}")?;
            }
        }
        Ok(())
    }
}

/// Checks levels/<level>.yaml and prints what it finds. Returns the exit code.
pub fn run(level: &str) -> i32 {
    println!("checking the map '{level}'...");
    if cfg!(debug_assertions) {
        println!("(in a debug build this takes minutes: use `cargo check-map`)");
    }
    let started = std::time::Instant::now();
    match check_map(level, &[]) {
        Ok(report) => {
            print!("{report}");
            println!("{:.0} s", started.elapsed().as_secs_f32());
            if report.is_ok() { 0 } else { 1 }
        }
        Err(e) => {
            println!("{e}");
            1
        }
    }
}

/// One thing to try from a place: run, jump or not, hold the direction, let go.
#[derive(Debug, Clone, Copy)]
struct Move {
    /// -1 is left, 1 is right.
    dir: f32,
    /// Ticks of running before the jump.
    run_up: u32,
    jump: bool,
    /// Ticks straight up before it goes to the side.
    wait: u32,
    /// Ticks the direction is held; a jump also ends when it lands.
    hold: u32,
}

/// Short and long walks; jumps of every length, standing and running; and jumps
/// straight up and then to the side, onto something right above the edge.
fn every_move() -> Vec<Move> {
    let mut moves = Vec::new();
    for dir in [-1.0, 1.0] {
        let walk = |hold| Move { dir, run_up: 0, jump: false, wait: 0, hold };
        let jump = |run_up, wait, hold| Move { dir, run_up, jump: true, wait, hold };
        moves.extend([5, 14].map(walk));
        moves.extend([4, 10, 18, 28, 60].map(|hold| jump(0, 0, hold)));
        moves.extend([10, 25, 60].map(|hold| jump(10, 0, hold)));
        moves.extend([8, 14, 20].map(|wait| jump(0, wait, 40)));
    }
    moves
}

/// Where the player came to rest: its middle, and the Seq of what it stands on.
#[derive(Debug, Clone, Copy)]
struct Place {
    at: Vec2,
    on: u64,
}

/// How a move ends.
enum End {
    Rests(Place),
    FallsOut,
    /// There is no room for the player: squeezed between two solids, about here.
    Squeezed(Vec2),
}

/// Places this near to each other count as one.
type Spot = (i32, i32);

impl Place {
    fn spot(&self) -> Spot {
        ((self.at.x / 24.0).round() as i32, (self.at.y / 4.0).round() as i32)
    }
}

/// A copy of the game with nothing in it but the player and what never moves.
struct Walker {
    app: App,
    player: Entity,
    /// How far the level's camera looks: [left, top, right, bottom].
    bounds: [f32; 4],
}

impl Walker {
    /// `files` are data files that exist only in memory (tests).
    fn new(level: &str, files: &[(&str, &str)]) -> Result<Self, String> {
        let mut app = App::new(60);
        app.add_plugin(DefaultPlugins).add_plugin(GamePlugin);
        for (path, text) in files {
            app.world.resource_mut::<Assets>().add(path, text);
        }
        app.world.insert_resource(StartLevel(level.to_string()));
        app.startup();

        let world = &mut app.world;
        let mut players = world.query_filtered::<Entity, With<Player>>();
        let Ok(player) = players.single(world) else {
            let log = world.resource::<Log>().text(None);
            return Err(format!("the level needs one player\n{log}"));
        };
        let bounds = world.query::<&Camera>().iter(world).next().and_then(|c| c.bounds);
        let bounds = bounds.unwrap_or([f32::MIN, f32::MIN, f32::MAX, f32::MAX]);
        // Enemies would be in the way, and pictures only take time.
        let mut spawned = world.query_filtered::<(Entity, Option<&Body>), With<FromLevel>>();
        let others: Vec<Entity> = spawned
            .iter(world)
            .filter(|(e, body)| *e != player && !body.is_some_and(|b| b.is_static))
            .map(|(e, _)| e)
            .collect();
        for e in others {
            world.despawn(e);
        }
        let mut walker = Self { app, player, bounds };
        walker.tick(0.0, false); // the first tick puts everything in its place
        Ok(walker)
    }

    /// One tick with the keys that go `dir` held (0: none), and maybe a jump.
    fn tick(&mut self, dir: f32, jump: bool) {
        let mut actions = self.app.world.resource_mut::<ActionState>();
        actions.down.clear();
        if dir != 0.0 {
            actions.down.insert(if dir < 0.0 { "move_left" } else { "move_right" }.to_string());
        }
        if jump {
            actions.just_pressed.insert("jump".to_string());
        }
        self.app.tick();
    }

    fn constants(&self) -> &Constants {
        self.app.world.resource::<Constants>()
    }

    fn get<T: Component>(&self) -> &T {
        self.app.world.get::<T>(self.player).expect("the player has it")
    }

    /// Puts the player somewhere, standing still.
    fn put(&mut self, at: Vec2) {
        let mut player = self.app.world.entity_mut(self.player);
        player.get_mut::<Transform>().expect("a player is somewhere").pos = at;
        player.get_mut::<Velocity>().expect("a player moves").v = Vec2::ZERO;
        player.get_mut::<Runner>().expect("a player runs").jump_buffer_left = 0.0;
        for _ in 0..3 {
            self.tick(0.0, false);
        }
    }

    /// Lets go of the keys until the player stands still, and not only for a moment:
    /// falling past a corner can look like standing on it.
    fn rest(&mut self) -> End {
        let mut still = 0;
        for _ in 0..self.constants().map_check.falling {
            self.tick(0.0, false);
            let ground = self.get::<Grounded>().ground;
            let Some(ground) = ground.filter(|_| self.get::<Velocity>().v.x == 0.0) else {
                still = 0;
                continue;
            };
            still += 1;
            if still == 3 && self.is_inside_something() {
                break;
            }
            if still == 3 {
                let on = self.app.world.get::<Seq>(ground).map_or(0, |seq| seq.0);
                return End::Rests(Place { at: self.get::<Transform>().pos, on });
            }
        }
        if self.get::<Velocity>().v.y > self.constants().world.max_fall * 0.9 {
            End::FallsOut
        } else {
            End::Squeezed(self.get::<Transform>().pos)
        }
    }

    /// Whether something solid overlaps the player by more than one tick of gravity
    /// pulls it into the ground: then it cannot be pushed out, there is no room.
    fn is_inside_something(&self) -> bool {
        self.app.world.resource::<Contacts>().touching.iter().any(|t| {
            let other = if t.a == self.player { t.b } else { t.a };
            (t.a == self.player || t.b == self.player)
                && t.contact.depth > 0.75
                && self.app.world.get::<Collider>(other).is_some_and(|c| !c.sensor)
        })
    }

    /// Puts the player at `from` and does what the move says.
    fn try_move(&mut self, from: Vec2, m: &Move) -> End {
        self.put(from);
        for _ in 0..m.run_up {
            self.tick(m.dir, false);
        }
        if m.jump {
            self.tick(if m.wait > 0 { 0.0 } else { m.dir }, true);
            for _ in 0..m.wait {
                self.tick(0.0, false);
            }
        }
        for _ in 0..m.hold {
            self.tick(m.dir, false);
            if m.jump && self.get::<Grounded>().on_ground {
                break;
            }
        }
        self.rest()
    }

    /// Runs `dir` for a while; where it was stopped although the way went on.
    fn trips(&mut self, from: Vec2, dir: f32) -> Option<Vec2> {
        self.put(from);
        let full = self.get::<Runner>().run_speed;
        let (mut last, mut stopped): (f32, Option<Vec2>) = (0.0, None);
        for _ in 0..90 {
            self.tick(dir, false);
            let (at, speed) = (self.get::<Transform>().pos, self.get::<Velocity>().v.x.abs());
            if last > full * 0.6 && speed < full * 0.25 {
                stopped = Some(at);
            }
            last = speed;
            // A wall also stops it; but then it does not get any further.
            if stopped.is_some_and(|s| (at.x - s.x).abs() > 24.0 && (at.y - s.y).abs() < 2.0) {
                return stopped;
            }
        }
        None
    }

    /// Every piece the player could stand on: its Seq, and its name and position.
    /// Only level tops, inside the camera's bounds, with room for more than a toe.
    fn pieces(&mut self) -> BTreeMap<u64, (String, bool)> {
        let half = self.get::<Collider>().half_size(self.get::<GlobalTransform>().scale);
        let [left, top, right, bottom] = self.bounds;
        let on_the_map = |p: Vec2| (left..=right).contains(&p.x) && (top..=bottom).contains(&p.y);
        let world = &mut self.app.world;
        let mut q = world.query::<(Entity, &Seq, &Collider, &Body, &GlobalTransform)>();
        let solids: Vec<_> = q.iter(world).filter(|s| s.3.is_static && !s.2.sensor).collect();
        let fits = |middle: Vec2| {
            let body = Collider::rect(2.0 * half.x - 1.0, 2.0 * half.y - 1.0);
            let body = body.shape.place(&GlobalTransform { pos: middle, rot: 0.0, scale: 1.0 });
            !solids.iter().any(|(_, _, c, _, t)| contact(&body, &c.shape.place(t)).is_some())
        };
        let mut pieces = BTreeMap::new();
        for (e, seq, collider, _, global) in &solids {
            let mut room = false;
            if let Some(b) = Aabb::of(&collider.shape.place(global)).filter(|_| global.rot == 0.0) {
                let steps = ((b.max.x - b.min.x) / 8.0) as i32;
                let middle = |i: i32| Vec2::new(b.min.x + 8.0 * i as f32, b.min.y - half.y);
                let stands = |i: &i32| on_the_map(middle(*i)) && fits(middle(*i));
                room = (0..=steps).filter(stands).take(3).count() == 3;
            }
            pieces.insert(seq.0, (describe(world, *e), room));
        }
        pieces
    }
}

/// "ledge at [868, 1110]": its name, and the `at` of its line in the level.
fn describe(world: &World, e: Entity) -> String {
    let mut root = e;
    while let Some(child_of) = world.get::<ChildOf>(root) {
        root = child_of.parent(); // a part of something: the level only has the whole
    }
    let name = world.get::<Name>(root).map_or("something", |n| n.as_str());
    let at = world.get::<Transform>(root).map_or(Vec2::ZERO, |t| t.pos);
    format!("{name} at [{}, {}]", at.x, at.y)
}

/// Gives the jobs to the walkers, each on its own thread. The results are in the
/// order of the jobs, so every run finds the same.
fn share<J: Sync, R: Send>(
    walkers: &mut [Walker],
    jobs: &[J],
    work: impl Fn(&mut Walker, &J) -> R + Sync,
) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::new());
    std::thread::scope(|threads| {
        for walker in walkers {
            threads.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed); // the next job nobody has
                    let Some(job) = jobs.get(i) else { break };
                    let result = work(walker, job);
                    done.lock().unwrap().push((i, result));
                }
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|(i, _)| *i);
    done.into_iter().map(|(_, result)| result).collect()
}

/// Everything found by trying every move from every place.
#[derive(Default)]
struct Explored {
    moves: usize,
    places: BTreeMap<Spot, Place>,
    /// The places from which a move ended at this one.
    came_from: BTreeMap<Spot, BTreeSet<Spot>>,
    /// Onto a piece -> from another piece -> how many moves did that.
    ways: BTreeMap<u64, BTreeMap<u64, u32>>,
    /// The pieces from which somebody fell out of the map.
    falls: BTreeSet<u64>,
    /// Where somebody was squeezed, roughly -> one exact position.
    cracks: BTreeMap<[i32; 2], Vec2>,
}

/// From the start outwards: every round tries every move from the places that the
/// round before has found, until there are no new ones.
fn explore(walkers: &mut [Walker], start: Place) -> Explored {
    let moves = every_move();
    let mut all = Explored::default();
    all.places.insert(start.spot(), start);
    let mut new = vec![start];
    while !new.is_empty() {
        let ends = share(walkers, &new, |walker, place| {
            moves.iter().map(|m| walker.try_move(place.at, m)).collect::<Vec<_>>()
        });
        let mut next = Vec::new();
        for (from, ends) in new.iter().zip(ends) {
            all.moves += ends.len();
            for end in ends {
                match end {
                    End::Rests(place) => {
                        all.came_from.entry(place.spot()).or_default().insert(from.spot());
                        if place.on != from.on {
                            let from = all.ways.entry(place.on).or_default().entry(from.on);
                            *from.or_default() += 1;
                        }
                        if let Entry::Vacant(free) = all.places.entry(place.spot()) {
                            free.insert(place);
                            next.push(place);
                        }
                    }
                    End::FallsOut => {
                        all.falls.insert(from.on);
                    }
                    End::Squeezed(at) => {
                        // Shaking in the same crack is never exactly the same position.
                        let about = (at / 64.0).round().as_ivec2().to_array();
                        all.cracks.entry(about).or_insert(at);
                    }
                }
            }
        }
        new = next;
    }
    all
}

impl Explored {
    /// The places from which there is a way to `start`: from there backwards.
    fn can_return(&self, start: Spot) -> BTreeSet<Spot> {
        let mut found = BTreeSet::from([start]);
        let mut todo = vec![start];
        while let Some(spot) = todo.pop() {
            for from in self.came_from.get(&spot).into_iter().flatten() {
                if found.insert(*from) {
                    todo.push(*from);
                }
            }
        }
        found
    }
}

/// Checks a level; `files` are data files that exist only in memory (tests).
pub fn check_map(level: &str, files: &[(&str, &str)]) -> Result<Report, String> {
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let threads = threads.saturating_sub(2).max(1); // leave some for everything else
    let mut walkers =
        (0..threads).map(|_| Walker::new(level, files)).collect::<Result<Vec<_>, _>>()?;
    let pieces = walkers[0].pieces();
    let name = |seq: &u64| pieces.get(seq).map_or("something", |(name, _)| name.as_str());
    let End::Rests(start) = walkers[0].rest() else {
        return Err("the player does not land anywhere at the start".to_string());
    };

    let comfortable = walkers[0].constants().map_check.comfortable;
    let explored = explore(&mut walkers, start);
    let can_return = explored.can_return(start.spot());
    let Explored { moves, places, came_from, ways, falls, cracks } = &explored;
    let mut report = Report { places: places.len(), moves: *moves, ..Default::default() };
    report.falls = falls.iter().map(|on| format!("off the {}, out of the map", name(on))).collect();
    let squeezed =
        |at: &Vec2| format!("near x {:.0}, y {:.0}: too narrow for the player", at.x, at.y);
    report.cracks = cracks.values().map(squeezed).collect();

    // Only where one gets into a trap: everything further in is trapped as well.
    let mut ways_in: BTreeMap<u64, BTreeSet<&str>> = BTreeMap::new();
    for (to, from) in came_from.iter().filter(|(to, _)| !can_return.contains(to)) {
        for from in from.iter().filter(|from| can_return.contains(from)) {
            ways_in.entry(places[to].on).or_default().insert(name(&places[from].on));
        }
    }
    for (on, from) in &ways_in {
        let from: Vec<&str> = from.iter().copied().collect();
        let (on, from) = (name(on), from.join(", the "));
        let text = format!("{on}: no way back to the start. One gets there from the {from}");
        report.traps.push(text);
    }

    // Pieces with room on them that nobody stands on, or only after a lucky jump.
    let stood_on: BTreeSet<u64> = places.values().map(|p| p.on).collect();
    for (seq, (name, _)) in pieces.iter().filter(|(_, (_, room))| *room) {
        let best = ways.get(seq).and_then(|from| from.values().max()).copied().unwrap_or(0);
        if !stood_on.contains(seq) {
            report.unreached.push(format!("gets onto the {name}"));
        } else if best < comfortable && start.on != *seq {
            report.hard.push(format!("{name}: only {best} of the jumps get there"));
        }
    }

    // Everybody runs both ways, each from slightly somewhere else: whether a joint
    // stops them depends on where exactly they are when they get to it.
    let runs: Vec<(Vec2, f32)> = places
        .values()
        .enumerate()
        .flat_map(|(i, p)| {
            [-1.0, 1.0].map(|dir| (p.at + Vec2::new((i % 7) as f32 * 0.61, 0.0), dir))
        })
        .collect();
    let tripped: BTreeSet<Spot> =
        share(&mut walkers, &runs, |walker, (at, dir)| walker.trips(*at, *dir))
            .into_iter()
            .flatten()
            .map(|at| Place { at, on: 0 }.spot())
            .collect();
    let text =
        |(x, y): &Spot| format!("near x {}, y {}: put a ruins/road over the joint", x * 24, y * 4);
    report.trips = tripped.iter().map(text).collect();
    Ok(report)
}
