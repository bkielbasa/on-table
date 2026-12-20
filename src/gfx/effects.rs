//! Things that only matter to the eye: dust, skid marks and loose cereal.
use super::paint::{color, hash, Sprite};
use super::props::CEREAL;
use macroquad::prelude::*;
use on_table::sim::{track::Goo, Event, Item, Race, Track};

struct Bit { pos: Vec2, vel: Vec2, life: f32, full: f32, size: f32, grow: f32, color: Color }
struct Loose { pos: Vec2, vel: Vec2, color: Color, sink: f32 }
struct Skid { a: Vec2, b: Vec2, w: f32, color: Color }

pub struct Effects {
    bits: Vec<Bit>,
    cereal: Vec<Loose>,
    skids: Vec<Skid>,
    oldest_skid: usize,
    wheels: Vec<Option<[Vec2; 2]>>,
    pub shake: f32,
}

impl Effects {
    pub fn new(t: &Track) -> Effects {
        let mut cereal = vec![];
        for i in (0..t.center.len()).step_by(3) {
            for side in [-1.0, 1.0] {
                let k = i as i32 * 2 + side as i32;
                let pos = t.center[i] + t.dirs[i].perp() * side * (t.half_width + 8.0 + 8.0 * hash(k, 3)) + t.dirs[i] * 14.0 * hash(k, 4);
                let clear = t.edge_distance(pos) > 15.0 && t.solids.iter().all(|s| s.shape.sdf(pos) > 12.0) && t.ramps.iter().all(|r| r.shape().sdf(pos) > 10.0);
                // None inside the road: in the crook of a hairpin or where the road crosses itself.
                let clear = clear && t.center.iter().all(|c| c.distance(pos) > t.half_width - 4.0);
                if clear { cereal.push(Loose { pos, vel: Vec2::ZERO, color: color(CEREAL[(i / 3 / 4) % 4], 1.0), sink: 0.0 }); }
            }
        }
        Effects { bits: vec![], cereal, skids: vec![], oldest_skid: 0, wheels: vec![None; 8], shake: 0.0 }
    }

    fn burst(&mut self, pos: Vec2, n: usize, speed: f32, size: f32, life: f32, c: Color) {
        for _ in 0..n {
            let v = Vec2::from_angle(rand::gen_range(0.0, 6.28)) * rand::gen_range(0.2, 1.0) * speed;
            self.bits.push(Bit { pos, vel: v, life, full: life, size: size * rand::gen_range(0.6, 1.3), grow: size * 0.8, color: c });
        }
    }

    pub fn event(&mut self, pos: Vec2, e: Event, mine: bool) {
        let dust = color(0xFFF3DC, 0.55);
        match e {
            Event::Land | Event::Respawn => self.burst(pos, 14, 150.0, 8.0, 0.45, dust),
            Event::Spring => self.burst(pos, 14, 190.0, 6.0, 0.4, color(0xBFE9FF, 0.7)),
            Event::Hop => self.burst(pos, 5, 70.0, 6.0, 0.3, dust),
            Event::Hit(f) if f > 130.0 => {
                self.burst(pos, 9, 260.0, 3.5, 0.3, color(0xFFD54A, 1.0));
                if mine { self.shake = self.shake.max((f / 60.0).min(9.0)); }
            }
            Event::Bump => { self.burst(pos, 10, 220.0, 3.5, 0.3, color(0xE6EEF5, 1.0)); if mine { self.shake = 6.0; } }
            Event::Splash(g) => self.burst(pos, 18, 230.0, 8.0, 0.45, goo_color(g)),
            Event::Crate => self.burst(pos, 16, 250.0, 5.0, 0.4, color(0xFFC93C, 1.0)),
            Event::Use(Item::Oil) => self.burst(pos, 8, 90.0, 6.0, 0.3, color(0x191A20, 0.7)),
            Event::Use(Item::Shield) | Event::Blocked => self.burst(pos, 16, 210.0, 4.0, 0.4, color(0x7FE3FF, 0.9)),
            Event::Spin => { self.burst(pos, 14, 200.0, 7.0, 0.5, color(0x191A20, 0.6)); if mine { self.shake = 5.0; } }
            Event::Slowed => self.burst(pos, 22, 190.0, 7.0, 0.6, color(0x9BD35A, 0.85)),
            Event::Warp(from) => { for p in [from, pos] { self.burst(p, 22, 260.0, 5.0, 0.45, color(0x9B5DE5, 0.9)); self.burst(p, 10, 120.0, 4.0, 0.5, color(0x2EC4B6, 0.9)); } }
            Event::Use(Item::Shock) => { self.burst(pos, 46, 620.0, 5.0, 0.32, color(0xFFD23F, 0.95)); if mine { self.shake = 7.0; } }
            Event::Use(Item::Rocket) => self.burst(pos, 8, 140.0, 5.0, 0.3, color(0xFF8A1F, 0.9)),
            Event::Life => self.burst(pos, 14, 240.0, 4.0, 0.5, color(0xFFFFFF, 0.95)),
            Event::Out => { self.burst(pos, 40, 360.0, 9.0, 0.7, color(0x39415A, 0.8)); self.burst(pos, 20, 300.0, 4.0, 0.6, color(0xFFD54A, 1.0)); }
            _ => {}
        }
    }

    pub fn update(&mut self, race: &Race, dt: f32) {
        self.shake *= (-9.0 * dt).exp();
        for b in &mut self.bits {
            b.life -= dt;
            b.pos += b.vel * dt;
            b.vel *= (-3.0 * dt).exp();
            b.size += b.grow * dt;
        }
        self.bits.retain(|b| b.life > 0.0);

        for (i, c) in race.cars.iter().enumerate() {
            let back = c.pos - c.forward() * 20.0;
            let side = c.forward().perp() * 13.0;
            let now = [back + side, back - side];
            let on_floor = c.grounded && c.falling.is_none();
            let sliding = c.slip > 95.0 || c.goo.is_some() && c.speed() > 60.0;
            if on_floor && sliding {
                if let Some(old) = self.wheels[i] {
                    let col = c.goo.map(|g| goo_color(g)).unwrap_or(Color::new(0.12, 0.07, 0.04, 0.22));
                    for k in 0..2 {
                        if old[k].distance(now[k]) < 60.0 { self.skid(Skid { a: old[k], b: now[k], w: 6.5, color: col }); }
                    }
                }
                self.wheels[i] = Some(now);
                if c.slip > 160.0 && rand::gen_range(0.0, 1.0) < dt * 45.0 { self.burst(back, 1, 40.0, 7.0, 0.5, color(0xFFF3DC, 0.4)); }
            } else {
                self.wheels[i] = None;
            }
            if c.boost > 0.0 { self.burst(back - c.forward() * 14.0, 1, 60.0, 7.0, 0.25, if hash(self.bits.len() as i32, i as i32) > 0.5 { color(0xFF5A1F, 0.9) } else { color(0xFFC93C, 0.9) }); }
        }

        for p in &mut self.cereal {
            if p.sink > 0.0 { p.sink += dt * 1.5; p.pos += p.vel * dt; continue; }
            for c in race.cars.iter().filter(|c| c.z < 10.0 && c.falling.is_none()) {
                let d = p.pos - c.pos;
                if d.length_squared() < 32.0 * 32.0 && c.speed() > 20.0 {
                    p.vel = d.normalize_or_zero() * (70.0 + c.speed() * 0.35) + c.vel * 0.45;
                }
            }
            if p.vel.length_squared() > 4.0 {
                p.pos += p.vel * dt;
                p.vel *= (-3.2 * dt).exp();
                if let Some(s) = race.track.solids.iter().find(|s| s.shape.sdf(p.pos) < 9.0) {
                    let n = s.shape.normal(p.pos);
                    p.vel -= n * (p.vel.dot(n).min(0.0) * 1.5);
                }
                if !race.track.on_table(p.pos) { p.sink = 0.01; }
            }
        }
        self.cereal.retain(|p| p.sink < 1.0);
    }

    fn skid(&mut self, s: Skid) {
        if self.skids.len() < 1600 { self.skids.push(s); } else {
            self.skids[self.oldest_skid] = s;
            self.oldest_skid = (self.oldest_skid + 1) % 1600;
        }
    }

    pub fn draw_ground(&self, view: Rect, piece: &Sprite) {
        for s in self.skids.iter().filter(|s| view.contains(s.a)) { draw_line(s.a.x, s.a.y, s.b.x, s.b.y, s.w, s.color); }
        let wide = Rect::new(view.x - 20.0, view.y - 20.0, view.w + 40.0, view.h + 40.0);
        for p in self.cereal.iter().filter(|p| wide.contains(p.pos)) {
            let h = piece.half * (1.0 - p.sink);
            draw_texture_ex(&piece.tex, p.pos.x - h.x, p.pos.y - h.y, p.color, DrawTextureParams { dest_size: Some(h * 2.0), ..Default::default() });
        }
    }

    pub fn draw_air(&self) {
        for b in &self.bits {
            let mut c = b.color;
            c.a *= b.life / b.full;
            draw_circle(b.pos.x, b.pos.y, b.size, c);
        }
    }
}

fn goo_color(g: Goo) -> Color {
    match g { Goo::Milk => color(0xFFFFFF, 0.5), Goo::Jam => color(0xB0122F, 0.5), Goo::Honey => color(0xF0A010, 0.5), Goo::Coffee => color(0x5A3320, 0.5), Goo::Ink => color(0x17245C, 0.6), Goo::Glue => color(0xE9EEF0, 0.5), Goo::Water => color(0x63BFE6, 0.5), Goo::Foam => color(0xFFFFFF, 0.6), Goo::Toothpaste => color(0x5FD3BC, 0.5), Goo::Oil => color(0x191A20, 0.6), Goo::Grease => color(0xC99A3B, 0.5), Goo::Paint => color(0x2F9BE6, 0.55), Goo::Mud => color(0x6B4A2E, 0.6), Goo::Cola => color(0x3B1F14, 0.6), Goo::Slime => color(0x7BD23A, 0.6) }
}
