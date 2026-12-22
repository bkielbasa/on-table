//! Effects and engine are synthesised; the music is recorded and unpacked as it plays.
use std::f32::consts::TAU;
use std::sync::Mutex;

const RATE: f32 = 44100.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Sfx { Beep, Go, Hop, Land, Hit, Clang, Splash, Boost, Fall, Lap, Win, Lose, Select, Spring, Pickup, Oops, Shield, Zap, Rocket }

impl Sfx {
    fn length(self) -> f32 {
        match self { Sfx::Win | Sfx::Lose => 1.4, Sfx::Go | Sfx::Fall => 0.8, Sfx::Boost | Sfx::Lap | Sfx::Spring | Sfx::Oops | Sfx::Rocket => 0.5, Sfx::Beep | Sfx::Clang | Sfx::Splash | Sfx::Pickup | Sfx::Shield | Sfx::Zap => 0.3, _ => 0.16 }
    }
}

struct Voice { kind: Sfx, gain: f32, t: f32, phase: f32 }

/// A little four-speed engine. Its pitch follows the revs, which take time to change, so neither
/// a gear change nor a bump makes the note jump.
struct Engine { gear: usize, revs: f32, load: f32, phase: f32, wander: f32, hiss: f32 }

/// Speeds at which the next gear goes in. It comes out again only well below that.
const SHIFT_UP: [f32; 3] = [0.3, 0.55, 0.8];
const SHIFT_GAP: f32 = 0.09;

impl Engine {
    const fn new() -> Engine { Engine { gear: 0, revs: 0.0, load: 0.0, phase: 0.0, wander: 0.0, hiss: 0.0 } }

    /// Follows the car (speed: 1 is flat out) and returns how often the engine fires, in Hz.
    fn turn(&mut self, speed: f32, load: f32, noise: f32, dt: f32) -> f32 {
        let speed = speed.max(0.0);
        if self.gear < 3 && speed > SHIFT_UP[self.gear] { self.gear += 1; }
        if self.gear > 0 && speed < SHIFT_UP[self.gear - 1] - SHIFT_GAP { self.gear -= 1; }
        let (from, to) = [(0.0, 0.3), (0.12, 0.55), (0.25, 0.8), (0.35, 1.05)][self.gear];
        let revs = ((speed - from) / (to - from)).clamp(0.0, 1.25);
        self.revs += (revs - self.revs) * dt * 11.0;
        self.load += (load - self.load) * dt * 14.0;
        // No engine runs perfectly evenly.
        self.wander += (noise - self.wander) * dt * 60.0;
        (72.0 + 95.0 * self.revs + 9.0 * self.gear as f32) * (1.0 + 0.25 * self.wander)
    }

    fn sound(&mut self, speed: f32, load: f32, noise: f32, dt: f32) -> f32 {
        let fire = self.turn(speed, load, noise, dt);
        // The cylinders are not quite alike, so the sound repeats every second firing.
        self.phase = (self.phase + fire * 0.5 * dt).fract();
        let mut s = 0.0;
        for h in 1..=20 {
            let k = h as f32;
            let f = k * fire * 0.5;
            let order = if h % 2 == 0 { 1.0 } else { 0.3 };
            // Exhaust and body ring at fixed pitches, whatever the revs.
            let ring = |at: f32, width: f32| 1.0 / (1.0 + ((f - at) / width).powi(2));
            let tone = 0.25 + ring(230.0, 110.0) + (0.25 + 0.45 * self.load) * ring(720.0, 260.0);
            let rumble = (f / 90.0).min(1.0);
            s += (TAU * (k * self.phase + 0.13 * k * k)).sin() * order * tone * rumble / k.sqrt();
        }
        // Puffs of exhaust, one per firing.
        self.hiss += (noise - self.hiss) * 0.16;
        let puff = (0.5 + 0.5 * (TAU * 2.0 * self.phase).cos()).powi(3);
        (s * 0.16 + self.hiss * puff * (0.25 + 0.35 * self.revs)) * self.load
    }
}

struct Mixer {
    voices: Vec<Voice>,
    /// Target engine speed (0 to 1), loudness, and tyre squeal.
    engine: (f32, f32, f32),
    motor: Engine,
    skid: f32,
    squeal: f32,
    seed: u32,
    music_on: bool,
    song: usize,
    /// The tune the decoder holds, how far it has faded in, and room for its samples.
    playing: Option<usize>,
    fade: f32,
    tune: Vec<f32>,
    quiet: bool,
}

static MIXER: Mutex<Mixer> = Mutex::new(Mixer {
    voices: Vec::new(), engine: (0.0, 0.0, 0.0), motor: Engine::new(), skid: 0.0, squeal: 0.0, seed: 1,
    music_on: true, song: 0, playing: None, fade: 0.0, tune: Vec::new(), quiet: false,
});

extern "C" {
    fn ontable_audio_start() -> i32;
    fn ontable_music_open(data: *const u8, size: usize) -> i32;
    fn ontable_music_read(out: *mut f32, frames: u32);
}

/// Called by the sound device for more stereo samples.
#[no_mangle]
extern "C" fn ontable_mix(out: *mut f32, frames: u32) {
    let out = unsafe { std::slice::from_raw_parts_mut(out, frames as usize * 2) };
    if let Ok(mut m) = MIXER.lock() {
        let mut tune = std::mem::take(&mut m.tune);
        tune.clear();
        tune.resize(out.len(), 0.0);
        if m.music_on {
            if m.playing != Some(m.song) {
                let data = TRACKS[m.song].0;
                unsafe { ontable_music_open(data.as_ptr(), data.len()); }
                (m.playing, m.fade) = (Some(m.song), 0.0);
            }
            unsafe { ontable_music_read(tune.as_mut_ptr(), frames); }
        }
        let gain = TRACKS[m.song].1;
        for (f, t) in out.chunks_exact_mut(2).zip(tune.chunks_exact(2)) {
            let s = m.next();
            m.fade = (m.fade + 1.0 / (0.4 * RATE)).min(1.0);
            let vol = gain * m.fade * if m.quiet { 0.55 } else { 1.0 };
            (f[0], f[1]) = (((s + t[0] * vol) * 1.1).tanh(), ((s + t[1] * vol) * 1.1).tanh());
        }
        m.tune = tune;
    }
}

/// The game plays on silently if there is no sound device.
pub fn start() -> bool { unsafe { ontable_audio_start() != 0 } }
pub fn play(kind: Sfx, gain: f32) {
    let mut m = MIXER.lock().unwrap();
    if m.voices.len() < 24 { m.voices.push(Voice { kind, gain, t: 0.0, phase: 0.0 }); }
}
pub fn engine(speed: f32, loud: f32, squeal: f32) { MIXER.lock().unwrap().engine = (speed, loud, squeal); }
pub fn toggle_music() { let mut m = MIXER.lock().unwrap(); m.music_on = !m.music_on; }
/// Which tune plays: 0 in the menus, then those for races, the last one for battles. A new one starts from its beginning.
pub fn song(k: usize) {
    let mut m = MIXER.lock().unwrap();
    m.song = k.min(TRACKS.len() - 1);
}
/// The tune for a race on the given map, and the one for battles.
pub fn race_song(map: usize) -> usize { 1 + map % (TRACKS.len() - 2) }
pub const BATTLE_SONG: usize = TRACKS.len() - 1;
/// Turns the tune down while the race is on.
pub fn quiet(on: bool) { MIXER.lock().unwrap().quiet = on; }

/// The tunes: the menus, three for races and one for battles.
/// Each with the loudness it is played at, so that all of them sound about as loud. Who wrote them: `assets/music/CREDITS.txt`.
const TRACKS: [(&[u8], f32); 5] = [
    (include_bytes!("../assets/music/menu.mp3"), 0.269),
    (include_bytes!("../assets/music/race1.mp3"), 0.141),
    (include_bytes!("../assets/music/race2.mp3"), 0.141),
    (include_bytes!("../assets/music/race3.mp3"), 0.141),
    (include_bytes!("../assets/music/battle.mp3"), 0.234),
];

fn pitch(midi: u8) -> f32 { 440.0 * 2f32.powf((midi as f32 - 69.0) / 12.0) }
fn square(p: f32, duty: f32) -> f32 { if p.fract() < duty { 1.0 } else { -1.0 } }
fn triangle(p: f32) -> f32 { 4.0 * (p.fract() - 0.5).abs() - 1.0 }

impl Mixer {
    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f32 / u32::MAX as f32 * 2.0 - 1.0
    }

    fn next(&mut self) -> f32 {
        let dt = 1.0 / RATE;
        let mut s = 0.0;

        let n = self.noise();
        s += self.motor.sound(self.engine.0, self.engine.1, n, dt) * 0.32;
        self.skid += (self.engine.2 - self.skid) * 0.0012;
        let n = self.noise();
        self.squeal = (self.squeal + (820.0 + 120.0 * n) * dt) % 64.0;
        s += (triangle(self.squeal) * 0.5 + n * 0.3) * 0.07 * self.skid;

        let mut voices = std::mem::take(&mut self.voices);
        for v in &mut voices {
            let len = v.kind.length();
            let (t, fade) = (v.t, 1.0 - v.t / len);
            let n = self.noise();
            let tune = |notes: &[u8], each: f32| { let i = ((t / each) as usize).min(notes.len() - 1); pitch(notes[i]) };
            let freq = match v.kind {
                Sfx::Beep => 440.0, Sfx::Go => 880.0, Sfx::Select => 660.0,
                Sfx::Hop => 280.0 + 2600.0 * t, Sfx::Land => 120.0 - 400.0 * t, Sfx::Hit => 150.0 - 500.0 * t,
                Sfx::Clang => 1870.0, Sfx::Spring => 190.0 + 420.0 * t + 70.0 * (t * 75.0).sin(), Sfx::Splash => 200.0 + 900.0 * t, Sfx::Boost => 200.0 + 1500.0 * t, Sfx::Fall => 1100.0 - 1100.0 * t,
                Sfx::Lap => tune(&[79, 84], 0.12),
                Sfx::Pickup => tune(&[84, 88, 91, 96], 0.06),
                Sfx::Shield => tune(&[72, 79, 84], 0.09),
                Sfx::Oops => 520.0 - 620.0 * t + 70.0 * (t * 60.0).sin(),
                Sfx::Zap => 1500.0 - 3000.0 * t + 350.0 * (t * 110.0).sin(),
                Sfx::Rocket => 420.0 + 700.0 * t,
                Sfx::Win => tune(&[72, 76, 79, 84, 79, 84, 88], 0.13),
                Sfx::Lose => tune(&[67, 64, 60, 55], 0.22),
            };
            v.phase += freq * dt;
            let w = match v.kind {
                Sfx::Land | Sfx::Hit => triangle(v.phase) * 0.7 + n * 0.45 * fade,
                Sfx::Splash => n * 0.5,
                Sfx::Boost | Sfx::Rocket => n * 0.35 + square(v.phase, 0.25) * 0.25,
                Sfx::Clang => (v.phase * TAU).sin() * 0.4 + (v.phase * TAU * 1.51).sin() * 0.3,
                Sfx::Fall | Sfx::Spring | Sfx::Oops => triangle(v.phase) * 0.6,
                _ => square(v.phase, 0.5) * 0.35,
            };
            s += w * fade * fade.sqrt() * v.gain * 0.32;
            v.t += dt;
        }
        voices.retain(|v| v.t < v.kind.length());
        self.voices = voices;

        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pitch for every sample while the speed follows `speed(seconds)`, and the number of gear changes.
    fn listen(seconds: f32, speed: impl Fn(f32) -> f32) -> (Vec<f32>, usize) {
        let (mut e, mut shifts) = (Engine::new(), 0);
        let pitch = (0..(seconds * RATE) as usize).map(|i| {
            let before = e.gear;
            let f = e.turn(speed(i as f32 / RATE), 1.0, 0.0, 1.0 / RATE);
            shifts += (e.gear != before) as usize;
            f
        }).collect();
        (pitch, shifts)
    }

    #[test]
    fn engine_note_glides_through_the_gears() {
        let (pitch, shifts) = listen(3.0, |t| t / 2.5);
        assert_eq!(shifts, 3);
        for w in pitch.windows(442) { assert!((w[441] - w[0]).abs() < 12.0, "jump of {} Hz in 10 ms", w[441] - w[0]); }
    }

    #[test]
    fn engine_does_not_hunt_between_gears() {
        for at in SHIFT_UP {
            let (_, shifts) = listen(4.0, |t| at + 0.03 * (t * 12.0).sin());
            assert!(shifts <= 3, "{shifts} changes around {at}");
        }
    }

    #[test]
    fn every_tune_unpacks_and_is_about_as_loud_as_the_others() {
        assert!((0..9).all(|m| (1..BATTLE_SONG).contains(&race_song(m))));
        let _hold = MIXER.lock().unwrap();
        for (k, (data, gain)) in TRACKS.iter().enumerate() {
            assert!(unsafe { ontable_music_open(data.as_ptr(), data.len()) } != 0, "tune {k}");
            let mut out = vec![0.0f32; 2 * 44100 * 20];
            unsafe { ontable_music_read(out.as_mut_ptr(), 44100 * 20); }
            let rms = (out.iter().map(|s| s * s).sum::<f32>() / out.len() as f32).sqrt() * gain;
            assert!((0.03..0.12).contains(&rms), "tune {k} plays at {rms}");
        }
    }

    #[test]
    fn mix_is_audible_and_never_clips() {
        for k in [Sfx::Go, Sfx::Hit, Sfx::Boost, Sfx::Win, Sfx::Fall] { play(k, 1.0); }
        engine(1.3, 1.0, 1.0);
        let mut out = vec![0.0f32; 2 * 44100 * 3];
        ontable_mix(out.as_mut_ptr(), 44100 * 3);
        assert!(out.iter().all(|s| s.is_finite() && s.abs() < 1.0));
        assert!(out.iter().any(|s| s.abs() > 0.05));
    }
}
