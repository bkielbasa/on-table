//! A small software painter: shapes are distance functions, baked once into textures with soft edges and shadows.
use macroquad::prelude::*;

/// Light comes from the upper left, so shadows fall towards the lower right.
pub const SHADOW_DIR: Vec2 = vec2(0.6, 0.8);

#[derive(Clone, Copy, Default)]
pub struct Px { pub c: Vec3, pub a: f32 }

impl Px {
    pub fn over(&mut self, c: Vec3, a: f32) {
        let a = a.clamp(0.0, 1.0);
        let total = a + self.a * (1.0 - a);
        if total > 0.0 { self.c = (c * a + self.c * self.a * (1.0 - a)) / total; }
        self.a = total;
    }
    /// Flat colour inside a distance, with a soft edge.
    pub fn fill(&mut self, d: f32, c: Vec3, a: f32) { self.over(c, (0.5 - d).clamp(0.0, 1.0) * a); }

    pub fn shadow(&mut self, w: Vec2, height: f32, sdf: &dyn Fn(Vec2) -> f32) {
        let soft = 4.0 + height * 0.35;
        self.over(Vec3::ZERO, 0.4 * smooth(soft, -soft, sdf(w - SHADOW_DIR * height)));
    }

    /// A raised body (or hollow, with negative `relief`) whose rim catches the light over `bevel` units.
    pub fn body(&mut self, w: Vec2, sdf: &dyn Fn(Vec2) -> f32, c: Vec3, bevel: f32, relief: f32) {
        let d = sdf(w);
        if d > 1.0 { return; }
        let e = 0.7;
        let n = vec2(sdf(w + vec2(e, 0.0)) - sdf(w - vec2(e, 0.0)), sdf(w + vec2(0.0, e)) - sdf(w - vec2(0.0, e))).normalize_or_zero();
        let rim = (1.0 + d / bevel).clamp(0.0, 1.0);
        let light = -n.dot(SHADOW_DIR) * rim * rim * relief;
        let lit = if light > 0.0 { c.lerp(Vec3::ONE, light.min(1.0)) } else { c * (1.0 + light).max(0.0) };
        self.fill(d, lit, 1.0);
    }
}

pub fn rgb(hex: u32) -> Vec3 { vec3((hex >> 16 & 255) as f32, (hex >> 8 & 255) as f32, (hex & 255) as f32) / 255.0 }
pub fn color(hex: u32, a: f32) -> Color { let c = rgb(hex); Color::new(c.x, c.y, c.z, a) }

pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn hash(x: i32, y: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374761393).wrapping_add((y as u32).wrapping_mul(668265263));
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
}

/// Smooth noise that repeats every `px` by `py` cells.
pub fn noise(p: Vec2, px: i32, py: i32) -> f32 {
    let (i, f) = (p.floor(), p - p.floor());
    let f = f * f * (3.0 - 2.0 * f);
    let h = |x: i32, y: i32| hash((i.x as i32 + x).rem_euclid(px), (i.y as i32 + y).rem_euclid(py));
    let top = h(0, 0) + (h(1, 0) - h(0, 0)) * f.x;
    let low = h(0, 1) + (h(1, 1) - h(0, 1)) * f.x;
    top + (low - top) * f.y
}
pub fn speckle(p: Vec2) -> f32 { noise(p, 4096, 4096) }

/// A picture of something on the table, positioned by its centre in world units.
pub struct Sprite { pub tex: Texture2D, pub pos: Vec2, pub half: Vec2 }

/// A finished picture that still has to be handed to the graphics card.
pub struct Picture { w: usize, h: usize, bytes: Vec<u8>, pos: Vec2, half: Vec2 }

impl Picture {
    pub fn new(w: usize, h: usize, bytes: Vec<u8>) -> Picture { Picture { w, h, bytes, pos: Vec2::ZERO, half: Vec2::ZERO } }

    /// Bakes `f`, which gets positions relative to the centre in world units.
    pub fn bake(pos: Vec2, half: Vec2, f: impl Fn(Vec2) -> Px) -> Picture {
        const DENSITY: f32 = 1.3;
        let (w, h) = ((half.x * 2.0 * DENSITY) as usize, (half.y * 2.0 * DENSITY) as usize);
        let mut bytes = Vec::with_capacity(w * h * 4);
        for y in 0..h {
            for x in 0..w {
                let p = f(vec2((x as f32 + 0.5) / DENSITY, (y as f32 + 0.5) / DENSITY) - half);
                bytes.extend([p.c.x, p.c.y, p.c.z, p.a].map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8));
            }
        }
        Picture { w, h, bytes, pos, half }
    }

    pub fn texture(&self) -> Texture2D {
        let tex = Texture2D::from_rgba8(self.w as u16, self.h as u16, &self.bytes);
        tex.set_filter(FilterMode::Linear);
        tex
    }

    pub fn sprite(&self) -> Sprite { Sprite { tex: self.texture(), pos: self.pos, half: self.half } }
}

pub type Job<'a> = Box<dyn Fn() -> Picture + Send + Sync + 'a>;

/// Paints all pictures using every processor core, keeping their order.
pub fn paint_all(jobs: &[Job]) -> Vec<Picture> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let next = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get());
    let mut done: Vec<(usize, Picture)> = std::thread::scope(|s| {
        let all: Vec<_> = (0..workers).map(|_| s.spawn(|| {
            let mut mine = vec![];
            loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(job) = jobs.get(i) else { return mine };
                mine.push((i, job()));
            }
        })).collect();
        all.into_iter().flat_map(|w| w.join().expect("painting")).collect()
    });
    done.sort_by_key(|d| d.0);
    done.into_iter().map(|d| d.1).collect()
}

impl Sprite {
    pub fn draw(&self, view: Rect) { self.draw_at(self.pos, WHITE, view); }

    pub fn draw_at(&self, pos: Vec2, tint: Color, view: Rect) {
        let a = pos - self.half;
        if !view.overlaps(&Rect::new(a.x, a.y, self.half.x * 2.0, self.half.y * 2.0)) { return; }
        draw_texture_ex(&self.tex, a.x, a.y, tint, DrawTextureParams { dest_size: Some(self.half * 2.0), ..Default::default() });
    }
}
