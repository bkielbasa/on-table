//! A recorded lap, to race against.
use macroquad::math::{vec2, Vec2};

/// Pictures of the car kept per second.
pub const RATE: f32 = 30.0;
const MAGIC: &[u8; 4] = b"OTG1";
/// Ten minutes: nobody's best lap is longer.
const MAX_FRAMES: usize = 18000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame { pub pos: Vec2, pub heading: f32, pub z: f32 }

#[derive(Clone, Debug, PartialEq)]
pub struct Ghost {
    /// The lap time.
    pub time: f32,
    pub frames: Vec<Frame>,
}

impl Ghost {
    /// Where the car was `t` seconds into the lap; None once the lap is over.
    pub fn at(&self, t: f32) -> Option<Frame> {
        let x = t.max(0.0) * RATE;
        let i = x as usize;
        let (a, b) = (self.frames.get(i)?, self.frames.get(i + 1)?);
        let k = x - i as f32;
        // The short way round.
        let turn = (b.heading - a.heading + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        Some(Frame { pos: a.pos.lerp(b.pos, k), heading: a.heading + turn * k, z: a.z + (b.z - a.z) * k })
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = MAGIC.to_vec();
        out.extend(self.time.to_le_bytes());
        out.extend((self.frames.len() as u32).to_le_bytes());
        for f in &self.frames {
            for v in [f.pos.x, f.pos.y, f.heading, f.z] { out.extend(v.to_le_bytes()); }
        }
        out
    }

    /// None for anything that is not a whole, sane recording.
    pub fn decode(data: &[u8]) -> Option<Ghost> {
        if data.len() < 12 || &data[..4] != MAGIC { return None; }
        let num = |at: usize| Some(f32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?)).filter(|v| v.is_finite() && v.abs() < 1e6);
        let time = num(4)?;
        let n = u32::from_le_bytes(data[8..12].try_into().ok()?) as usize;
        if n < 2 || n > MAX_FRAMES || data.len() != 12 + n * 16 || time <= 0.0 { return None; }
        let frames = (0..n).map(|k| { let at = 12 + k * 16; Some(Frame { pos: vec2(num(at)?, num(at + 4)?), heading: num(at + 8)?, z: num(at + 12)? }) }).collect::<Option<_>>()?;
        Some(Ghost { time, frames })
    }
}

/// Collects frames while a lap is driven.
#[derive(Default)]
pub struct Recorder { frames: Vec<Frame>, clock: f32 }

impl Recorder {
    /// Call every step of the simulation.
    pub fn step(&mut self, dt: f32, now: Frame) {
        if self.frames.len() as f32 <= self.clock * RATE && self.frames.len() < MAX_FRAMES - 1 { self.frames.push(now); }
        self.clock += dt;
    }

    /// The lap is over: hands out the recording and starts the next one.
    pub fn finish(&mut self, time: f32, now: Frame) -> Ghost {
        let mut frames = std::mem::take(&mut self.frames);
        frames.push(now);
        self.clock = 0.0;
        Ghost { time, frames }
    }

    pub fn clear(&mut self) { *self = Recorder::default(); }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drive(seconds: f32) -> Ghost {
        let mut r = Recorder::default();
        let at = |t: f32| Frame { pos: vec2(t * 100.0, 5.0), heading: t * 2.0, z: 0.0 };
        let dt = 1.0 / 120.0;
        let steps = (seconds / dt) as usize;
        for k in 0..steps { r.step(dt, at(k as f32 * dt)); }
        r.finish(seconds, at(seconds))
    }

    #[test]
    fn a_recording_plays_back_where_the_car_was() {
        let g = drive(10.0);
        for t in [0.0, 0.31, 4.2, 9.9] {
            let f = g.at(t).unwrap();
            assert!((f.pos.x - t * 100.0).abs() < 2.0, "{t}: {}", f.pos.x);
            assert!((f.heading - t * 2.0).abs() < 0.05);
        }
        assert_eq!(g.at(10.5), None);
        // The next lap starts from nothing.
        assert!((g.frames.len() as f32 - 10.0 * RATE).abs() < 3.0);
    }

    #[test]
    fn headings_turn_the_short_way() {
        let f = |h: f32| Frame { pos: Vec2::ZERO, heading: h, z: 0.0 };
        let g = Ghost { time: 1.0, frames: vec![f(3.1), f(-3.1)] };
        assert!((g.at(0.5 / RATE).unwrap().heading - 3.1416).abs() < 0.01);
    }

    #[test]
    fn recordings_survive_saving_and_rubbish_is_rejected() {
        let g = drive(3.0);
        let data = g.encode();
        assert_eq!(Ghost::decode(&data), Some(g));
        for n in 0..data.len() { assert_eq!(Ghost::decode(&data[..n]), None); }
        let mut bad = data.clone();
        bad[20..24].copy_from_slice(&f32::NAN.to_le_bytes());
        assert_eq!(Ghost::decode(&bad), None);
        bad = data;
        bad[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(Ghost::decode(&bad), None);
    }
}
