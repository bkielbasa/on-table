use super::car::{Car, Input, TOP_SPEED};
use super::track::{Track, STEP};
use macroquad::math::Vec2;

/// A computer driver. Follows the racing line with its own pace, lane and habits.
pub struct Ai {
    /// Share of top speed it aims for.
    pub pace: f32,
    /// Chance of hopping over cutlery in time.
    pub skill: f32,
    /// Preferred distance from the racing line.
    pub lane: f32,
    rng: u32,
    until_mistake: f32,
    mistake: f32,
    mistake_steer: f32,
    stuck: f32,
    reverse: f32,
    /// Progress at the last real gain, and seconds since then.
    mark: f32,
    idle: f32,
    /// Which piece of cutlery is ahead, and whether it will be hopped.
    ahead: Option<(usize, bool)>,
}

impl Ai {
    pub fn new(pace: f32, skill: f32, lane: f32, seed: u32) -> Ai {
        let mut ai = Ai {
            pace, skill, lane, rng: seed.wrapping_mul(2654435761) | 1, until_mistake: 0.0, mistake: 0.0, mistake_steer: 0.0,
            stuck: 0.0, reverse: 0.0, mark: f32::MIN, idle: 0.0, ahead: None,
        };
        ai.until_mistake = 5.0 + 8.0 * ai.random();
        ai
    }

    fn random(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f32 / (1u32 << 24) as f32
    }

    /// True when the driver has been stuck so long that it should be put back on the track.
    pub fn gave_up(&mut self) -> bool {
        let g = self.idle > 4.5;
        if g { self.idle = 0.0; }
        g
    }

    /// `push` speeds the driver up or slows it down slightly to keep the race close.
    pub fn drive(&mut self, me: usize, cars: &[Car], track: &Track, rollers: &[Vec2], push: f32, dt: f32) -> Input {
        let car = &cars[me];
        let speed = car.speed();
        let fwd = car.forward();
        let here = car.sample().round() as isize;
        let i = track.wrap(here + ((75.0 + speed * 0.23) / STEP) as isize);
        let right = track.dirs[i].perp();

        // Pick a point on the road ahead, moving aside for slower cars and rolling fruit.
        let mut target = track.line[i];
        if !track.strict[i] && !track.strict[track.wrap(here)] {
            let mut shift = self.lane;
            for (k, o) in cars.iter().enumerate() {
                if k == me || o.falling.is_some() { continue; }
                let rel = o.pos - car.pos;
                let (ahead, side) = (rel.dot(fwd), rel.dot(fwd.perp()));
                if ahead > 20.0 && ahead < 190.0 && side.abs() < 50.0 && o.speed() < speed + 30.0 {
                    shift = if side > 0.0 { -75.0 } else { 75.0 };
                }
            }
            let base = (target - track.center[i]).dot(right);
            let room = track.half_width - 38.0;
            let moved = track.center[i] + right * (base + shift).clamp(-room, room);
            let clear = track.solids.iter().all(|s| s.shape.sdf(moved) > 44.0) && track.puddles.iter().all(|g| g.sdf(moved) > 5.0);
            if clear { target = moved; }
        }
        let mut limit = track.line_speed[track.wrap(here + 2)] * (0.93 + 0.1 * self.pace);
        for (k, r) in rollers.iter().enumerate() {
            let rel = *r - car.pos;
            let (ahead, side) = (rel.dot(fwd), rel.dot(fwd.perp()));
            if ahead > 0.0 && ahead < 330.0 && side.abs() < track.rollers[k].r + 45.0 {
                // Go behind it, not across its path.
                target += fwd.perp() * if side > 0.0 { -110.0 } else { 110.0 };
                limit = limit.min(330.0);
            }
        }

        let wanted = target - car.pos;
        let error = fwd.angle_between(wanted);
        let mut steer = (error * 3.6).clamp(-1.0, 1.0);

        // Now and then, a moment of inattention.
        self.until_mistake -= dt;
        if self.until_mistake <= 0.0 {
            self.until_mistake = 6.0 + 10.0 * self.random();
            if !track.strict[track.wrap(here)] && self.random() > self.skill * 0.6 {
                self.mistake = 0.22 + 0.2 * self.random();
                self.mistake_steer = if self.random() > 0.5 { 0.8 } else { -0.8 };
            }
        }
        if self.mistake > 0.0 {
            self.mistake -= dt;
            steer = self.mistake_steer;
        }

        let top = TOP_SPEED * car.power * (self.pace + push);
        limit = limit.min(if track.strict[track.wrap(here)] { top.max(TOP_SPEED * 0.93) } else { top });
        let mut throttle = if speed < limit { 1.0 } else if speed > limit * 1.1 { -0.7 } else { 0.0 };
        if error.abs() > 1.2 && speed > 200.0 { throttle = -0.5; }

        // Cutlery: decide once per piece, then hop just before touching it.
        let mut hop = false;
        let near = track.lows.iter().position(|l| l.sdf(car.pos + car.vel * 0.3) < 25.0 || l.sdf(car.pos + car.vel * 0.11) < 12.0);
        match near {
            Some(k) => {
                if self.ahead.map(|a| a.0) != Some(k) { self.ahead = Some((k, self.random() < self.skill)); }
                let close = track.lows[k].sdf(car.pos + car.vel * 0.11) < 12.0;
                hop = close && self.ahead == Some((k, true)) && car.bump_free();
            }
            None => self.ahead = None,
        }

        self.idle += dt;
        if car.progress > self.mark + 120.0 || car.progress < self.mark - 400.0 {
            self.mark = car.progress;
            self.idle = 0.0;
        }
        // Back out when wedged against something.
        if speed < 45.0 && car.falling.is_none() {
            self.stuck += dt;
        } else {
            self.stuck = 0.0;
        }
        if self.stuck > 0.8 { self.stuck = 0.0; self.reverse = 0.7; }
        if self.reverse > 0.0 {
            self.reverse -= dt;
            return Input { throttle: -1.0, steer: -steer, ..Input::default() };
        }
        Input { throttle, steer, hop, item: false }
    }
}
