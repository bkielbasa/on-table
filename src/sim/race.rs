use super::ai::Ai;
use super::car::{car_contact, Car, CarState, Event, Input, Item};
use super::track::{Track, STEP};
use macroquad::math::Vec2;
use std::rc::Rc;

pub const DEFAULT_LAPS: usize = 3;
pub const MAX_LAPS: usize = 5;
pub const CARS: usize = 4;
pub const COUNTDOWN: f32 = 3.0;
/// Seconds until a box that was driven through is back.
pub const CRATE_REST: f32 = 4.0;

/// Lives each car starts a battle with.
pub const LIVES: u8 = 3;
/// Seconds into a battle when only weapons are left in the boxes, and when it ends whoever is still there.
pub const BATTLE_RUSH: f32 = 120.0;
pub const BATTLE_LIMIT: f32 = 240.0;
/// How far a shock reaches, a teleport jumps, and how fast and how long a rocket flies.
pub const SHOCK_REACH: f32 = 230.0;
pub const WARP: f32 = 800.0;
pub const ROCKET_SPEED: f32 = 1500.0;
const ROCKET_LIFE: f32 = 1.0;

/// Left on the road by a driver: oil, or with `fake` a box that only looks like a bonus.
#[derive(Clone, Copy, Debug)]
pub struct Slick { pub pos: Vec2, pub owner: usize, pub age: f32, pub fake: bool }

/// A rocket on its way.
#[derive(Clone, Copy, Debug)]
pub struct Shot { pub pos: Vec2, pub vel: Vec2, pub owner: usize, pub age: f32 }

/// Who got whom and when, for telling the people concerned.
#[derive(Clone, Copy, Debug)]
pub struct Strike { pub by: usize, pub on: usize, pub time: f32, pub blocked: bool }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Difficulty { Easy, Normal, Hard }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase { Countdown, Racing }

pub struct Race {
    pub track: Rc<Track>,
    pub cars: Vec<Car>,
    /// Length of the race in laps.
    pub laps: usize,
    drivers: Vec<Ai>,
    /// The car steered by the person playing; None when the computer drives everything.
    pub player: Option<usize>,
    /// Lets the computer steer the player's car too.
    pub autopilot: bool,
    /// A second person at the same keyboard, and what they are doing with the controls.
    pub second: Option<usize>,
    pub second_input: Input,
    /// Whether there are boxes with bonuses on the road.
    pub items: bool,
    /// For each box of the track, seconds until it is back; 0 when it is there.
    pub crates: Vec<f32>,
    pub slicks: Vec<Slick>,
    pub shots: Vec<Shot>,
    /// The last few seconds of hits.
    pub strikes: Vec<Strike>,
    /// In a battle, the lives each car has left; empty in a race.
    pub lives: Vec<u8>,
    /// When each car lost its last life.
    pub gone: Vec<Option<f32>>,
    rng: u32,
    /// How long each computer driver keeps what it picked up.
    keep: Vec<f32>,
    /// Cars driven on another computer. Here they only coast along between updates.
    pub remote: Vec<bool>,
    /// What each driver is doing with the controls.
    pub inputs: Vec<Input>,
    /// Events noticed in updates from the network, reported with the next step.
    noticed: Vec<(usize, Event)>,
    /// Seconds since the race was set up, countdown included.
    pub clock: f32,
    /// Seconds since the start signal.
    pub time: f32,
    pub rollers: Vec<Vec2>,
    /// What happened during the last step, by car.
    pub events: Vec<(usize, Event)>,
    lap_start: Vec<f32>,
}

impl Race {
    pub fn new(track: Rc<Track>, player: Option<usize>, difficulty: Difficulty, laps: usize, seed: u32) -> Race {
        let cars = (0..CARS)
            .map(|i| Car::new(&track, -70.0 - 85.0 * i as f32, if i % 2 == 0 { -55.0 } else { 55.0 }))
            .collect();
        let (pace, skill) = match difficulty {
            Difficulty::Easy => (0.82, 0.55),
            Difficulty::Normal => (0.91, 0.75),
            Difficulty::Hard => (0.99, 0.93),
        };
        let drivers = (0..CARS)
            .map(|i| {
                // The fastest driver is the least careful, so the order shuffles during a race.
                let quick = [0.02, -0.01, -0.005, 0.0][i];
                let care = [-0.12, 0.05, 0.1, 0.0][i];
                Ai::new(pace + quick, (skill + care as f32).min(0.97), [-28.0, 22.0, 0.0, 10.0][i], seed.wrapping_add(i as u32 * 77 + 1))
            })
            .collect();
        let rollers = track.rollers.iter().map(|r| r.pos(0.0)).collect();
        let crates = vec![0.0; track.crates.len()];
        Race { second: None, second_input: Input::default(), items: true, crates, slicks: vec![], shots: vec![], strikes: vec![], lives: vec![], gone: vec![None; CARS], rng: seed.wrapping_mul(747796405) | 1, keep: vec![0.0; CARS], track, cars, laps, drivers, player, autopilot: false, remote: vec![false; CARS], inputs: vec![Input::default(); CARS], noticed: vec![], clock: 0.0, time: 0.0, rollers, events: vec![], lap_start: vec![0.0; CARS] }
    }

    /// One car and no end: for driving against the clock. With `autopilot` a computer driver of the given level drives.
    pub fn alone(track: Rc<Track>, difficulty: Difficulty) -> Race {
        let mut r = Race::new(track, Some(0), difficulty, usize::MAX, 1);
        for v in [&mut r.remote] { v.truncate(1); }
        r.cars = vec![Car::new(&r.track, -70.0, 0.0)];
        r.drivers.truncate(1);
        r.inputs.truncate(1);
        r.lap_start.truncate(1);
        r.gone.truncate(1);
        r.items = false;
        r
    }

    /// No laps: every car has a few lives, loses one when it is spun or falls, and the last one left wins.
    pub fn battle(track: Rc<Track>, player: Option<usize>, difficulty: Difficulty, seed: u32) -> Race {
        let mut r = Race::new(track.clone(), player, difficulty, usize::MAX, seed);
        for (i, c) in r.cars.iter_mut().enumerate() {
            // Spread round the table.
            let at = track.respawn_index(track.wrap((track.center.len() * i / CARS) as isize));
            *c = Car::new(&track, at as f32 * STEP, 0.0);
            c.free = true;
        }
        r.lives = vec![LIVES; CARS];
        r
    }

    pub fn is_battle(&self) -> bool { !self.lives.is_empty() }
    /// Out of the battle.
    pub fn out(&self, i: usize) -> bool { self.gone[i].is_some() }
    /// True when a battle has its winner.
    pub fn over(&self) -> bool { self.is_battle() && (self.time >= BATTLE_LIMIT || self.gone.iter().filter(|g| g.is_none()).count() <= 1) }

    /// The battle is decided: the best car left takes the win.
    fn crown(&mut self) {
        let w = self.order()[0];
        if self.cars.iter().all(|c| c.finished.is_none()) && !self.out(w) {
            self.cars[w].finished = Some(self.time);
            self.events.push((w, Event::Finish));
        }
    }

    fn random(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f32 / (1u32 << 24) as f32
    }

    /// Seconds into the lap car `i` is driving.
    pub fn lap_time(&self, i: usize) -> f32 { self.time - self.lap_start[i] }

    /// Trouble for car `i` caused by car `by`, unless it is shielded. Cars driven elsewhere find out for themselves.
    fn trouble(&mut self, i: usize, spin: bool, by: usize) {
        let c = &mut self.cars[i];
        if self.remote[i] || self.gone[i].is_some() || c.finished.is_some() || c.falling.is_some() || c.ghost > 0.0 || spin && c.spin > 0.0 { return; }
        let blocked = c.shield > 0.0;
        if blocked {
            c.shield = 0.0;
            self.events.push((i, Event::Blocked));
        } else if spin {
            c.spin = super::car::SPIN_TIME;
            self.events.push((i, Event::Spin));
            self.hurt(i);
        } else {
            c.slow = super::car::SNAIL_TIME;
            self.events.push((i, Event::Slowed));
        }
        self.strikes.push(Strike { by, on: i, time: self.clock, blocked });
    }

    /// In a battle, takes a life.
    fn hurt(&mut self, i: usize) {
        if !self.is_battle() || self.gone[i].is_some() { return; }
        self.lives[i] = self.lives[i].saturating_sub(1);
        self.events.push((i, Event::Life));
        if self.lives[i] > 0 { return; }
        self.gone[i] = Some(self.time);
        self.cars[i].item = None;
        self.cars[i].vel = Vec2::ZERO;
        self.events.push((i, Event::Out));
        if self.over() { self.crown(); }
    }

    /// Whom a snail from car `i` goes to: the nearest car ahead still racing, or for the leader the one behind.
    fn snail_target(&self, i: usize) -> Option<usize> {
        let ok = |k: usize| k != i && self.gone[k].is_none() && self.cars[k].finished.is_none();
        let me = self.cars[i].pos;
        if self.is_battle() {
            return (0..self.cars.len()).filter(|&k| ok(k)).min_by(|&a, &b| self.cars[a].pos.distance(me).total_cmp(&self.cars[b].pos.distance(me)));
        }
        let o = self.order();
        let at = o.iter().position(|&c| c == i)?;
        o[..at].iter().rev().copied().find(|&k| ok(k)).or_else(|| o[at + 1..].iter().copied().find(|&k| ok(k)))
    }

    /// Where a teleport takes car `i`: a sample of the road and the distance gained. None if there is no safe place.
    fn landing(&mut self, i: usize) -> Option<(usize, f32)> {
        let n = self.track.center.len();
        if self.is_battle() {
            // Anywhere, as long as nobody is there.
            for _ in 0..8 {
                let pick = (self.random() * n as f32) as usize % n;
                let j = self.track.respawn_index(pick);
                if self.cars.iter().all(|c| c.pos.distance(self.track.center[j]) > 300.0) { return Some((j, 0.0)); }
            }
            return None;
        }
        let now = self.track.wrap(self.cars[i].sample().floor() as isize);
        [WARP, WARP * 0.75, WARP * 0.5].into_iter().find_map(|ahead| {
            let j = self.track.respawn_index(self.track.wrap(now as isize + (ahead / STEP) as isize));
            let gain = (j + n - now) % n;
            (gain > 8 && gain as f32 * STEP <= ahead).then_some((j, gain as f32 * STEP))
        })
    }

    /// Spins every car near `p` except the one that set it off.
    fn shock(&mut self, p: Vec2, by: usize) {
        for k in 0..self.cars.len() {
            if k != by && self.cars[k].pos.distance(p) < SHOCK_REACH && self.cars[k].z < 60.0 { self.trouble(k, true, by); }
        }
    }

    fn use_item(&mut self, i: usize) {
        let Some(item) = self.cars[i].item else { return };
        let target = if item == Item::Snail { self.snail_target(i) } else { None };
        // A teleport with nowhere to go is kept for later.
        let jump = if item == Item::Teleport { match self.landing(i) { Some(j) => Some(j), None => return } } else { None };
        let c = &mut self.cars[i];
        c.item = None;
        (c.used, c.last, c.aim) = (c.used.wrapping_add(1), Some(item), u8::MAX);
        let (pos, fwd) = (c.pos, c.forward());
        match item {
            Item::Turbo => c.boost = 1.6,
            Item::Shield => c.shield = 8.0,
            Item::Oil | Item::Trap => self.slicks.push(Slick { pos: pos - fwd * 46.0, owner: i, age: 0.0, fake: item == Item::Trap }),
            Item::Snail => if let Some(a) = target { c.aim = a as u8; self.trouble(a, false, i); }
            Item::Teleport => if let Some((j, gain)) = jump {
                c.warp(&self.track, j, gain);
                self.events.push((i, Event::Warp(pos)));
            }
            Item::Shock => self.shock(pos, i),
            Item::Rocket => self.shots.push(Shot { pos: pos + fwd * 34.0, vel: fwd * ROCKET_SPEED, owner: i, age: 0.0 }),
        }
        self.events.push((i, Event::Use(item)));
    }

    /// Whether a computer driver should use what it holds now.
    fn worth_using(&self, i: usize) -> bool {
        let c = &self.cars[i];
        let here = self.track.wrap(c.sample() as isize);
        match c.item {
            Some(Item::Turbo) => c.grounded && !self.track.strict[here] && self.track.line_speed[self.track.wrap(here as isize + 12)] > 600.0,
            Some(Item::Shield) => true,
            Some(Item::Snail) => true,
            Some(Item::Teleport) => c.grounded && !self.track.strict[here] && self.keep[i] < -0.5,
            Some(Item::Oil | Item::Trap) => self.keep[i] < -5.0 || self.cars.iter().any(|o| (1.0..500.0).contains(&(c.progress - o.progress))),
            Some(Item::Shock) => (0..self.cars.len()).any(|k| k != i && !self.out(k) && self.cars[k].falling.is_none() && self.cars[k].pos.distance(c.pos) < SHOCK_REACH * 0.85),
            Some(Item::Rocket) => self.keep[i] < -8.0 || (0..self.cars.len()).any(|k| {
                let rel = self.cars[k].pos - c.pos;
                let (ahead, side) = (rel.dot(c.forward()), rel.dot(c.forward().perp()));
                k != i && !self.out(k) && ahead > 60.0 && ahead < 1000.0 && side.abs() < 50.0 + ahead * 0.12
            }),
            None => false,
        }
    }

    /// In a battle, a computer driver holding a weapon leaves the road to go after the nearest car.
    fn hunt(&self, i: usize, d: Input) -> Input {
        let c = &self.cars[i];
        if !matches!(c.item, Some(Item::Rocket | Item::Shock)) || !c.grounded || d.throttle < -0.9 { return d; }
        let prey = (0..self.cars.len()).filter(|&k| k != i && !self.out(k) && self.cars[k].falling.is_none() && self.cars[k].ghost == 0.0)
            .map(|k| self.cars[k].pos + self.cars[k].vel * 0.25 - c.pos)
            .filter(|rel| rel.length() < 900.0 || self.time > BATTLE_RUSH)
            .min_by(|a, b| a.length().total_cmp(&b.length()));
        let Some(rel) = prey else { return d };
        // The way there must stay on the table and clear of anything tall.
        let t = &self.track;
        let clear = (1..=8).all(|s| {
            let p = c.pos + rel * (s as f32 / 8.0);
            (t.edge_distance(p) > 60.0 || t.decks.iter().any(|k| k.sdf(p) < -30.0)) && t.solids.iter().all(|o| o.shape.sdf(p) > 34.0)
        });
        if !clear { return d; }
        let off = c.forward().angle_between(rel);
        Input { throttle: if off.abs() > 1.2 { 0.4 } else { 1.0 }, steer: (off * 3.6).clamp(-1.0, 1.0), hop: d.hop, item: false }
    }

    /// Boxes are picked up and slicks driven into.
    fn bonuses(&mut self, dt: f32) {
        for k in 0..self.crates.len() {
            if self.crates[k] > 0.0 { self.crates[k] = (self.crates[k] - dt).max(0.0); continue; }
            let p = self.track.crates[k];
            let Some(i) = (0..self.cars.len()).find(|&i| { let c = &self.cars[i]; !self.out(i) && c.falling.is_none() && c.z < 30.0 && c.pos.distance_squared(p) < 38.0 * 38.0 }) else { continue };
            self.crates[k] = CRATE_REST;
            self.events.push((i, Event::Crate));
            if self.remote[i] || self.cars[i].item.is_some() || self.cars[i].finished.is_some() { continue; }
            // The leader gets nothing to attack with.
            let chances: &[(Item, f32)] = if self.is_battle() && self.time > BATTLE_RUSH {
                &[(Item::Rocket, 0.6), (Item::Shock, 0.25), (Item::Teleport, 0.15)]
            } else if self.is_battle() {
                &[(Item::Rocket, 0.3), (Item::Shock, 0.14), (Item::Shield, 0.14), (Item::Oil, 0.12), (Item::Trap, 0.12), (Item::Teleport, 0.1), (Item::Turbo, 0.08)]
            } else if self.position(i) == 1 {
                &[(Item::Oil, 0.3), (Item::Shield, 0.3), (Item::Trap, 0.2), (Item::Turbo, 0.2)]
            } else {
                &[(Item::Turbo, 0.2), (Item::Snail, 0.18), (Item::Rocket, 0.16), (Item::Teleport, 0.12), (Item::Shield, 0.12), (Item::Oil, 0.1), (Item::Trap, 0.06), (Item::Shock, 0.06)]
            };
            let mut roll = self.random();
            let item = chances.iter().find(|c| { roll -= c.1; roll < 0.0 }).map_or(Item::Turbo, |c| c.0);
            self.cars[i].item = Some(item);
            self.keep[i] = 0.4 + 2.5 * self.random();
            self.events.push((i, Event::Pickup(item)));
        }
        for s in &mut self.slicks { s.age += dt; }
        self.slicks.retain(|s| s.age < 25.0);
        let mut k = 0;
        while k < self.slicks.len() {
            let s = self.slicks[k];
            let reach = if s.fake { 38.0 } else { 30.0 };
            let hit = (0..self.cars.len()).find(|&i| { let c = &self.cars[i]; !self.out(i) && c.grounded && c.falling.is_none() && c.ghost == 0.0 && c.z < 6.0 && c.pos.distance(s.pos) < reach && (i != s.owner || s.age > 0.7) });
            match hit {
                Some(i) => { self.slicks.swap_remove(k); self.trouble(i, true, s.owner); }
                None => k += 1,
            }
        }
        let mut k = 0;
        while k < self.shots.len() {
            let mut s = self.shots[k];
            // Rockets lean towards a car in front of them.
            let prey = (0..self.cars.len()).filter(|&i| i != s.owner && !self.out(i) && self.cars[i].falling.is_none())
                .map(|i| self.cars[i].pos - s.pos)
                .filter(|rel| rel.length() < 700.0 && s.vel.angle_between(*rel).abs() < 0.6)
                .min_by(|a, b| a.length().total_cmp(&b.length()));
            if let Some(rel) = prey { s.vel = Vec2::from_angle(s.vel.angle_between(rel).clamp(-2.5 * dt, 2.5 * dt)).rotate(s.vel); }
            s.age += dt;
            s.pos += s.vel * dt;
            self.shots[k] = s;
            let hit = (0..self.cars.len()).find(|&i| { let c = &self.cars[i]; i != s.owner && !self.out(i) && c.falling.is_none() && c.ghost == 0.0 && c.z < 45.0 && c.pos.distance(s.pos) < 32.0 });
            let wall = self.track.solids.iter().any(|o| o.height > 60.0 && o.shape.sdf(s.pos) < 4.0);
            if let Some(i) = hit { self.trouble(i, true, s.owner); }
            if hit.is_some() || wall || s.age > ROCKET_LIFE { self.shots.swap_remove(k); } else { k += 1; }
        }
    }

    pub fn phase(&self) -> Phase {
        if self.clock < COUNTDOWN { Phase::Countdown } else { Phase::Racing }
    }

    /// Lap a car is on, from 1 to the length of the race.
    pub fn lap(&self, i: usize) -> usize { (self.cars[i].laps.len() + 1).min(self.laps) }

    /// Car numbers from first to last.
    pub fn order(&self) -> Vec<usize> {
        let mut o: Vec<usize> = (0..self.cars.len()).collect();
        if self.is_battle() {
            // Most lives first, then whoever held out longest.
            o.sort_by(|&a, &b| match (self.gone[a], self.gone[b]) {
                (None, None) => self.lives[b].cmp(&self.lives[a]),
                (None, Some(_)) => std::cmp::Ordering::Less,
                (Some(_), None) => std::cmp::Ordering::Greater,
                (Some(x), Some(y)) => y.total_cmp(&x),
            });
            return o;
        }
        o.sort_by(|&a, &b| {
            let (a, b) = (&self.cars[a], &self.cars[b]);
            match (a.finished, b.finished) {
                (Some(x), Some(y)) => x.total_cmp(&y),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                _ => b.progress.total_cmp(&a.progress),
            }
        });
        o
    }

    pub fn position(&self, i: usize) -> usize { self.order().iter().position(|&c| c == i).unwrap() + 1 }

    pub fn step(&mut self, player_input: Input, dt: f32) {
        self.events.clear();
        self.events.append(&mut self.noticed);
        self.clock += dt;
        for (p, r) in self.rollers.iter_mut().zip(&self.track.rollers) { *p = r.pos(self.clock); }
        if self.phase() == Phase::Countdown { return; }
        self.time += dt;
        let now = self.clock;
        self.strikes.retain(|s| now - s.time < 4.0);
        if self.is_battle() && self.time >= BATTLE_LIMIT { self.crown(); }

        // Computer drivers try to stay near the people in the race.
        let people: Vec<f32> = (0..self.cars.len())
            .filter(|&i| (self.player == Some(i) || self.second == Some(i) || self.remote[i]) && self.cars[i].finished.is_none())
            .map(|i| self.cars[i].progress)
            .collect();
        let pace_car = (!people.is_empty()).then(|| people.iter().sum::<f32>() / people.len() as f32);
        let mut out = vec![];
        for i in 0..self.cars.len() {
            if self.out(i) { continue; }
            if self.remote[i] {
                let input = Input { hop: false, item: false, ..self.inputs[i] };
                self.cars[i].step(input, &self.track, &self.rollers, dt, &mut out);
                self.events.extend(out.drain(..).map(|e| (i, e)));
                continue;
            }
            let human = (self.player == Some(i) || self.second == Some(i)) && !self.autopilot && self.cars[i].finished.is_none();
            let input = if human {
                if self.second == Some(i) { self.second_input } else { player_input }
            } else {
                let push = match pace_car {
                    Some(p) if self.player != Some(i) && !self.is_battle() => ((p - self.cars[i].progress) / 2500.0).clamp(-1.0, 1.0) * 0.06,
                    _ => 0.0,
                };
                let d = self.drivers[i].drive(i, &self.cars, &self.track, &self.rollers, push, dt);
                let d = if self.is_battle() { self.hunt(i, d) } else { d };
                if self.drivers[i].gave_up() { self.cars[i].respawn(&self.track, &mut out); }
                self.keep[i] -= dt;
                Input { item: self.keep[i] <= 0.0 && self.worth_using(i), ..d }
            };
            if input.item && self.items && self.cars[i].falling.is_none() && self.cars[i].finished.is_none() { self.use_item(i); }
            self.inputs[i] = input;
            self.cars[i].step(input, &self.track, &self.rollers, dt, &mut out);

            let car = &mut self.cars[i];
            if car.finished.is_none() && car.progress >= (car.laps.len() + 1) as f32 * self.track.len() {
                car.laps.push(self.time - self.lap_start[i]);
                self.lap_start[i] = self.time;
                if car.laps.len() == self.laps {
                    car.finished = Some(self.time);
                    out.push(Event::Finish);
                } else {
                    out.push(Event::Lap);
                }
            }
            let fell = out.contains(&Event::Fall);
            self.events.extend(out.drain(..).map(|e| (i, e)));
            if fell { self.hurt(i); }
        }

        if self.items { self.bonuses(dt); }
        for a in 0..self.cars.len() {
            for b in a + 1..self.cars.len() {
                if self.out(a) || self.out(b) { continue; }
                let (x, y) = self.cars.split_at_mut(b);
                let hit = car_contact(&mut x[a], &mut y[0]);
                if hit > 50.0 { self.events.push((a, Event::Hit(hit))); }
            }
        }
    }

    pub fn state(&self, i: usize) -> CarState { self.cars[i].state(self.inputs[i]) }

    /// Accepts news about a car driven elsewhere, as it was when the race clock showed `clock`.
    pub fn apply(&mut self, i: usize, s: &CarState, clock: f32) {
        if !self.remote[i] { return; }
        let was = (self.cars[i].grounded, self.cars[i].finished.is_some(), self.cars[i].falling.is_some());
        self.inputs[i] = Input { throttle: s.throttle, steer: s.steer, ..Input::default() };
        let used = self.cars[i].used;
        self.cars[i].apply(s, &self.track, &self.rollers, self.clock - clock);
        if let (true, Some(item)) = (s.used != used && self.items, s.last) {
            // What the driver did with a bonus, as far as it concerns the cars we look after.
            let fwd = Vec2::from_angle(s.heading);
            let mut kept = std::mem::take(&mut self.events);
            match item {
                Item::Oil | Item::Trap => self.slicks.push(Slick { pos: s.pos - fwd * 46.0, owner: i, age: 0.0, fake: item == Item::Trap }),
                Item::Snail if (s.aim as usize) < self.cars.len() => self.trouble(s.aim as usize, false, i),
                Item::Shock => self.shock(s.pos, i),
                Item::Rocket => self.shots.push(Shot { pos: s.pos + fwd * 34.0, vel: fwd * ROCKET_SPEED, owner: i, age: 0.0 }),
                _ => {}
            }
            self.noticed.append(&mut self.events);
            self.events.append(&mut kept);
            self.noticed.push((i, Event::Use(item)));
        }
        self.lap_start[i] = s.laps.iter().sum();
        if was.0 && !s.grounded && s.vz > 200.0 { self.noticed.push((i, Event::Hop)); }
        if !was.1 && s.finished.is_some() { self.noticed.push((i, Event::Finish)); }
        if !was.2 && s.falling.is_some() { self.noticed.push((i, Event::Fall)); }
    }

    /// Follows the clock of the computer that runs the race.
    pub fn sync_clock(&mut self, target: f32) {
        let off = target - self.clock;
        self.clock += if off.abs() > 0.25 { off } else { off * 0.05 };
        self.time = (self.clock - COUNTDOWN).max(0.0);
    }

    /// Puts the player's car back on the track on request.
    pub fn rescue(&mut self, i: usize) {
        if self.phase() == Phase::Racing && !self.is_battle() && self.cars[i].falling.is_none() && self.cars[i].ghost == 0.0 {
            self.cars[i].respawn(&self.track, &mut vec![]);
        }
    }
}
