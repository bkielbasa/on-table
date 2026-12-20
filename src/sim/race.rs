use super::ai::Ai;
use super::car::{car_contact, Car, CarState, Event, Input, Item};
use super::track::Track;
use macroquad::math::Vec2;
use std::rc::Rc;

pub const DEFAULT_LAPS: usize = 3;
pub const MAX_LAPS: usize = 5;
pub const CARS: usize = 4;
pub const COUNTDOWN: f32 = 3.0;
/// Seconds until a box that was driven through is back.
pub const CRATE_REST: f32 = 4.0;

/// Oil left on the road by a driver.
#[derive(Clone, Copy, Debug)]
pub struct Slick { pub pos: Vec2, pub owner: usize, pub age: f32 }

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
        Race { second: None, second_input: Input::default(), items: true, crates, slicks: vec![], rng: seed.wrapping_mul(747796405) | 1, keep: vec![0.0; CARS], track, cars, laps, drivers, player, autopilot: false, remote: vec![false; CARS], inputs: vec![Input::default(); CARS], noticed: vec![], clock: 0.0, time: 0.0, rollers, events: vec![], lap_start: vec![0.0; CARS] }
    }

    /// One car and no end: for driving against the clock. With `autopilot` a computer driver of the given level drives.
    pub fn alone(track: Rc<Track>, difficulty: Difficulty) -> Race {
        let mut r = Race::new(track, Some(0), difficulty, usize::MAX, 1);
        for v in [&mut r.remote] { v.truncate(1); }
        r.cars = vec![Car::new(&r.track, -70.0, 0.0)];
        r.drivers.truncate(1);
        r.inputs.truncate(1);
        r.lap_start.truncate(1);
        r.items = false;
        r
    }

    fn random(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f32 / (1u32 << 24) as f32
    }

    /// Seconds into the lap car `i` is driving.
    pub fn lap_time(&self, i: usize) -> f32 { self.time - self.lap_start[i] }

    /// Trouble for car `i`, unless it is shielded. Cars driven elsewhere find out for themselves.
    fn trouble(&mut self, i: usize, spin: bool) {
        let c = &mut self.cars[i];
        if self.remote[i] || c.finished.is_some() || c.falling.is_some() || c.ghost > 0.0 { return; }
        if c.shield > 0.0 {
            c.shield = 0.0;
            self.events.push((i, Event::Blocked));
        } else if spin {
            c.spin = super::car::SPIN_TIME;
            self.events.push((i, Event::Spin));
        } else {
            c.slow = 2.5;
            self.events.push((i, Event::Slowed));
        }
    }

    fn use_item(&mut self, i: usize) {
        let Some(item) = self.cars[i].item.take() else { return };
        let ahead = self.position(i).checked_sub(2).map(|k| self.order()[k]);
        let c = &mut self.cars[i];
        (c.used, c.last, c.aim) = (c.used.wrapping_add(1), Some(item), u8::MAX);
        match item {
            Item::Turbo => c.boost = 1.6,
            Item::Shield => c.shield = 8.0,
            Item::Oil => { let pos = c.pos - c.forward() * 46.0; self.slicks.push(Slick { pos, owner: i, age: 0.0 }); }
            Item::Snail => if let Some(a) = ahead { c.aim = a as u8; self.trouble(a, false); }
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
            Some(Item::Snail) => self.position(i) > 1 || self.keep[i] < -6.0,
            Some(Item::Oil) => self.keep[i] < -5.0 || self.cars.iter().any(|o| (1.0..500.0).contains(&(c.progress - o.progress))),
            None => false,
        }
    }

    /// Boxes are picked up and slicks driven into.
    fn bonuses(&mut self, dt: f32) {
        for k in 0..self.crates.len() {
            if self.crates[k] > 0.0 { self.crates[k] = (self.crates[k] - dt).max(0.0); continue; }
            let p = self.track.crates[k];
            let Some(i) = self.cars.iter().position(|c| c.falling.is_none() && c.z < 30.0 && c.pos.distance_squared(p) < 38.0 * 38.0) else { continue };
            self.crates[k] = CRATE_REST;
            self.events.push((i, Event::Crate));
            if self.remote[i] || self.cars[i].item.is_some() || self.cars[i].finished.is_some() { continue; }
            // The leader gets nothing to attack with.
            let chances: &[(Item, f32)] = if self.position(i) == 1 { &[(Item::Oil, 0.4), (Item::Shield, 0.35), (Item::Turbo, 0.25)] } else { &[(Item::Turbo, 0.35), (Item::Snail, 0.25), (Item::Oil, 0.2), (Item::Shield, 0.2)] };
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
            let hit = self.cars.iter().enumerate().position(|(i, c)| c.grounded && c.falling.is_none() && c.ghost == 0.0 && c.z < 6.0 && c.pos.distance_squared(s.pos) < 30.0 * 30.0 && (i != s.owner || s.age > 0.7));
            match hit {
                Some(i) => { self.slicks.swap_remove(k); self.trouble(i, true); }
                None => k += 1,
            }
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

        // Computer drivers try to stay near the people in the race.
        let people: Vec<f32> = (0..self.cars.len())
            .filter(|&i| (self.player == Some(i) || self.second == Some(i) || self.remote[i]) && self.cars[i].finished.is_none())
            .map(|i| self.cars[i].progress)
            .collect();
        let pace_car = (!people.is_empty()).then(|| people.iter().sum::<f32>() / people.len() as f32);
        let mut out = vec![];
        for i in 0..self.cars.len() {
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
                    Some(p) if self.player != Some(i) => ((p - self.cars[i].progress) / 2500.0).clamp(-1.0, 1.0) * 0.06,
                    _ => 0.0,
                };
                let d = self.drivers[i].drive(i, &self.cars, &self.track, &self.rollers, push, dt);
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
            self.events.extend(out.drain(..).map(|e| (i, e)));
        }

        if self.items { self.bonuses(dt); }
        for a in 0..self.cars.len() {
            for b in a + 1..self.cars.len() {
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
            match item {
                Item::Oil => self.slicks.push(Slick { pos: s.pos - Vec2::from_angle(s.heading) * 46.0, owner: i, age: 0.0 }),
                Item::Snail if (s.aim as usize) < self.cars.len() => {
                    let mut kept = std::mem::take(&mut self.events);
                    self.trouble(s.aim as usize, false);
                    self.noticed.append(&mut self.events);
                    self.events.append(&mut kept);
                }
                _ => {}
            }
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
        if self.phase() == Phase::Racing && self.cars[i].falling.is_none() && self.cars[i].ghost == 0.0 {
            self.cars[i].respawn(&self.track, &mut vec![]);
        }
    }
}
