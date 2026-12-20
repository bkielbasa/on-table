use super::shape::to_local;
use super::track::{Goo, Track, BOOST_HALF, STEP};
use macroquad::math::{vec2, Vec2};

pub const TOP_SPEED: f32 = 640.0;
pub const ACCEL: f32 = 640.0;
const BRAKE: f32 = 1000.0;
const REVERSE_SPEED: f32 = 220.0;
const TURN: f32 = 3.2;
pub const GRAVITY: f32 = 1400.0;
const HOP: f32 = 310.0;
const SPRING: f32 = 520.0;
const LOW_HEIGHT: f32 = 13.0;
pub const SPIN_TIME: f32 = 0.8;
/// How long a snail lasts, and the share of its top speed a car is left with.
pub const SNAIL_TIME: f32 = 4.0;
const SNAIL_PACE: f32 = 0.3;
const FALL_TIME: f32 = 1.0;
/// Further than this past the road edge and driving stops counting as progress.
const STRAY: f32 = 230.0;

/// Number of different cars to choose from. The first `PLAIN` differ in colour only.
pub const PAINTS: usize = 8;
pub const PLAIN: usize = 5;

/// Something picked up from a box on the road.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Item {
    /// A burst of speed.
    Turbo,
    /// A slick left behind; whoever drives into it spins.
    Oil,
    /// Stops the next slick or snail.
    Shield,
    /// Slows down the car ahead; for the leader, the car behind.
    Snail,
    /// A jump further along the road.
    Teleport,
    /// A box left behind that looks like a bonus and spins whoever takes it.
    Trap,
    /// Spins every car close by.
    Shock,
    /// Flies straight ahead and spins the first car it meets.
    Rocket,
}

impl Item {
    pub const ALL: [Item; 8] = [Item::Turbo, Item::Oil, Item::Shield, Item::Snail, Item::Teleport, Item::Trap, Item::Shock, Item::Rocket];
    pub fn code(item: Option<Item>) -> u8 { item.map_or(0, |i| 1 + Item::ALL.iter().position(|&a| a == i).unwrap() as u8) }
    pub fn from_code(c: usize) -> Option<Item> { c.checked_sub(1).and_then(|k| Item::ALL.get(k).copied()) }
}

/// How a kind of car differs from the plain one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tune {
    pub top: f32,
    pub accel: f32,
    pub turn: f32,
    pub grip: f32,
    /// Share of the trouble from spills and from leaving the road that this car still has.
    pub rough: f32,
}

impl Tune {
    pub const PLAIN: Tune = Tune { top: 1.0, accel: 1.0, turn: 1.0, grip: 1.0, rough: 1.0 };
    pub fn of(paint: usize) -> Tune {
        match paint {
            // The racer: fast, but slow to get going and loose in the bends.
            5 => Tune { top: 1.06, accel: 0.9, turn: 0.95, grip: 0.8, rough: 1.15 },
            // The truck: shrugs off mud and tablecloth, but tops out early.
            6 => Tune { top: 0.965, accel: 1.15, turn: 1.0, grip: 1.3, rough: 0.45 },
            // The champion's car: a little better at everything.
            7 => Tune { top: 1.025, accel: 1.06, turn: 1.05, grip: 1.1, rough: 0.9 },
            _ => Tune::PLAIN,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    /// -1 brakes or reverses, 1 accelerates.
    pub throttle: f32,
    /// -1 left, 1 right.
    pub steer: f32,
    pub hop: bool,
    /// Use whatever was picked up.
    pub item: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event { Hop, Spring, Land, Hit(f32), Bump, Splash(Goo), Boost, Fall, Respawn, Lap, Finish, Crate, Pickup(Item), Use(Item), Spin, Slowed, Blocked, /// Left the given place by teleport.
    Warp(Vec2), /// Lost a life in a battle.
    Life, /// Lost the last one.
    Out }

#[derive(Clone, Debug)]
pub struct Car {
    pub pos: Vec2,
    pub vel: Vec2,
    pub heading: f32,
    pub z: f32,
    pub vz: f32,
    pub grounded: bool,
    /// Seconds spent falling off the table, if falling.
    pub falling: Option<f32>,
    /// Distance driven along the track; negative before the start line.
    pub progress: f32,
    /// Sideways distance from the centreline, positive to the right.
    pub lateral: f32,
    /// Remaining seconds of no car contact after a respawn.
    pub ghost: f32,
    pub boost: f32,
    pub goo: Option<Goo>,
    /// Sideways sliding speed, for skid marks and sound.
    pub slip: f32,
    /// Engine strength, 1.0 for the player.
    pub power: f32,
    pub tune: Tune,
    pub item: Option<Item>,
    /// Seconds of protection left.
    pub shield: f32,
    /// Seconds of crawling left after a snail.
    pub slow: f32,
    /// Seconds of spinning left after a slick.
    pub spin: f32,
    /// Counts the items used, what the last one was and whom it was aimed at, for other computers.
    pub used: u8,
    pub last: Option<Item>,
    pub aim: u8,
    pub lost: f32,
    pub wrong_way: f32,
    /// In a battle there is no way round: the car may go anywhere on the table.
    pub free: bool,
    pub finished: Option<f32>,
    pub laps: Vec<f32>,
    bump_wait: f32,
    hop_wait: f32,
    /// How far from `pos` the car is drawn; hides small corrections that arrive over the network.
    pub offset: Vec2,
    // Previous step, so drawing can blend between steps.
    pub old: (Vec2, f32, f32),
}

/// Everything another computer needs to know about a car.
#[derive(Clone, Debug, PartialEq)]
pub struct CarState {
    pub pos: Vec2,
    pub vel: Vec2,
    pub heading: f32,
    pub z: f32,
    pub vz: f32,
    pub grounded: bool,
    pub falling: Option<f32>,
    pub progress: f32,
    pub ghost: f32,
    pub boost: f32,
    pub finished: Option<f32>,
    pub laps: Vec<f32>,
    pub throttle: f32,
    pub steer: f32,
    pub item: Option<Item>,
    pub shield: f32,
    pub slow: f32,
    pub spin: f32,
    pub used: u8,
    pub last: Option<Item>,
    pub aim: u8,
}

impl Car {
    pub fn state(&self, input: Input) -> CarState {
        CarState {
            pos: self.pos, vel: self.vel, heading: self.heading, z: self.z, vz: self.vz, grounded: self.grounded, falling: self.falling,
            progress: self.progress, ghost: self.ghost, boost: self.boost, finished: self.finished, laps: self.laps.clone(),
            throttle: input.throttle, steer: input.steer,
            item: self.item, shield: self.shield, slow: self.slow, spin: self.spin, used: self.used, last: self.last, aim: self.aim,
        }
    }

    /// Takes over a state that is `age` seconds old and works out where the car is by now.
    pub fn apply(&mut self, s: &CarState, track: &Track, rollers: &[Vec2], age: f32) {
        let shown = self.pos + self.offset;
        (self.pos, self.vel, self.heading, self.z, self.vz) = (s.pos, s.vel, s.heading, s.z, s.vz);
        (self.grounded, self.falling, self.progress, self.ghost, self.boost) = (s.grounded, s.falling, s.progress, s.ghost, s.boost);
        (self.finished, self.laps) = (s.finished, s.laps.clone());
        (self.item, self.shield, self.slow, self.spin, self.used, self.last, self.aim) = (s.item, s.shield, s.slow, s.spin, s.used, s.last, s.aim);
        self.lost = 0.0;
        let input = Input { throttle: s.throttle, steer: s.steer, ..Input::default() };
        for _ in 0..(age.clamp(0.0, 0.25) / super::DT) as usize { self.step(input, track, rollers, super::DT, &mut vec![]); }
        self.old = (self.pos, self.heading, self.z);
        // Small corrections fade out; after a respawn the car simply appears.
        let gap = shown - self.pos;
        self.offset = if gap.length() < 150.0 { gap } else { Vec2::ZERO };
    }
    pub fn new(track: &Track, progress: f32, side: f32) -> Car {
        let i = track.wrap((progress / STEP).round() as isize);
        let pos = track.center[i] + track.dirs[i].perp() * side;
        let heading = track.dirs[i].to_angle();
        Car {
            pos, vel: Vec2::ZERO, heading, z: 0.0, vz: 0.0, grounded: true, falling: None, progress, lateral: side,
            ghost: 0.0, boost: 0.0, goo: None, slip: 0.0, power: 1.0, tune: Tune::PLAIN, item: None, shield: 0.0, slow: 0.0, spin: 0.0, used: 0, last: None, aim: u8::MAX, lost: 0.0, wrong_way: 0.0, free: false, finished: None,
            laps: vec![], bump_wait: 0.0, hop_wait: 0.0, offset: Vec2::ZERO, old: (pos, heading, 0.0),
        }
    }

    pub fn forward(&self) -> Vec2 { Vec2::from_angle(self.heading) }
    pub fn speed(&self) -> f32 { self.vel.length() }
    /// False right after hitting cutlery.
    pub fn bump_free(&self) -> bool { self.bump_wait == 0.0 }
    pub fn sample(&self) -> f32 { self.progress / STEP }

    /// The surface below the car: None over the floor.
    fn ground(&self, track: &Track) -> Option<f32> {
        if let Some(r) = track.ramps.iter().find(|r| r.shape().sdf(self.pos) < 0.0) {
            let h = r.height_at(self.pos);
            if self.z >= h - 14.0 { return Some(h); }
        }
        track.on_table(self.pos).then_some(0.0)
    }

    pub fn step(&mut self, input: Input, track: &Track, rollers: &[Vec2], dt: f32, out: &mut Vec<Event>) {
        self.old = (self.pos, self.heading, self.z);
        self.offset *= 1.0 - (10.0 * dt).min(1.0);
        for t in [&mut self.ghost, &mut self.boost, &mut self.bump_wait, &mut self.hop_wait, &mut self.shield, &mut self.slow, &mut self.spin] {
            *t = (*t - dt).max(0.0);
        }
        if let Some(t) = self.falling {
            self.vel *= 1.0 - 0.8 * dt;
            self.pos += self.vel * dt;
            self.heading += 2.5 * dt;
            self.falling = Some(t + dt);
            if t + dt >= FALL_TIME { self.respawn(track, out); }
            return;
        }

        self.drive(input, track, dt, out);
        for w in track.winds.iter().filter(|w| w.covers(self.pos)) { self.vel += Vec2::from_angle(w.ang) * w.force * dt; }
        for m in &track.magnets { self.vel += m.pull(self.pos) * dt; }
        self.pos += self.vel * dt;
        self.vertical(track, dt, out);
        if self.falling.is_some() { return; }
        self.collide(track, rollers, out);
        self.follow_track(track, dt, out);
    }

    fn drive(&mut self, input: Input, track: &Track, dt: f32, out: &mut Vec<Event>) {
        let fwd = self.forward();
        let mut along = self.vel.dot(fwd);
        let mut across = self.vel.dot(fwd.perp());
        self.slip = 0.0;
        let before = self.goo;
        self.goo = if self.grounded && self.z < 2.0 { track.goo_at(self.pos) } else { None };
        if let (Some(g), true) = (self.goo, self.goo != before) { out.push(Event::Splash(g)); }

        if self.grounded {
            let (grip, pull, top) = match self.goo {
                Some(g) if g.is_slippery() => (0.9, 0.45, 1.0),
                Some(Goo::Jam) => (9.0, 0.8, 0.45),
                Some(_) => (12.0, 0.8, 0.35),
                None if self.lateral.abs() > track.half_width + 15.0 => (6.0, 0.95, 0.78),
                None => (7.0, 1.0, 1.0),
            };
            let tune = self.tune;
            let ease = |v: f32| (1.0 - (1.0 - v) * tune.rough).max(0.1);
            let (mut grip, mut pull, mut top) = (grip * tune.grip, ease(pull), ease(top));
            if self.slow > 0.0 { top *= SNAIL_PACE; }
            if self.spin > 0.0 { (grip, pull) = (0.6, 0.15); }
            let boost = if self.boost > 0.0 { 1.4 } else { 1.0 };
            let top = TOP_SPEED * self.power * tune.top * top * boost;
            if input.throttle > 0.0 {
                along += ACCEL * self.power * tune.accel * pull * boost * boost * input.throttle * dt;
            } else if input.throttle < 0.0 {
                if along > 10.0 { along -= BRAKE * pull * -input.throttle * dt; }
                else if along > -REVERSE_SPEED { along -= ACCEL * 0.7 * pull * -input.throttle * dt; }
            }
            // Drag settles the car at its top speed; above that it bites harder.
            let drag = ACCEL * tune.accel / (TOP_SPEED * tune.top) * along + if along > top { (along - top) * if self.slow > 0.0 { 9.0 } else { 4.0 } } else { 0.0 };
            along -= drag * dt * if input.throttle == 0.0 { 1.2 } else { pull };
            across *= (-grip * dt).exp();
            self.slip = across.abs();
            self.vel = fwd * along + fwd.perp() * across;

            let rate = (along / 170.0).clamp(-1.0, 1.0) * (1.0 - 0.25 * (along.abs() / TOP_SPEED).min(1.0));
            self.heading += input.steer.clamp(-1.0, 1.0) * TURN * tune.turn * rate * dt;
            // One full turn on a slick.
            if self.spin > 0.0 { self.heading += std::f32::consts::TAU / SPIN_TIME * dt.min(self.spin); }

            if input.hop && self.hop_wait == 0.0 {
                self.vz = self.vz.max(0.0) + HOP;
                self.grounded = false;
                self.hop_wait = 0.55;
                out.push(Event::Hop);
            }
            if self.z < 5.0 && track.springs.iter().any(|s| s.shape().sdf(self.pos) < 0.0) {
                self.vz = SPRING;
                self.grounded = false;
                self.hop_wait = 0.3;
                out.push(Event::Spring);
            }
            for b in &track.boosts {
                let l = to_local(self.pos, b.pos, b.ang).abs();
                if self.boost < 0.4 && self.z < 5.0 && l.x < BOOST_HALF.x && l.y < BOOST_HALF.y {
                    self.boost = 0.75;
                    out.push(Event::Boost);
                }
            }
        } else {
            // A little control in the air, as a toy car should have.
            self.heading += input.steer.clamp(-1.0, 1.0) * TURN * 0.35 * dt;
        }
    }

    fn vertical(&mut self, track: &Track, dt: f32, out: &mut Vec<Event>) {
        let ground = self.ground(track);
        if self.grounded {
            match ground {
                Some(g) if g > self.z - 5.0 => {
                    self.vz = ((g - self.z) / dt).max(0.0);
                    self.z = g;
                }
                Some(_) => self.grounded = false,
                None if self.z > 2.0 => self.grounded = false,
                None => self.fall(out),
            }
            return;
        }
        self.vz -= GRAVITY * dt;
        self.z += self.vz * dt;
        match ground {
            Some(g) if self.z <= g => {
                if self.vz < -180.0 { out.push(Event::Land); }
                self.z = g;
                self.vz = 0.0;
                self.grounded = true;
            }
            None if self.z < -4.0 => self.fall(out),
            _ => {}
        }
    }

    fn fall(&mut self, out: &mut Vec<Event>) {
        self.falling = Some(0.0);
        self.grounded = false;
        out.push(Event::Fall);
    }

    pub fn respawn(&mut self, track: &Track, out: &mut Vec<Event>) {
        let now = track.wrap(self.sample().floor() as isize);
        let i = track.respawn_index(now);
        let back = (now + track.center.len() - i) % track.center.len();
        self.progress = (self.sample().floor() - back as f32) * STEP;
        self.pos = track.center[i];
        self.heading = track.dirs[i].to_angle();
        self.vel = Vec2::ZERO;
        self.z = 60.0;
        self.vz = 0.0;
        self.lateral = 0.0;
        self.grounded = false;
        self.falling = None;
        self.ghost = 1.6;
        self.boost = 0.0;
        self.spin = 0.0;
        self.lost = 0.0;
        self.wrong_way = 0.0;
        self.old = (self.pos, self.heading, self.z);
        out.push(Event::Respawn);
    }

    /// Appears at sample `i` of the road, having driven `gain` further, at the speed it had.
    pub fn warp(&mut self, track: &Track, i: usize, gain: f32) {
        let speed = self.speed().max(300.0);
        self.progress += gain;
        self.pos = track.center[i];
        self.heading = track.dirs[i].to_angle();
        self.vel = track.dirs[i] * speed;
        (self.z, self.vz, self.grounded, self.lateral) = (24.0, 0.0, false, 0.0);
        (self.ghost, self.spin, self.lost, self.wrong_way) = (0.5, 0.0, 0.0, 0.0);
        self.offset = Vec2::ZERO;
        self.old = (self.pos, self.heading, self.z);
    }

    fn collide(&mut self, track: &Track, rollers: &[Vec2], out: &mut Vec<Event>) {
        const R: f32 = 17.0;
        for end in [15.0, -15.0] {
            for s in &track.solids {
                let p = self.pos + self.forward() * end;
                let depth = R - s.shape.sdf(p);
                if self.z < s.height && depth > 0.0 { self.bounce(s.shape.normal(p), depth, Vec2::ZERO, out); }
            }
            for r in &track.ramps {
                let p = self.pos + self.forward() * end;
                let depth = R - r.shape().sdf(p);
                if depth > 0.0 && self.z < r.height_at(p) - 20.0 { self.bounce(r.shape().normal(p), depth, Vec2::ZERO, out); }
            }
            for (i, &c) in rollers.iter().enumerate() {
                let p = self.pos + self.forward() * end;
                let depth = R + track.rollers[i].r - p.distance(c);
                if self.z < 100.0 && depth > 0.0 {
                    self.bounce((p - c).try_normalize().unwrap_or(Vec2::X), depth, (p - c).normalize_or_zero() * 120.0, out);
                }
            }
        }
        if self.z < LOW_HEIGHT && self.bump_wait == 0.0 && track.lows.iter().any(|l| l.sdf(self.pos) < 10.0) && self.speed() > 60.0 {
            self.vel *= 0.42;
            self.vz = 130.0;
            self.grounded = false;
            self.bump_wait = 0.7;
            out.push(Event::Bump);
        }
    }

    fn bounce(&mut self, n: Vec2, depth: f32, shove: Vec2, out: &mut Vec<Event>) {
        // Limited so that landing inside something slides the car out instead of teleporting it.
        self.pos += n * depth.min(6.0);
        let into = -self.vel.dot(n);
        if into > 0.0 {
            let slide = self.vel + n * into;
            self.vel = slide * (1.0 - 0.25 * (into / TOP_SPEED).min(1.0)) + n * into * 0.35 + shove;
            if into > 60.0 { out.push(Event::Hit(into)); }
        }
    }

    fn follow_track(&mut self, track: &Track, dt: f32, out: &mut Vec<Event>) {
        if self.free {
            // Wherever the car is, the nearest piece of road is where it counts as being.
            let i = (0..track.center.len()).min_by(|&a, &b| track.center[a].distance_squared(self.pos).total_cmp(&track.center[b].distance_squared(self.pos))).unwrap_or(0);
            self.progress = i as f32 * STEP;
            self.lateral = (self.pos - track.center[i]).dot(track.dirs[i].perp());
            return;
        }
        let (moved, side) = track.locate(self.pos, self.sample());
        self.lateral = side;
        let i = track.wrap(self.sample().floor() as isize);
        if side.abs() < track.half_width + STRAY && self.pos.distance(track.center[i]) < 450.0 {
            self.progress += moved * STEP;
            self.lost = 0.0;
        } else {
            self.lost += dt;
            if self.lost > 2.5 { self.respawn(track, out); return; }
        }
        let backwards = self.vel.dot(track.dirs[i]) < -90.0;
        self.wrong_way = if backwards { self.wrong_way + dt } else { 0.0 };
    }
}

/// Bumps two cars apart. Returns the strength of the hit.
pub fn car_contact(a: &mut Car, b: &mut Car) -> f32 {
    if a.falling.is_some() || b.falling.is_some() || a.ghost > 0.0 || b.ghost > 0.0 || (a.z - b.z).abs() > 26.0 { return 0.0; }
    let mut hardest = 0.0f32;
    for ea in [14.0, -14.0] {
        for eb in [14.0, -14.0] {
            let d = (a.pos + a.forward() * ea) - (b.pos + b.forward() * eb);
            let depth = 35.0 - d.length();
            if depth <= 0.0 { continue; }
            let n = d.try_normalize().unwrap_or(vec2(0.0, 1.0));
            a.pos += n * depth * 0.5;
            b.pos -= n * depth * 0.5;
            let closing = -(a.vel - b.vel).dot(n);
            if closing > 0.0 {
                a.vel += n * closing * 0.7;
                b.vel -= n * closing * 0.7;
                hardest = hardest.max(closing);
            }
        }
    }
    hardest
}
