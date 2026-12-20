//! How each thing on the table looks.
use super::paint::*;
use macroquad::prelude::*;
use on_table::sim::shape::{sd_box, sd_capsule, to_local, Shape};
use on_table::sim::track::{Goo, Kind, Prop, Puddle, Ramp, Spring};

fn rbox(p: Vec2, half: Vec2, r: f32) -> f32 { sd_box(p, half - r) - r }
fn ring(p: Vec2, r: f32, t: f32) -> f32 { (p.length() - r).abs() - t }

pub fn prop(p: &Prop) -> Picture {
    let reach = p.half.x.max(p.half.y) * 1.65 + 45.0;
    let (kind, half, r) = (p.kind, p.half, p.half.x);
    let seed = (p.pos.x as i32).wrapping_mul(7) + p.pos.y as i32;
    let turn = Vec2::from_angle(-p.ang);
    Picture::bake(p.pos, Vec2::splat(reach), move |w| {
        let mut px = Px::default();
        let loc = |w: Vec2| turn.rotate(w);
        let l = loc(w);
        match kind {
            Kind::Plate => plate(&mut px, w, l, r, seed),
            Kind::Bowl => {
                let rim = |w: Vec2| w.length() - r;
                px.shadow(w, 26.0, &rim);
                px.body(w, &rim, rgb(0x2FA3A0), 14.0, 0.5);
                px.body(w, &|w| w.length() - r * 0.86, rgb(0x1F7E7C), 26.0, -0.5);
                px.body(w, &|w| w.length() - r * 0.76, rgb(0xFBF7EC), 10.0, -0.12);
                for i in 0..26 {
                    let a = hash(i, seed) * 6.28;
                    let c = Vec2::from_angle(a) * r * 0.64 * hash(i, seed + 9).sqrt();
                    hoop(&mut px, w - c, 13.0, CEREAL[i as usize % 4]);
                }
            }
            Kind::Mug => {
                let body = |w: Vec2| w.length() - r;
                let handle = |w: Vec2| { let q = loc(w) - vec2(r * 1.12, 0.0); (vec2(q.x, q.y * 0.9).length() - r * 0.36).abs() - r * 0.1 };
                let all = |w: Vec2| body(w).min(handle(w));
                let c = [rgb(0xE4572E), rgb(0x3D6FB6), rgb(0xF2B134)][seed as usize % 3];
                px.shadow(w, 42.0, &all);
                px.body(w, &handle, c, 8.0, 0.5);
                px.body(w, &body, c, 12.0, 0.55);
                px.body(w, &|w| w.length() - r * 0.87, c * 0.75, 14.0, -0.6);
                px.body(w, &|w| w.length() - r * 0.8, rgb(0x4A2A18), 18.0, -0.35);
                let swirl = (l.length() * 0.12 + l.y.atan2(l.x) * 2.0).sin();
                px.fill(l.length() - r * 0.55, rgb(0xC99B6B), 0.28 + 0.22 * swirl);
            }
            Kind::Glass => {
                let body = |w: Vec2| w.length() - r;
                px.shadow(w, 38.0, &body);
                px.body(w, &body, rgb(0xD8ECF2), 9.0, 0.6);
                let juice = if seed % 2 == 0 { rgb(0xFFA62B) } else { rgb(0xFDFBF3) };
                px.body(w, &|w| w.length() - r * 0.86, juice, 16.0, -0.35);
                px.fill(ring(w, r * 0.93, 1.5), Vec3::ONE, 0.8);
                px.fill((w - vec2(-0.35, -0.42) * r).length() - r * 0.13, Vec3::ONE, 0.6);
            }
            Kind::CerealBox => {
                let b = |w: Vec2| rbox(loc(w), half, 6.0);
                px.shadow(w, 60.0, &b);
                px.body(w, &b, rgb(0xD7263D), 9.0, 0.5);
                px.fill(sd_box(l - vec2(-half.x * 0.0, -half.y * 0.62), vec2(half.x, half.y * 0.04)), rgb(0xFFD23F), 1.0);
                let q = l - vec2(-half.x * 0.42, half.y * 0.2);
                let star = q.length() - half.y * (0.5 + 0.06 * (q.y.atan2(q.x) * 14.0).sin());
                px.fill(star, rgb(0xFFD23F), b01(b(w)));
                let bowl = q.length() - half.y * 0.36;
                px.body(w, &|w| (loc(w) - vec2(-half.x * 0.42, half.y * 0.2)).length() - half.y * 0.36, rgb(0x3D8BFD), 10.0, 0.5);
                px.fill(bowl + 12.0, rgb(0xFFF8E7), 1.0);
                for i in 0..9 {
                    let c = Vec2::from_angle(i as f32 * 2.4) * half.y * 0.095 * (i as f32).sqrt();
                    hoop(&mut px, q - c, 17.0, CEREAL[i % 4]);
                }
            }
            Kind::MilkCarton => {
                let b = |w: Vec2| rbox(loc(w), half, 5.0);
                px.shadow(w, 55.0, &b);
                px.body(w, &b, rgb(0xF7F9FB), 8.0, 0.4);
                px.fill(sd_box(l - vec2(half.x * 0.28, 0.0), vec2(half.x * 0.36, half.y)).max(b(w)), rgb(0x2E86DE), 1.0);
                let wave = l.x + half.x * 0.12 + (l.y * 0.07).sin() * 9.0;
                px.fill((-wave).max(l.x - half.x * 0.1).max(b(w)), rgb(0x2E86DE), 1.0);
                px.fill(sd_box(l + vec2(half.x * 0.62, 0.0), vec2(2.0, half.y)), rgb(0xB7C3CE), 1.0);
                px.body(w, &|w| rbox(loc(w) + vec2(half.x * 0.9, 0.0), vec2(half.x * 0.1, half.y), 3.0), rgb(0xDDE5EC), 6.0, 0.6);
                px.body(w, &|w| (loc(w) + vec2(half.x * 0.36, 0.0)).length() - 24.0, rgb(0xE23E57), 7.0, 0.6);
            }
            Kind::Fork => {
                let f = |w: Vec2| {
                    let l = loc(w);
                    let handle = sd_capsule(l, vec2(half.x * 0.3, 0.0), vec2(half.x, 0.0), 5.0 + 2.5 * smooth(half.x * 0.6, half.x, l.x));
                    let neck = sd_capsule(l, vec2(-half.x * 0.45, 0.0), vec2(half.x * 0.4, 0.0), 4.5);
                    let palm = sd_capsule(l, vec2(-half.x * 0.5, 0.0), vec2(-half.x * 0.44, 0.0), 14.0);
                    let tine = (0..4).map(|i| { let y = -11.0 + i as f32 * 7.4; sd_capsule(l, vec2(-half.x * 0.5, y), vec2(-half.x, y * 0.95), 2.2) }).fold(1e6, f32::min);
                    handle.min(neck).min(palm).min(tine)
                };
                metal(&mut px, w, &f);
            }
            Kind::Knife => {
                let blade = |w: Vec2| { let l = loc(w); sd_capsule(vec2(l.x, l.y * (1.0 + 0.4 * smooth(-half.x * 0.6, -half.x, l.x))), vec2(-half.x * 0.94, 0.0), vec2(0.0, 0.0), 9.0) };
                metal(&mut px, w, &blade);
                let grip = |w: Vec2| sd_capsule(loc(w), vec2(half.x * 0.08, 0.0), vec2(half.x * 0.95, 0.0), 10.0);
                px.shadow(w, 6.0, &grip);
                px.body(w, &grip, rgb(0x3A3F58), 8.0, 0.6);
                for i in 0..3 { px.fill((l - vec2(half.x * (0.25 + 0.25 * i as f32), 0.0)).length() - 3.0, rgb(0xD9DEE4), 1.0); }
            }
            Kind::Spoon => {
                let bowl = |w: Vec2| { let q = loc(w) + vec2(half.x * 0.76, 0.0); (vec2(q.x * 0.62, q.y).length() - 24.0) * 0.8 };
                let all = |w: Vec2| bowl(w).min(sd_capsule(loc(w), vec2(-half.x * 0.6, 0.0), vec2(half.x, 0.0), 5.0 + 3.0 * smooth(half.x * 0.5, half.x, loc(w).x)));
                metal(&mut px, w, &all);
                px.body(w, &|w| bowl(w) + 4.0, rgb(0xB9C4CE), 14.0, -0.5);
            }
            Kind::Chopstick => {
                let s = |w: Vec2| { let l = loc(w); sd_capsule(l, vec2(-half.x, 0.0), vec2(half.x, 0.0), 4.0 + 2.5 * (l.x / half.x * 0.5 + 0.5)) };
                px.shadow(w, 5.0, &s);
                px.body(w, &s, if l.x > half.x * 0.45 { rgb(0xB3202A) } else { rgb(0xE0B070) }, 5.0, 0.6);
            }
            Kind::RollingPin => {
                let grip = |w: Vec2| sd_capsule(loc(w), vec2(-half.x * 0.94, 0.0), vec2(half.x * 0.94, 0.0), half.y * 0.45);
                let roll = |w: Vec2| rbox(loc(w), vec2(half.x * 0.76, half.y), 7.0);
                px.shadow(w, 16.0, &|w| grip(w).min(roll(w)));
                px.body(w, &grip, rgb(0xC0392B), 10.0, 0.7);
                let grain = speckle(vec2(l.x * 0.03, l.y * 0.5)) * 0.1 + 0.93;
                px.body(w, &roll, rgb(0xE3B77F) * grain, 22.0, 0.65);
            }
            Kind::Baguette => {
                let b = |w: Vec2| { let l = loc(w); sd_capsule(l, vec2(-half.x + half.y, 0.0), vec2(half.x - half.y, 0.0), half.y * (1.0 - 0.15 * (l.x / half.x).powi(4))) };
                px.shadow(w, 16.0, &b);
                px.body(w, &b, rgb(0xC98A43) * (0.9 + 0.2 * speckle(l * 0.12)), 26.0, 0.6);
                for i in -2..=2 {
                    let c = vec2(i as f32 * half.x * 0.36, 0.0);
                    px.fill(sd_capsule(l, c - vec2(12.0, half.y * 0.5), c + vec2(12.0, half.y * 0.5), 5.5), rgb(0xF2D6A2), 0.95);
                }
            }
            Kind::Sugar => {
                let b = |w: Vec2| rbox(loc(w), half, 4.0);
                px.shadow(w, 17.0, &b);
                px.body(w, &b, rgb(0xF3F3F6) * (0.93 + 0.12 * hash((l.x * 0.6) as i32, (l.y * 0.6) as i32)), 5.0, 0.5);
            }
            Kind::Salt => {
                let b = |w: Vec2| w.length() - r;
                px.shadow(w, 34.0, &b);
                px.body(w, &b, rgb(0xE8EEF2), 8.0, 0.5);
                px.body(w, &|w| w.length() - r * 0.72, rgb(0xA9B4BF), 16.0, 0.8);
                for i in 0..7 {
                    let c = if i == 0 { Vec2::ZERO } else { Vec2::from_angle(i as f32 * 1.047) * r * 0.36 };
                    px.fill((l - c).length() - 3.4, rgb(0x2B2F36), 1.0);
                }
            }
            Kind::Cookie => {
                let b = |w: Vec2| w.length() - r * (0.96 + 0.04 * speckle(Vec2::from_angle(w.y.atan2(w.x)) * 4.0 + 9.0));
                px.shadow(w, 11.0, &b);
                px.body(w, &b, rgb(0xCF9350) * (0.88 + 0.22 * speckle(l * 0.14 + 50.0)), 12.0, 0.45);
                for i in 0..11 {
                    let c = Vec2::from_angle(hash(i, seed) * 6.28) * r * 0.78 * hash(i, seed + 3).sqrt();
                    px.body(w, &|w| (loc(w) - c).length() - r * (0.08 + 0.06 * hash(i, seed + 5)), rgb(0x45261A), 4.0, 0.5);
                }
            }
            Kind::Donut => {
                let mid = r * 0.66;
                let b = |w: Vec2| ring(w, mid, r * 0.34);
                px.shadow(w, 13.0, &b);
                px.body(w, &b, rgb(0xD59A55), 12.0, 0.5);
                let a = l.y.atan2(l.x);
                px.body(w, &|w| ring(w, mid, r * (0.26 + 0.025 * (a * 7.0).sin())), rgb(0xFF7FB2), 11.0, 0.55);
                for i in 0..26 {
                    let s = i as f32 / 26.0 * 6.283;
                    let c = Vec2::from_angle(s) * (mid + r * 0.3 * (hash(i, seed) - 0.5));
                    let d = Vec2::from_angle(hash(i, 4) * 6.28) * r * 0.045;
                    px.fill(sd_capsule(l, c - d, c + d, r * 0.022), [rgb(0xFFFFFF), rgb(0xFFE14D), rgb(0x4DC9FF), rgb(0x8BE04E)][i as usize % 4], 1.0);
                }
            }
            Kind::Toast => {
                let b = |w: Vec2| { let l = loc(w); rbox(l, half * vec2(1.0, 0.88), 22.0).min(rbox(l + vec2(half.x * 0.62, 0.0), vec2(half.x * 0.42, half.y), 32.0)) };
                px.shadow(w, 13.0, &b);
                px.body(w, &b, rgb(0xA8652B), 7.0, 0.4);
                px.fill(b(w) + 9.0, rgb(0xF0C581) * (0.84 + 0.22 * speckle(l * 0.11)), 1.0);
                let butter = |w: Vec2| rbox(Vec2::from_angle(0.5).rotate(loc(w)), vec2(27.0, 22.0), 6.0);
                px.shadow(w, 6.0, &butter);
                px.body(w, &butter, rgb(0xFFE566), 7.0, 0.6);
            }
            Kind::Apple => {
                let b = |w: Vec2| w.length() - r * (0.985 + 0.015 * (loc(w).y.atan2(loc(w).x) * 5.0).cos());
                px.shadow(w, 34.0, &b);
                let streak = speckle(Vec2::from_angle(l.y.atan2(l.x)) * 9.0 + 20.0);
                px.body(w, &b, rgb(0xD62839).lerp(rgb(0xF2C14E), streak * 0.22), r * 0.9, 0.45);
                px.fill((w - vec2(-0.4, -0.45) * r).length() - r * 0.14, Vec3::ONE, 0.45);
                px.body(w, &|w| w.length() - r * 0.2, rgb(0x8F1A28), r * 0.2, -0.6);
                px.body(w, &|w| sd_capsule(loc(w), Vec2::ZERO, vec2(r * 0.36, 4.0), 5.0), rgb(0x5B3A21), 5.0, 0.5);
                px.body(w, &|w| { let q = loc(w) - vec2(r * 0.34, r * 0.28); vec2(q.x * 0.55, q.y).length() - r * 0.14 }, rgb(0x57A639), 9.0, 0.5);
            }
            Kind::Keyboard => {
                let b = |w: Vec2| rbox(loc(w), half, 16.0);
                px.shadow(w, 15.0, &b);
                px.body(w, &b, rgb(0x3B4252), 9.0, 0.5);
                let (cols, rows) = (15.0, 5.0);
                let area = half - 16.0;
                let size = area * 2.0 / vec2(cols, rows);
                let cell = ((l + area) / size).floor();
                if cell.x >= 0.0 && cell.y >= 0.0 && cell.x < cols && cell.y < rows {
                    let (cx, cy) = (cell.x as i32, cell.y as i32);
                    // The space bar spans several columns.
                    let bar = cy == 4 && (4..=9).contains(&cx);
                    let (mid, key) = if bar { (vec2(7.0, 4.5), vec2(3.0, 0.5)) } else { (cell + 0.5, Vec2::splat(0.5)) };
                    let c = mid * size - area;
                    let wasd = matches!((cx, cy), (2, 1) | (1, 2) | (2, 2) | (3, 2));
                    let col = if wasd { rgb(0xF2763D) } else if cx == 0 || cx == 14 { rgb(0x8E9AAF) } else { rgb(0xE5E9F0) };
                    px.body(w, &|w| rbox(loc(w) - c, key * size - 3.0, 6.0), col, 6.0, 0.5);
                }
            }
            Kind::Mouse => {
                let b = |w: Vec2| sd_capsule(loc(w), vec2(-half.x + half.y, 0.0), vec2(half.x - half.y, 0.0), half.y);
                px.shadow(w, 20.0, &b);
                px.body(w, &b, rgb(0xE5E9F0), 34.0, 0.4);
                if b(w) < -2.0 {
                    px.fill((l.x - half.x * 0.1).abs() - 1.2, rgb(0x8E9AAF), 0.9);
                    px.fill(l.y.abs().max((half.x * 0.1 - l.x) * 4.0) - 1.2, rgb(0x8E9AAF), 0.9);
                }
                px.body(w, &|w| sd_capsule(loc(w), vec2(half.x * 0.42, 0.0), vec2(half.x * 0.64, 0.0), 7.0), rgb(0x4C566A), 5.0, 0.5);
            }
            Kind::Book => {
                let b = |w: Vec2| rbox(loc(w), half, 7.0);
                let cover = [rgb(0x2B6777), rgb(0x9B2C3F), rgb(0x4B5D3A), rgb(0x6B4A86)][(hash(seed, 3) * 3.99) as usize];
                px.shadow(w, 34.0, &b);
                px.body(w, &b, cover, 9.0, 0.5);
                // Spine, and a thin frame around the title.
                px.fill((l.x + half.x * 0.84).abs() - 2.0, cover * 0.6, b01(b(w)));
                let frame = rbox(l - vec2(half.x * 0.08, 0.0), half * vec2(0.78, 0.8), 10.0);
                px.fill(frame.abs() - 2.0, rgb(0xE9C46A), 0.9);
            }
            Kind::Phone => {
                let b = |w: Vec2| rbox(loc(w), half, 18.0);
                px.shadow(w, 11.0, &b);
                px.body(w, &b, rgb(0x1E222B), 7.0, 0.6);
                let s = rbox(l, half - 9.0, 11.0);
                let glow = 0.5 + 0.5 * (l.x / half.x);
                px.fill(s, rgb(0x355C9A).lerp(rgb(0xC85C8E), glow), 1.0);
                for i in 0..4 { px.fill(rbox(l - vec2(half.x * 0.72, (i as f32 - 1.5) * half.y * 0.42), Vec2::splat(half.y * 0.15), 5.0), rgb(CEREAL[i]), 1.0); }
            }
            Kind::Stapler => {
                let base = |w: Vec2| rbox(loc(w), half, half.y * 0.5);
                px.shadow(w, 26.0, &base);
                px.body(w, &base, rgb(0x2B2F3A), 8.0, 0.5);
                px.body(w, &|w| rbox(loc(w) + vec2(half.x * 0.06, 0.0), vec2(half.x * 0.9, half.y * 0.76), half.y * 0.5), rgb(0xD7263D), 20.0, 0.6);
                px.body(w, &|w| rbox(loc(w) - vec2(half.x * 0.86, 0.0), vec2(half.x * 0.1, half.y * 0.5), 3.0), rgb(0xC9D3DC), 5.0, 0.6);
            }
            Kind::Tape => {
                let b = |w: Vec2| ring(w, r * 0.74, r * 0.26);
                px.shadow(w, 22.0, &b);
                px.body(w, &b, rgb(0xE9C46A) * (0.95 + 0.06 * (l.length() * 1.4).sin()), 8.0, 0.4);
                px.body(w, &|w| ring(w, r * 0.5, r * 0.06), rgb(0xB08968), 4.0, 0.4);
            }
            Kind::Cactus => {
                let pot = |w: Vec2| w.length() - r;
                px.shadow(w, 40.0, &pot);
                px.body(w, &pot, rgb(0xC8643B), 12.0, 0.5);
                px.body(w, &|w| w.length() - r * 0.83, rgb(0x4A3426) * (0.8 + 0.4 * speckle(w * 0.3)), 10.0, -0.5);
                let a = l.y.atan2(l.x);
                let body = |w: Vec2| { let l = loc(w); l.length() - r * (0.62 + 0.045 * (l.y.atan2(l.x) * 10.0).cos()) };
                px.shadow(w, 12.0, &body);
                px.body(w, &body, rgb(0x4E9F50) * (0.82 + 0.2 * (a * 10.0).cos()), r * 0.5, 0.45);
                for i in 0..30 {
                    let c = Vec2::from_angle((i % 10) as f32 * 0.6283) * r * (0.2 + 0.18 * (i / 10) as f32);
                    px.fill((l - c).length() - 2.3, rgb(0xFDF6D8), 0.95);
                }
                for i in 0..6 { px.fill((l - Vec2::from_angle(i as f32 * 1.047) * 10.0).length() - 8.0, rgb(0xFF6FA3), 1.0); }
                px.fill(l.length() - 6.0, rgb(0xFFE14D), 1.0);
            }
            Kind::Fan => {
                let b = |w: Vec2| w.length() - r;
                px.shadow(w, 40.0, &b);
                px.body(w, &b, rgb(0xDCE3EA), 12.0, 0.5);
                px.body(w, &|w| w.length() - r * 0.9, rgb(0x39414F), 10.0, -0.4);
            }
            Kind::Cube => {
                let b = |w: Vec2| rbox(loc(w), half, 7.0);
                px.shadow(w, 34.0, &b);
                px.body(w, &b, rgb(0x1B1F2A), 6.0, 0.4);
                let size = half * 2.0 / 3.0;
                let cell = ((l + half) / size).floor().clamp(Vec2::ZERO, Vec2::splat(2.0));
                let c = (cell + 0.5) * size - half;
                let pick = (hash(cell.x as i32 + seed, cell.y as i32 * 5) * 5.99) as usize;
                let col = [0xE53935, 0xFB8C00, 0xFDD835, 0x43A047, 0x1E88E5, 0xFAFAFA][pick];
                px.body(w, &|w| rbox(loc(w) - c, size / 2.0 - 3.0, 5.0), rgb(col), 5.0, 0.45);
            }
            Kind::Eraser => {
                let b = |w: Vec2| rbox(loc(w), half, 6.0);
                px.shadow(w, 14.0, &b);
                px.body(w, &b, if l.x < -half.x * 0.15 { rgb(0x4A90D9) } else { rgb(0xF29CA3) }, 6.0, 0.5);
            }
            Kind::Coin => {
                let b = |w: Vec2| w.length() - r;
                px.shadow(w, 8.0, &b);
                px.body(w, &b, rgb(0xE0AA3E), 5.0, 0.7);
                px.body(w, &|w| w.length() - r * 0.78, rgb(0xCDD3D9), 4.0, -0.5);
                let one = sd_box(l, vec2(r * 0.09, r * 0.42)).min(sd_capsule(l, vec2(0.0, -r * 0.38), vec2(-r * 0.2, -r * 0.2), r * 0.07));
                px.fill(one, rgb(0x7A828C), 1.0);
            }
            Kind::Marker => {
                let ink = [rgb(0x7ED957), rgb(0xFF66C4), rgb(0x38B6FF)][seed.rem_euclid(3) as usize];
                let b = |w: Vec2| rbox(loc(w), half, half.y * 0.6);
                px.shadow(w, 16.0, &b);
                px.body(w, &b, if l.x > half.x * 0.35 { ink * 0.8 } else { ink }, 20.0, 0.6);
                px.fill((l.x - half.x * 0.35).abs() - 2.0, ink * 0.5, b01(b(w)));
                px.fill(rbox(l + vec2(half.x * 0.3, 0.0), vec2(half.x * 0.42, half.y * 0.5), 4.0), rgb(0x22262E), 0.85);
            }
            Kind::Pencil => {
                let shaft = |w: Vec2| sd_box(loc(w) - vec2(half.x * 0.06, 0.0), vec2(half.x * 0.86, 7.0));
                let tip = |w: Vec2| { let l = loc(w); (l.y.abs() - 7.0 * ((l.x + half.x) / (half.x * 0.2)).clamp(0.0, 1.0)).max(l.x + half.x * 0.8).max(-l.x - half.x) };
                px.shadow(w, 6.0, &|w| shaft(w).min(tip(w)));
                px.body(w, &tip, if l.x < -half.x * 0.93 { rgb(0x2B2F36) } else { rgb(0xE8C39E) }, 4.0, 0.4);
                let col = if l.x > half.x * 0.84 { rgb(0xF29CA3) } else if l.x > half.x * 0.76 { rgb(0xC9D3DC) } else { rgb(0xF6B21B) };
                px.body(w, &shaft, col * if l.y.abs() < 2.4 { 1.0 } else { 0.86 }, 4.0, 0.5);
            }
            Kind::Pen => {
                let shaft = |w: Vec2| sd_capsule(loc(w), vec2(-half.x * 0.8, 0.0), vec2(half.x * 0.97, 0.0), 7.0);
                let tip = |w: Vec2| sd_capsule(loc(w), vec2(-half.x, 0.0), vec2(-half.x * 0.8, 0.0), 2.6);
                px.shadow(w, 6.0, &|w| shaft(w).min(tip(w)));
                px.body(w, &tip, rgb(0xC9D3DC), 3.0, 0.5);
                px.body(w, &shaft, if l.x > half.x * 0.35 { rgb(0x1D4ED8) } else { rgb(0xEAF1FB) }, 6.0, 0.6);
                px.body(w, &|w| sd_capsule(loc(w), vec2(half.x * 0.45, 4.0), vec2(half.x * 0.9, 4.0), 2.2), rgb(0xC9D3DC), 3.0, 0.6);
            }
            Kind::Paper => {
                let b = |w: Vec2| sd_box(loc(w), half);
                px.shadow(w, 3.0, &b);
                px.body(w, &b, rgb(0xF8F8F4), 3.0, 0.2);
                if b(w) < -20.0 {
                    let line = (l.y + half.y) / 30.0;
                    let row = line.floor() as i32;
                    px.fill((line.fract() - 0.9).abs() * 30.0 - 0.8, rgb(0x9DB7DE), 0.6);
                    // Handwriting.
                    let end = half.x * (0.1 + 0.75 * hash(row, seed));
                    if row > 2 && row % 7 != 0 && l.x > -half.x * 0.72 && l.x < end && noise(vec2(l.x * 0.045, row as f32 * 9.0), 4096, 4096) > 0.28 {
                        let y = (line.fract() - 0.58) * 30.0 - 6.0 * (noise(vec2(l.x * 0.3, row as f32 * 5.0), 4096, 4096) - 0.5) * 2.0;
                        px.fill(y.abs() - 1.1, rgb(0x2B3F73), 0.8);
                    }
                    px.fill((l.x + half.x * 0.8).abs() - 0.9, rgb(0xE58A8A), 0.8);
                }
            }
            Kind::Sticky => {
                let b = |w: Vec2| sd_box(loc(w), half);
                px.shadow(w, 5.0, &b);
                let c = [rgb(0xFFE66D), rgb(0x9BE7A5), rgb(0xFFB3C7)][seed.rem_euclid(3) as usize];
                px.body(w, &b, c * (0.94 + 0.08 * (l.y / half.y)), 3.0, 0.25);
            }
            Kind::Toothbrush => {
                let body = |w: Vec2| { let l = loc(w); sd_capsule(l, vec2(-half.x * 0.96, 0.0), vec2(half.x * 0.96, 0.0), 5.0 + 3.0 * smooth(0.0, half.x, l.x) + 4.0 * smooth(-half.x * 0.6, -half.x * 0.7, l.x)) };
                let col = [rgb(0x38B6FF), rgb(0xFF5C8A), rgb(0x35C48D)][seed.rem_euclid(3) as usize];
                px.shadow(w, 7.0, &body);
                px.body(w, &body, col, 6.0, 0.6);
                let q = l - vec2(-half.x * 0.83, 0.0);
                if sd_box(q, vec2(half.x * 0.13, 7.5)) < 0.0 {
                    let tuft = ((q / 5.0).fract().abs() - 0.5).length();
                    px.fill(tuft * 4.0 - 1.6, if q.x.abs() < 8.0 { col.lerp(Vec3::ONE, 0.5) } else { Vec3::ONE }, 1.0);
                }
            }
            Kind::Comb => {
                let spine = |w: Vec2| rbox(loc(w) + vec2(0.0, 5.0), vec2(half.x, 5.0), 4.0);
                let teeth = |w: Vec2| {
                    let l = loc(w);
                    let step = if l.x > 0.0 { 7.0 } else { 10.0 };
                    let x = (l.x / step).fract().abs() * step - step / 2.0;
                    (x.abs() - step * 0.26).max(sd_box(l - vec2(0.0, 5.0), vec2(half.x * 0.94, 8.0)))
                };
                px.shadow(w, 5.0, &spine);
                px.fill(teeth(w), rgb(0x5B3FA0), 1.0);
                px.body(w, &spine, rgb(0x7B5BD0), 5.0, 0.6);
            }
            Kind::Tube => {
                // Pinched flat at one end, with a cap on the other.
                let b = |w: Vec2| { let l = loc(w); sd_box(l + vec2(half.x * 0.04, 0.0), vec2(half.x * 0.88, half.y * (1.0 + 0.15 * smooth(0.0, -half.x, l.x)) - 2.0)) - 3.0 };
                let cap = |w: Vec2| rbox(loc(w) - vec2(half.x * 0.92, 0.0), vec2(half.x * 0.08, half.y * 0.62), 3.0);
                px.shadow(w, 12.0, &|w| b(w).min(cap(w)));
                px.body(w, &cap, rgb(0x1FA187), 6.0, 0.6);
                let stripe = l.x + l.y * 0.8;
                let col = if (stripe - half.x * 0.52).abs() < 9.0 { rgb(0xE53950) } else if (stripe - half.x * 0.68).abs() < 9.0 { rgb(0x2F9BE6) } else { rgb(0xF6FAFB) };
                px.body(w, &b, col, 15.0, 0.55);
                px.fill((l.x + half.x * 0.86).abs() - 1.5, rgb(0x9FB3BD), b01(b(w)));
            }
            Kind::Bottle => {
                let b = |w: Vec2| rbox(loc(w) + vec2(half.x * 0.12, 0.0), vec2(half.x * 0.88, half.y), half.y * 0.55);
                let cap = |w: Vec2| rbox(loc(w) - vec2(half.x * 0.86, 0.0), vec2(half.x * 0.14, half.y * 0.5), 5.0);
                let col = [rgb(0xF49D37), rgb(0x9B5DE5), rgb(0x2EC4B6)][seed.rem_euclid(3) as usize];
                px.shadow(w, 18.0, &|w| b(w).min(cap(w)));
                px.body(w, &cap, rgb(0xF8F8F8), 8.0, 0.6);
                px.body(w, &b, col, half.y * 0.8, 0.6);
                px.fill(rbox(l + vec2(half.x * 0.16, 0.0), vec2(half.x * 0.56, half.y * 0.6), 6.0), rgb(0xFFFDF5), 0.95);
            }
            Kind::Soap => {
                let b = |w: Vec2| rbox(loc(w), half, half.y * 0.6);
                let col = [rgb(0xFFB5C9), rgb(0xB9E4C9), rgb(0xFFE3A3)][seed.rem_euclid(3) as usize];
                px.shadow(w, 13.0, &b);
                px.body(w, &b, col, 11.0, 0.55);
                px.body(w, &|w| rbox(loc(w), half * 0.62, half.y * 0.35), col * 0.96, 5.0, -0.4);
            }
            Kind::CottonPad => {
                let b = |w: Vec2| w.length() - r * (0.97 + 0.03 * speckle(Vec2::from_angle(w.y.atan2(w.x)) * 7.0 + 9.0));
                px.shadow(w, 8.0, &b);
                px.body(w, &b, rgb(0xFFFFFF) * (0.93 + 0.08 * speckle(w * 0.35 + 70.0)), 12.0, 0.3);
                px.fill((l.length() - r * 0.72).abs() - 1.0, rgb(0xC9D2DA), 0.7 * ((l.y.atan2(l.x) * 14.0).sin() * 3.0).clamp(0.0, 1.0));
            }
            Kind::Towel => {
                let b = |w: Vec2| rbox(loc(w), half, 12.0);
                let col = [rgb(0x3FA7A0), rgb(0xE77E6A), rgb(0x5E7CE2)][seed.rem_euclid(3) as usize];
                px.shadow(w, 8.0, &b);
                let fluff = 0.9 + 0.16 * hash((l.x * 0.45) as i32, (l.y * 0.45) as i32);
                let band = (l.x.abs() - half.x * 0.78).abs();
                px.body(w, &b, if band < 16.0 && (band - 8.0).abs() > 3.0 { rgb(0xFFF6E6) } else { col } * fluff, 14.0, 0.35);
                px.fill(l.y.abs() - 1.5, col * 0.6, 0.35 * b01(b(w)));
            }
            Kind::Sink => {
                px.shadow(w, 26.0, &|w| w.length() - r);
                px.body(w, &|w| w.length() - r, rgb(0xFAFCFD), 16.0, 0.35);
                px.body(w, &|w| w.length() - r * 0.86, rgb(0xDCE8EE), r * 0.5, -0.45);
                let a = l.y.atan2(l.x);
                let d = l.length();
                let ripple = (d * 0.11 + a * 2.0 + 0.7 * speckle(l * 0.03)).sin();
                px.fill(d - r * 0.62, rgb(0x7CCBE8).lerp(rgb(0xC8F0FB), smooth(0.4, 1.0, ripple)), 0.75);
                px.body(w, &|w| w.length() - r * 0.13, rgb(0xAEB9C2), 6.0, 0.7);
                for k in 0..6 { px.fill((l - Vec2::from_angle(k as f32 * 1.047) * r * 0.075).length() - r * 0.022, rgb(0x2B2F36), 1.0); }
                // Tap, reaching in from the edge.
                let tap = |w: Vec2| sd_capsule(loc(w), vec2(0.0, -r * 1.02), vec2(0.0, -r * 0.4), r * 0.085).min((loc(w) - vec2(0.0, -r * 1.0)).length() - r * 0.16);
                px.shadow(w, 16.0, &tap);
                px.body(w, &tap, rgb(0xC3CED6), 12.0, 0.8);
            }
            Kind::PaperRoll => {
                let b = |w: Vec2| w.length() - r;
                px.shadow(w, 40.0, &b);
                px.body(w, &b, rgb(0xFBFBFA) * (0.96 + 0.04 * (l.length() * 0.9 + l.y.atan2(l.x) * 0.16).sin()), 9.0, 0.3);
                px.body(w, &|w| w.length() - r * 0.4, rgb(0xB58B62), 5.0, 0.4);
                px.body(w, &|w| w.length() - r * 0.35, rgb(0x5C4633), 12.0, -0.5);
            }
            Kind::Perfume => {
                let b = |w: Vec2| rbox(loc(w), half, 14.0);
                let col = [rgb(0xF7B7D2), rgb(0xA9D6F5), rgb(0xD9C2F0)][seed.rem_euclid(3) as usize];
                px.shadow(w, 34.0, &b);
                px.body(w, &b, rgb(0xEAF4F8), 10.0, 0.6);
                px.body(w, &|w| rbox(loc(w), half - 12.0, 8.0), col, 18.0, 0.35);
                px.body(w, &|w| (loc(w) + vec2(half.x * 0.7, 0.0)).length() - half.y * 0.34, rgb(0xD9B44A), 9.0, 0.7);
            }
            Kind::Cup => {
                let b = |w: Vec2| w.length() - r;
                px.shadow(w, 38.0, &b);
                px.body(w, &b, rgb(0x57B8C9), 9.0, 0.6);
                px.body(w, &|w| w.length() - r * 0.86, rgb(0x2B6C79), 22.0, -0.5);
                // Two brushes leaning on the rim.
                for (a, c) in [(0.4, 0xFF5C8A), (2.3, 0xFFC93C)] {
                    let d = Vec2::from_angle(a);
                    let stick = move |w: Vec2| sd_capsule(loc(w), d * r * -0.3, d * r * 1.35, 6.5);
                    px.shadow(w, 18.0, &stick);
                    px.body(w, &stick, rgb(c), 6.0, 0.6);
                    let head = move |w: Vec2| sd_capsule(loc(w), d * r * 1.2, d * r * 1.5, 11.0);
                    px.body(w, &head, rgb(0xFFFFFF), 6.0, 0.4);
                }
            }
            Kind::Candle => {
                let b = |w: Vec2| w.length() - r;
                px.shadow(w, 30.0, &b);
                px.body(w, &b, rgb(0xE9DCC3), 9.0, 0.5);
                px.body(w, &|w| w.length() - r * 0.84, rgb(0xF7C6B4), 16.0, -0.25);
                px.fill(l.length() - r * 0.4, rgb(0xFFE3C2), 0.7 * (1.0 - l.length() / (r * 0.4)).max(0.0));
                px.fill(l.length() - 5.0, rgb(0x33261E), 1.0);
            }
            Kind::Jar => {
                let b = |w: Vec2| w.length() - r;
                px.shadow(w, 30.0, &b);
                let ridge = (l.y.atan2(l.x) * 40.0).sin();
                px.body(w, &b, rgb(0xE9EDF2) * (0.94 + 0.06 * ridge), 10.0, 0.5);
                px.body(w, &|w| w.length() - r * 0.86, rgb(0xF8D7E3), 8.0, 0.4);
                px.fill(ring(w, r * 0.74, 1.8), rgb(0xD9869F), 0.9);
            }
            Kind::Mirror => {
                let handle = |w: Vec2| sd_capsule(loc(w), vec2(r * 0.9, 0.0), vec2(r * 1.5, 0.0), 13.0);
                let b = |w: Vec2| w.length() - r;
                px.shadow(w, 12.0, &|w| handle(w).min(b(w)));
                px.body(w, &handle, rgb(0xE58FB0), 10.0, 0.6);
                px.body(w, &b, rgb(0xE58FB0), 10.0, 0.6);
                let sky = rgb(0x9CC7E0).lerp(rgb(0xEAF7FD), smooth(-0.6, 0.8, (w.x + w.y) / r * 0.6 + 0.25 * (w.x * 0.05).sin()));
                px.fill(w.length() - r * 0.86, sky, 1.0);
                for k in [-0.2, 0.05] { px.fill(((w.x - w.y) * 0.7 - k * r).abs() - if k < 0.0 { 9.0 } else { 3.0 }, Vec3::ONE, 0.6 * b01(w.length() - r * 0.8)); }
            }
            Kind::Duck => duck_body(&mut px, w, &loc, r),
            Kind::Dryer => {
                let b = |w: Vec2| w.length() - r * 0.78;
                let nozzle = |w: Vec2| { let l = loc(w); sd_box(l - vec2(r * 0.72, 0.0), vec2(r * 0.42, r * (0.52 - 0.12 * smooth(r * 0.3, r * 1.1, l.x)))) };
                let grip = |w: Vec2| sd_capsule(loc(w), vec2(-r * 0.1, r * 0.5), vec2(-r * 0.35, r * 1.55), r * 0.24);
                px.shadow(w, 30.0, &|w| b(w).min(nozzle(w)).min(grip(w)));
                px.body(w, &grip, rgb(0xC93A6B), 18.0, 0.6);
                px.body(w, &nozzle, rgb(0x3A3F4B), 12.0, 0.6);
                px.body(w, &b, rgb(0xF2558A), r * 0.5, 0.5);
                px.body(w, &|w| w.length() - r * 0.42, rgb(0x3A3F4B), 8.0, -0.5);
                for k in 0..4 { px.fill(ring(w, r * (0.08 + 0.09 * k as f32), 1.4), rgb(0x9AA3B2), 0.9); }
            }
            Kind::Wrench => {
                let f = |w: Vec2| {
                    let l = loc(w);
                    let shaft = sd_capsule(l, vec2(-half.x * 0.8, 0.0), vec2(half.x * 0.85, 0.0), 6.5);
                    // An open jaw at one end, a ring at the other.
                    let jaw = ((l + vec2(half.x * 0.88, 0.0)).length() - 19.0).max(-sd_box(l + vec2(half.x * 1.02, 0.0), vec2(half.x * 0.12, 8.0)));
                    let eye = ((l - vec2(half.x * 0.9, 0.0)).length() - 11.5).abs() - 5.0;
                    shaft.max(9.0 - (l - vec2(half.x * 0.9, 0.0)).length()).min(jaw).min(eye)
                };
                metal(&mut px, w, &f);
                px.fill(sd_capsule(l, vec2(-half.x * 0.5, 0.0), vec2(half.x * 0.55, 0.0), 2.2), rgb(0x8E9AA5), 0.8);
            }
            Kind::Screwdriver => {
                let blade = |w: Vec2| { let l = loc(w); sd_capsule(l, vec2(-half.x * 0.94, 0.0), vec2(half.x * 0.25, 0.0), 4.2).min(sd_box(l + vec2(half.x * 0.95, 0.0), vec2(8.0, 6.5))) };
                metal(&mut px, w, &blade);
                let col = [rgb(0xE8453C), rgb(0xF6B21B), rgb(0x2F9BE6)][seed.rem_euclid(3) as usize];
                let grip = |w: Vec2| { let l = loc(w); sd_capsule(l, vec2(half.x * 0.3, 0.0), vec2(half.x * 0.92, 0.0), 11.0 - 2.5 * smooth(half.x * 0.5, half.x * 0.32, l.x)) };
                px.shadow(w, 8.0, &grip);
                px.body(w, &grip, col, 10.0, 0.6);
                for y in [-5.0, 0.0, 5.0] { px.fill(sd_capsule(l, vec2(half.x * 0.46, y), vec2(half.x * 0.84, y), 1.2), col * 0.55, 0.8); }
            }
            Kind::SprayCan => {
                let b = |w: Vec2| rbox(loc(w) + vec2(half.x * 0.1, 0.0), vec2(half.x * 0.86, half.y), 9.0);
                let cap = |w: Vec2| rbox(loc(w) - vec2(half.x * 0.86, 0.0), vec2(half.x * 0.14, half.y * 0.74), 6.0);
                let col = [rgb(0xFF5A36), rgb(0x2EC4B6), rgb(0xB5179E)][seed.rem_euclid(3) as usize];
                px.shadow(w, 18.0, &|w| b(w).min(cap(w)));
                px.body(w, &cap, col, 12.0, 0.6);
                px.body(w, &b, rgb(0xD5DCE3), half.y * 0.8, 0.7);
                px.fill(sd_box(l + vec2(half.x * 0.12, 0.0), vec2(half.x * 0.66, half.y)).max(b(w)), col, 0.92);
                px.fill(((l.x + half.x * 0.12).abs() - half.x * 0.6).abs() - 2.0, rgb(0xFFFFFF), 0.8 * b01(b(w)));
            }
            Kind::Nut => {
                let b = |w: Vec2| hexagon(loc(w), r * 0.92) - 2.0;
                px.shadow(w, 12.0, &b);
                px.body(w, &b, rgb(0xC3CDD6), 9.0, 0.75);
                px.body(w, &|w| w.length() - r * 0.52, rgb(0x2E3238), 8.0, -0.6);
                px.fill(ring(w, r * 0.5, 1.5), rgb(0x8F9AA4), 0.9);
            }
            Kind::SparkPlug => {
                let f = |w: Vec2| { let l = loc(w); sd_box(l + vec2(half.x * 0.6, 0.0), vec2(half.x * 0.28, half.y * 0.55)).min(sd_capsule(l, vec2(half.x * 0.8, 0.0), vec2(half.x * 0.96, 0.0), 4.0)) };
                let white = |w: Vec2| rbox(loc(w) - vec2(half.x * 0.42, 0.0), vec2(half.x * 0.42, half.y * 0.6), 6.0);
                let nut = |w: Vec2| rbox(loc(w) + vec2(half.x * 0.16, 0.0), vec2(half.x * 0.2, half.y), 3.0);
                px.shadow(w, 12.0, &|w| f(w).min(white(w)).min(nut(w)));
                px.body(w, &f, rgb(0xAEB8C1) * if (l.x * 0.9).sin() > 0.0 { 1.0 } else { 0.75 }, 6.0, 0.7);
                px.body(w, &white, rgb(0xF8F8F4), 8.0, 0.6);
                px.body(w, &nut, rgb(0xC3CDD6), 7.0, 0.7);
            }
            Kind::PaintCan => {
                let b = |w: Vec2| w.length() - r;
                let col = [rgb(0xE8453C), rgb(0x2F9BE6), rgb(0xFFC93C), rgb(0x5CC15A)][seed.rem_euclid(4) as usize];
                px.shadow(w, 46.0, &b);
                px.body(w, &b, rgb(0xC9D3DC), 8.0, 0.75);
                px.body(w, &|w| w.length() - r * 0.9, rgb(0x98A4AF), 8.0, -0.6);
                let waves = 0.95 + 0.07 * (l.length() * 0.16 + (l.y.atan2(l.x) * 3.0).sin()).sin();
                px.body(w, &|w| w.length() - r * 0.82, col * waves, 12.0, -0.4);
                px.fill((w + vec2(0.3, 0.38) * r).length() - r * 0.12, Vec3::ONE, 0.5);
                // A drip over the rim.
                let drip = |w: Vec2| sd_capsule(loc(w), vec2(r * 0.8, 0.0), vec2(r * 1.04, 0.0), r * 0.09);
                px.body(w, &drip, col, 7.0, 0.6);
                // The brush rests across it.
                let stick = |w: Vec2| sd_capsule(loc(w), vec2(-r * 0.1, r * 0.2), vec2(-r * 0.95, -r * 0.75), r * 0.085);
                px.shadow(w, 16.0, &stick);
                px.body(w, &stick, rgb(0xD9A566), 7.0, 0.6);
            }
            Kind::Tyre => {
                let a = l.y.atan2(l.x);
                let b = |w: Vec2| { let l = loc(w); l.length() - r * (0.985 + 0.015 * ((l.y.atan2(l.x) * 44.0).sin() * 3.0).clamp(-1.0, 1.0)) };
                px.shadow(w, 46.0, &b);
                px.body(w, &b, rgb(0x2B2E34), r * 0.2, 0.45);
                for k in [0.86, 0.7] { px.fill(ring(w, r * k, 1.6), rgb(0x50555E), 0.9); }
                px.body(w, &|w| w.length() - r * 0.6, rgb(0x15171B), 10.0, -0.4);
                px.body(w, &|w| w.length() - r * 0.55, rgb(0xC3CDD6), 10.0, 0.7);
                // Windows between five spokes.
                let spoke = ((a * 5.0).cos() * 0.5 + 0.5) * r * 0.2;
                let hole = (l.length() - r * 0.46).max(r * 0.2 - l.length()).max(spoke - r * 0.13);
                px.fill(hole, rgb(0x1D2026), 1.0);
                px.body(w, &|w| w.length() - r * 0.13, rgb(0xE8453C), 8.0, 0.6);
            }
            Kind::Battery => {
                let b = |w: Vec2| rbox(loc(w), half, 10.0);
                px.shadow(w, 50.0, &b);
                px.body(w, &b, rgb(0x2A2F3A), 10.0, 0.5);
                px.body(w, &|w| rbox(loc(w) - vec2(0.0, half.y * 0.22), half * vec2(0.86, 0.56), 6.0), rgb(0xFFC93C), 4.0, 0.3);
                for (s, c) in [(-1.0, 0x2B6FD6), (1.0, 0xE8453C)] {
                    let at = vec2(s * half.x * 0.7, -half.y * 0.66);
                    px.body(w, &|w| (loc(w) - at).length() - 17.0, rgb(c), 5.0, 0.5);
                    px.body(w, &|w| (loc(w) - at).length() - 9.0, rgb(0xC9D3DC), 5.0, 0.8);
                    let q = l - at - vec2(-s * 34.0, 0.0);
                    px.fill(if s > 0.0 { sd_box(q, vec2(9.0, 2.2)).min(sd_box(q, vec2(2.2, 9.0))) } else { sd_box(q, vec2(9.0, 2.2)) }, Vec3::ONE, 0.9);
                }
            }
            Kind::Toolbox => {
                let b = |w: Vec2| rbox(loc(w), half, 12.0);
                px.shadow(w, 60.0, &b);
                px.body(w, &b, rgb(0xD3302F), 12.0, 0.55);
                px.fill(l.y.abs() - 1.5, rgb(0x7E1717), b01(b(w)));
                for s in [-1.0, 1.0] { px.body(w, &|w| rbox(loc(w) - vec2(s * half.x * 0.66, half.y * 0.9), vec2(16.0, 13.0), 3.0), rgb(0xC9D3DC), 5.0, 0.7); }
                let handle = |w: Vec2| rbox(loc(w), vec2(half.x * 0.5, 13.0), 12.0);
                px.shadow(w, 16.0, &handle);
                px.body(w, &handle, rgb(0x2A2D34), 11.0, 0.6);
            }
            Kind::TapeMeasure => {
                let b = |w: Vec2| rbox(loc(w), half, half.y * 0.45);
                // Some tape is pulled out.
                let tape = |w: Vec2| sd_box(loc(w) - vec2(half.x * 1.25, half.y * 0.72), vec2(half.x * 0.4, 8.0));
                px.shadow(w, 8.0, &tape);
                px.body(w, &tape, rgb(0xFFE14D), 4.0, 0.4);
                if tape(w) < -1.0 { px.fill(((l.x * 0.16).fract().abs() - 0.5).abs() * 6.0 - 1.0, rgb(0x2A2D34), 0.8); }
                px.shadow(w, 36.0, &b);
                px.body(w, &b, rgb(0xFFC93C), 14.0, 0.6);
                px.body(w, &|w| w.length() - half.y * 0.66, rgb(0x2A2D34), 8.0, 0.5);
                px.fill(w.length() - half.y * 0.42, rgb(0xE8453C), 1.0);
            }
            Kind::Gear => {
                let b = |w: Vec2| { let l = loc(w); l.length() - r * (0.9 + 0.1 * ((l.y.atan2(l.x) * 12.0).sin() * 3.0).clamp(-1.0, 1.0)) };
                px.shadow(w, 14.0, &b);
                px.body(w, &b, rgb(0xB98F4E), 8.0, 0.75);
                px.body(w, &|w| w.length() - r * 0.66, rgb(0x9A7438), 6.0, -0.5);
                for k in 0..5 { px.fill((l - Vec2::from_angle(k as f32 * 1.2566) * r * 0.44).length() - r * 0.12, rgb(0x2E3238), 1.0); }
                px.body(w, &|w| w.length() - r * 0.24, rgb(0xC9A15E), 5.0, 0.6);
                px.fill(w.length() - r * 0.12, rgb(0x2E3238), 1.0);
            }
            Kind::Jerrycan => {
                let b = |w: Vec2| rbox(loc(w), half, 24.0);
                let spout = |w: Vec2| sd_capsule(loc(w), vec2(-half.x * 0.86, -half.y * 0.6), vec2(-half.x * 1.12, -half.y * 0.8), 17.0);
                px.shadow(w, 56.0, &|w| b(w).min(spout(w)));
                px.body(w, &spout, rgb(0xFFC93C), 10.0, 0.6);
                px.body(w, &b, rgb(0x3F7D4E), 16.0, 0.55);
                let cross = sd_capsule(l, -half * 0.62, half * 0.62, 5.0).min(sd_capsule(l, half * vec2(-0.62, 0.62), half * vec2(0.62, -0.62), 5.0));
                px.fill(cross, rgb(0x2C5C38), 0.9);
                px.body(w, &|w| rbox(loc(w), half * vec2(0.6, 0.3), 8.0), rgb(0xF6EFD8), 4.0, 0.3);
            }
            Kind::Magnet => {
                // A horseshoe with bright tips, open along its own x axis.
                let f = |w: Vec2| {
                    let l = loc(w) + vec2(r * 0.15, 0.0);
                    let bow = if l.x < 0.0 { (l.length() - r * 0.62).abs() } else { (l.y.abs() - r * 0.62).abs().max(l.x - r * 0.9 + r * 0.24) };
                    bow - r * 0.24
                };
                px.shadow(w, 30.0, &f);
                px.body(w, &f, if l.x > r * 0.38 { rgb(0xDCE4EB) } else { rgb(0xE02B2B) }, 14.0, 0.65);
            }
            Kind::Hammer => {
                let handle = |w: Vec2| sd_capsule(loc(w), vec2(-half.x * 0.8, 0.0), vec2(half.x - 13.0, 0.0), 10.0 + 3.0 * smooth(0.0, half.x, loc(w).x));
                px.shadow(w, 14.0, &handle);
                px.body(w, &handle, if l.x > half.x * 0.3 { rgb(0xD3302F) } else { rgb(0xD9A566) }, 10.0, 0.6);
                let head = |w: Vec2| { let q = loc(w) + vec2(half.x * 0.82, 0.0); rbox(q, vec2(half.x * 0.12 + 5.0 * smooth(half.y * 0.4, half.y * 0.6, q.y), half.y), 5.0) };
                px.shadow(w, 26.0, &head);
                px.body(w, &head, rgb(0x9AA6B1), 12.0, 0.75);
            }
            Kind::Rag => {
                let wob = |w: Vec2| { let l = loc(w); rbox(l + 9.0 * vec2((l.y * 0.035).sin(), (l.x * 0.03).cos()), half - 12.0, 16.0) };
                px.shadow(w, 7.0, &wob);
                let check = ((l.x / 26.0).floor() as i32 & 1) + ((l.y / 26.0).floor() as i32 & 1);
                let fold = 0.92 + 0.12 * (l.x * 0.025 + (l.y * 0.03).sin() * 1.6).sin();
                px.body(w, &wob, [rgb(0xF3E9DA), rgb(0xDE7A6E), rgb(0xC23B3B)][check as usize] * fold, 10.0, 0.3);
                let stain = (l - half * vec2(0.3, -0.2)).length() - 34.0 * (1.0 + 0.4 * speckle(l * 0.04));
                px.fill(stain.max(wob(w)), rgb(0x2B2620), 0.6);
            }
            Kind::Blueprint => {
                let b = |w: Vec2| sd_box(loc(w), half);
                px.shadow(w, 4.0, &b);
                px.body(w, &b, rgb(0x23579E), 4.0, 0.25);
                let d = b(w);
                let grid = |step: f32| { let q = (l / step - (l / step).round()).abs() * step; q.x.min(q.y) };
                if d < -14.0 { px.fill(grid(26.0) - 0.6, rgb(0x6D9AD6), 0.45); }
                px.fill((d + 14.0).abs() - 1.4, rgb(0xE8F1FF), 0.9);
                // A little car, seen from above.
                let q = (l - half * vec2(-0.25, 0.1)) / (half.y * 0.5);
                let car = (rbox(q, vec2(1.15, 0.55), 0.22)).abs().min(rbox(q - vec2(0.1, 0.0), vec2(0.5, 0.4), 0.1).abs());
                let wheels = [(-0.7, -0.6), (0.7, -0.6), (-0.7, 0.6), (0.7, 0.6)].iter().map(|&(x, y)| rbox(q - vec2(x, y), vec2(0.2, 0.08), 0.03).abs()).fold(1e6, f32::min);
                px.fill(car.min(wheels) * half.y * 0.5 - 1.6, rgb(0xF4F8FF), 0.95 * b01(d));
            }
            Kind::Twig => {
                let f = |w: Vec2| { let l = loc(w); sd_capsule(l, vec2(-half.x, 0.0), vec2(half.x, 0.0), 5.0 + 1.5 * (l.x * 0.05).sin()).min(sd_capsule(l, vec2(half.x * 0.2, 0.0), vec2(half.x * 0.42, 24.0), 3.5)) };
                px.shadow(w, 6.0, &f);
                px.body(w, &f, rgb(0x7A5636) * (0.88 + 0.24 * speckle(l * 0.2)), 4.0, 0.3);
            }
            Kind::Pebble => {
                let b = |w: Vec2| { let l = loc(w); vec2(l.x, l.y * 1.25).length() - r };
                px.shadow(w, 10.0, &b);
                px.body(w, &b, rgb(0x9A9C9E) * (0.85 + 0.3 * speckle(w * 0.15 + seed.rem_euclid(50) as f32)), r * 0.7, 0.35);
            }
            Kind::Acorn => {
                let b = |w: Vec2| w.length() - r;
                px.shadow(w, 12.0, &b);
                let cap = rgb(0x6B4A2E) * (0.85 + 0.2 * (l.x * 0.5).sin() * (l.y * 0.5).sin());
                px.body(w, &b, if l.x < -r * 0.15 { cap } else { rgb(0xC99A4E) }, r * 0.8, 0.5);
                px.fill((l + vec2(r * 0.95, 0.0)).length() - r * 0.14, rgb(0x4A3320), 1.0);
            }
            Kind::Carrot => {
                let body = |w: Vec2| { let l = loc(w); sd_capsule(l, vec2(-half.x * 0.9, 0.0), vec2(half.x * 0.55, 0.0), half.y * (0.25 + 0.75 * smooth(-half.x, half.x * 0.5, l.x))) };
                let leaves = |w: Vec2| { let l = loc(w); (0..3).map(|k| sd_capsule(l, vec2(half.x * 0.55, 0.0), vec2(half.x * 0.98, (k as f32 - 1.0) * half.y * 0.8), 7.0)).fold(1e6, f32::min) };
                px.shadow(w, 14.0, &|w| body(w).min(leaves(w)));
                px.body(w, &leaves, rgb(0x4E9F50), 6.0, 0.4);
                px.body(w, &body, rgb(0xF08A24) * if (l.x * 0.12).sin() > 0.93 { 0.8 } else { 1.0 }, half.y * 0.8, 0.5);
            }
            Kind::Hose => {
                let b = |w: Vec2| sd_capsule(loc(w), vec2(-half.x + half.y, 0.0), vec2(half.x * 0.86, 0.0), half.y * 0.8);
                let nozzle = |w: Vec2| rbox(loc(w) - vec2(half.x * 0.92, 0.0), vec2(half.x * 0.08, half.y * 0.6), 3.0);
                px.shadow(w, 12.0, &|w| b(w).min(nozzle(w)));
                px.body(w, &nozzle, rgb(0xD9B44A), 6.0, 0.7);
                px.body(w, &b, rgb(0x3E9B57) * if (l.x * 0.35).sin() > 0.6 { 0.82 } else { 1.0 }, half.y * 0.7, 0.55);
            }
            Kind::FlowerPot => {
                let pot = |w: Vec2| w.length() - r;
                px.shadow(w, 40.0, &pot);
                px.body(w, &pot, rgb(0xC8643B), 12.0, 0.5);
                px.body(w, &|w| w.length() - r * 0.83, rgb(0x4A3426) * (0.8 + 0.4 * speckle(w * 0.3)), 10.0, -0.5);
                px.fill(w.length() - r * 0.72 * (0.9 + 0.1 * (l.y.atan2(l.x) * 7.0).sin()), rgb(0x4E9F50) * (0.8 + 0.3 * speckle(w * 0.12)), 0.95);
                let col = [rgb(0xFF6FA3), rgb(0xFFD23F), rgb(0xB27BE8), rgb(0xFF7043)][seed.rem_euclid(4) as usize];
                for k in 0..6 {
                    let c = if k == 5 { Vec2::ZERO } else { Vec2::from_angle(k as f32 * 1.2566 + seed.rem_euclid(7) as f32) * r * 0.44 };
                    for p in 0..6 { px.fill((l - c - Vec2::from_angle(p as f32 * 1.047) * r * 0.13).length() - r * 0.09, col, 1.0); }
                    px.fill((l - c).length() - r * 0.075, rgb(0xFFF3B0), 1.0);
                }
            }
            Kind::WateringCan => {
                let body = |w: Vec2| rbox(loc(w) + vec2(half.x * 0.2, 0.0), vec2(half.x * 0.62, half.y * 0.8), half.y * 0.5);
                let spout = |w: Vec2| sd_capsule(loc(w), vec2(half.x * 0.3, 0.0), vec2(half.x * 0.85, 0.0), 13.0).min((loc(w) - vec2(half.x * 0.9, 0.0)).length() - 26.0);
                let handle = |w: Vec2| ((loc(w) + vec2(half.x * 0.8, 0.0)).length() - half.y * 0.45).abs() - 9.0;
                px.shadow(w, 50.0, &|w| body(w).min(spout(w)).min(handle(w)));
                px.body(w, &handle, rgb(0x2E8F8A), 8.0, 0.6);
                px.body(w, &spout, rgb(0x2E8F8A), 10.0, 0.6);
                px.body(w, &body, rgb(0x38B2AC), 20.0, 0.6);
                px.body(w, &|w| rbox(loc(w) + vec2(half.x * 0.2, 0.0), vec2(half.x * 0.5, half.y * 0.62), half.y * 0.4), rgb(0x1E6E88), 14.0, -0.5);
                for k in 0..7 { px.fill((l - vec2(half.x * 0.9, 0.0) - Vec2::from_angle(k as f32 * 0.9) * 13.0).length() - 3.0, rgb(0x1B4D4A), 1.0); }
            }
            Kind::Gnome => {
                let body = |w: Vec2| w.length() - r * 0.8;
                px.shadow(w, 44.0, &body);
                for sgn in [-1.0, 1.0] {
                    let shoe = move |w: Vec2| { let q = loc(w) - vec2(r * 0.7, sgn * r * 0.3); vec2(q.x * 0.7, q.y).length() - r * 0.2 };
                    px.body(w, &shoe, rgb(0x4A3320), 6.0, 0.5);
                }
                px.body(w, &body, rgb(0x3D6FB6), r * 0.4, 0.4);
                let beard = |w: Vec2| { let q = loc(w) - vec2(r * 0.35, 0.0); vec2(q.x * 0.8, q.y).length() - r * 0.5 };
                px.body(w, &beard, rgb(0xF4F4F0), r * 0.3, 0.3);
                let hat = |w: Vec2| (loc(w) + vec2(r * 0.1, 0.0)).length() - r * 0.62;
                px.shadow(w, 14.0, &hat);
                px.body(w, &hat, rgb(0xD7263D), r * 0.6, 0.6);
                px.fill((l + vec2(r * 0.1, 0.0)).length() - r * 0.08, rgb(0xFF9A9A), 0.9);
            }
            Kind::Trowel => {
                let blade = |w: Vec2| { let q = loc(w) + vec2(half.x * 0.45, 0.0); (vec2(q.x / (half.x * 0.55), q.y / half.y).length() - 1.0) * half.y };
                let neck = |w: Vec2| sd_capsule(loc(w), vec2(0.0, 0.0), vec2(half.x * 0.3, 0.0), 6.0);
                metal(&mut px, w, &|w| blade(w).min(neck(w)));
                let handle = |w: Vec2| sd_capsule(loc(w), vec2(half.x * 0.3, 0.0), vec2(half.x * 0.9, 0.0), 12.0);
                px.shadow(w, 10.0, &handle);
                px.body(w, &handle, rgb(0xC8643B), 10.0, 0.6);
            }
            Kind::Leaf => {
                let f = |w: Vec2| { let l = loc(w); let c = half.x * 0.9; ((l - vec2(0.0, c * 0.72)).length() - c * 1.22).max((l + vec2(0.0, c * 0.72)).length() - c * 1.22) };
                let col = [rgb(0x5FA644), rgb(0xE0912B), rgb(0xD9B93B), rgb(0x7DB548)][seed.rem_euclid(4) as usize];
                px.shadow(w, 3.0, &f);
                px.body(w, &f, col * (0.92 + 0.12 * speckle(l * 0.1)), 6.0, 0.3);
                px.fill((((l.x - l.y.abs() * 0.8) / 28.0).fract().abs() - 0.5).abs() * 28.0 - 1.0, col * 0.78, 0.7 * b01(f(w) + 4.0));
                px.fill(l.y.abs() - 1.4, col * 0.68, b01(f(w)));
            }
            Kind::SeedPacket => {
                let b = |w: Vec2| rbox(loc(w), half, 5.0);
                px.shadow(w, 4.0, &b);
                px.body(w, &b, rgb(0xF6EFD8), 4.0, 0.25);
                px.fill(sd_box(l - vec2(0.0, half.y * 0.6), vec2(half.x, half.y * 0.32)).max(b(w)), rgb(0x4E9F50), 1.0);
                px.fill(sd_capsule(l, vec2(-half.x * 0.45, -half.y * 0.3), vec2(half.x * 0.25, -half.y * 0.3), 13.0), rgb(0xF08A24), 1.0);
                for k in -1..=1 { px.fill(sd_capsule(l, vec2(half.x * 0.3, -half.y * 0.3), vec2(half.x * 0.62, -half.y * 0.3 + k as f32 * 15.0), 4.0), rgb(0x4E9F50), 1.0); }
            }
            Kind::Remote => {
                let b = |w: Vec2| rbox(loc(w), half, half.y * 0.45);
                px.shadow(w, 14.0, &b);
                px.body(w, &b, rgb(0x2B2F3A), 7.0, 0.5);
                px.fill((l + vec2(half.x * 0.74, 0.0)).length() - half.y * 0.32, rgb(0xE53935), 1.0);
                let cell = vec2(half.x * 0.2, half.y * 0.5);
                let q = l - vec2(half.x * 0.1, 0.0);
                let c = (q / cell).round().clamp(vec2(-3.0, -1.0), vec2(3.0, 1.0)) * cell;
                px.fill((q - c).length() - half.y * 0.16, rgb(0x8E97A6), 1.0);
            }
            Kind::Popcorn => {
                let b = |w: Vec2| (0..5).map(|k| (w - Vec2::from_angle(k as f32 * 1.2566 + seed.rem_euclid(6) as f32) * r * 0.42).length() - r * 0.55).fold(w.length() - r * 0.6, f32::min);
                px.shadow(w, 10.0, &b);
                px.body(w, &b, rgb(0xFFF4D6), r * 0.35, 0.45);
                px.fill((l - vec2(r * 0.1, r * 0.05)).length() - r * 0.22, rgb(0xE9B44C), 0.8);
            }
            Kind::Cushion => {
                let b = |w: Vec2| rbox(loc(w), half, half.y * 0.35);
                px.shadow(w, 30.0, &b);
                let c = [rgb(0xD96C6C), rgb(0x5B8FB9), rgb(0xE3B448), rgb(0x7FB77E)][seed.rem_euclid(4) as usize];
                px.body(w, &b, c * if ((l.x + l.y) * 0.08).sin() > 0.55 { 0.86 } else { 1.0 }, half.y * 0.9, 0.5);
                px.body(w, &|w| loc(w).length() - 9.0, c * 0.7, 5.0, 0.6);
            }
            Kind::Needle => {
                let f = |w: Vec2| { let l = loc(w); sd_capsule(l, vec2(-half.x, 0.0), vec2(half.x, 0.0), 4.5).min((l + vec2(half.x, 0.0)).length() - 9.0) };
                px.shadow(w, 5.0, &f);
                px.body(w, &f, if l.x < -half.x + 10.0 { rgb(0xE85D75) } else { rgb(0xC9CED6) }, 4.0, 0.6);
            }
            Kind::Coaster => {
                let b = |w: Vec2| w.length() - r;
                px.shadow(w, 3.0, &b);
                px.body(w, &b, rgb(0xC9A26B) * (0.9 + 0.2 * speckle(w * 0.4)), 4.0, 0.3);
                px.fill(ring(w, r * 0.8, 2.0), rgb(0x8A6B3F), 0.7);
            }
            Kind::Magazine => {
                let b = |w: Vec2| rbox(loc(w), half, 4.0);
                px.shadow(w, 4.0, &b);
                let c = [rgb(0xD7263D), rgb(0x1E88E5), rgb(0x8E44AD)][seed.rem_euclid(3) as usize];
                px.body(w, &b, c, 3.0, 0.3);
                px.fill(sd_box(l - vec2(0.0, half.y * 0.28), vec2(half.x * 0.82, half.y * 0.5)), rgb(0xFBF7EC), 0.92);
                px.fill((l - vec2(-half.x * 0.3, half.y * 0.28)).length() - half.y * 0.3, rgb(0xFFD23F), 1.0);
            }
            Kind::Newspaper => {
                let b = |w: Vec2| rbox(loc(w), vec2(half.x, half.y * 0.85), half.y * 0.5);
                px.shadow(w, 12.0, &b);
                let print = if (l.x * 0.5).sin() > 0.2 && l.y.abs() < half.y * 0.5 && (l.y * 0.9).sin() > 0.0 { 0.72 } else { 1.0 };
                px.body(w, &b, rgb(0xE8E4D8) * print, half.y * 0.7, 0.5);
                px.fill(sd_box(l, vec2(7.0, half.y)), rgb(0xD7263D), b01(b(w)));
            }
            Kind::Yarn => yarn_ball(&mut px, w, r, [rgb(0xE85D75), rgb(0x4DB6AC), rgb(0xF2B134)][seed.rem_euclid(3) as usize]),
            Kind::Brick => {
                let b = |w: Vec2| rbox(loc(w), half, 5.0);
                let c = [rgb(0xE53935), rgb(0x1E88E5), rgb(0xFDD835), rgb(0x43A047)][seed.rem_euclid(4) as usize];
                px.shadow(w, 34.0, &b);
                px.body(w, &b, c, 6.0, 0.45);
                let p = half.x.min(half.y);
                if b(w) < -p * 0.3 { px.body(w, &|w| { let l = loc(w); (l - ((l / p).floor() + 0.5) * p).length() - p * 0.3 }, c, 4.0, 0.5); }
            }
            Kind::Crayon => {
                let c = [rgb(0xE53935), rgb(0x1E88E5), rgb(0x43A047), rgb(0xFB8C00), rgb(0x8E44AD)][seed.rem_euclid(5) as usize];
                let body = |w: Vec2| rbox(loc(w) + vec2(half.x * 0.12, 0.0), vec2(half.x * 0.88, half.y * 0.8), half.y * 0.3);
                let tip = |w: Vec2| { let l = loc(w); sd_capsule(l, vec2(half.x * 0.74, 0.0), vec2(half.x * 0.97, 0.0), half.y * (0.75 - 0.6 * smooth(half.x * 0.74, half.x, l.x))) };
                px.shadow(w, 12.0, &|w| body(w).min(tip(w)));
                px.body(w, &tip, c, half.y * 0.6, 0.5);
                px.body(w, &body, if (l.x + half.x * 0.1).abs() < half.x * 0.45 { rgb(0xFBF7EC).lerp(c, 0.25) } else { c }, half.y * 0.7, 0.55);
            }
            Kind::Teddy => {
                let head = |w: Vec2| w.length() - r * 0.72;
                let ears = |w: Vec2| { let l = loc(w); (0..2).map(|k| (l - vec2(-r * 0.35, (k as f32 - 0.5) * r * 1.3)).length() - r * 0.3).fold(1e6, f32::min) };
                px.shadow(w, 44.0, &|w| head(w).min(ears(w)));
                px.body(w, &ears, rgb(0xA9713F), r * 0.2, 0.5);
                px.body(w, &head, rgb(0xB98250), r * 0.6, 0.5);
                px.fill((l - vec2(r * 0.3, 0.0)).length() - r * 0.3, rgb(0xE8CDA5), 1.0);
                px.fill((l - vec2(r * 0.42, 0.0)).length() - r * 0.09, rgb(0x2B1D14), 1.0);
                for s in [-1.0, 1.0] { px.fill((l - vec2(r * 0.05, s * r * 0.28)).length() - r * 0.07, rgb(0x2B1D14), 1.0); }
            }
            Kind::Dice => {
                let b = |w: Vec2| rbox(loc(w), half, half.x * 0.22);
                px.shadow(w, 14.0, &b);
                px.body(w, &b, rgb(0xFAFAFA), 8.0, 0.4);
                let n = seed.rem_euclid(6) + 1;
                for (i, (x, y)) in [(0.0, 0.0), (-0.5, -0.5), (0.5, 0.5), (0.5, -0.5), (-0.5, 0.5), (-0.5, 0.0), (0.5, 0.0)].into_iter().enumerate() {
                    let on = match i { 0 => n % 2 == 1, 1 | 2 => n > 1, 3 | 4 => n > 3, _ => n == 6 };
                    if on { px.fill((l - vec2(x, y) * half).length() - half.x * 0.13, rgb(0x1B1F2A), 1.0); }
                }
            }
            Kind::Puzzle => {
                let b = |w: Vec2| { let l = loc(w); rbox(l, half * 0.8, 5.0).min((l - vec2(half.x * 0.85, 0.0)).length() - half.y * 0.28).max(half.y * 0.28 - (l - vec2(0.0, half.y * 0.75)).length()) };
                px.shadow(w, 4.0, &b);
                let c = [rgb(0x4FC3F7), rgb(0xFFB74D), rgb(0xAED581), rgb(0xF48FB1)][seed.rem_euclid(4) as usize];
                px.body(w, &b, c, 4.0, 0.35);
            }
            Kind::Napkin => {
                let b = |w: Vec2| rbox(loc(w), half, 6.0);
                px.shadow(w, 4.0, &b);
                let on = |v: f32| ((v / 44.0).floor() as i32).rem_euclid(2) == 0;
                let tone = on(l.x) as i32 + on(l.y) as i32;
                let c = [rgb(0xFBF6EE), rgb(0xEFA6A0), rgb(0xDB5A55)][tone as usize];
                px.body(w, &b, c * (0.95 + 0.05 * (l.x * 1.6).sin() * (l.y * 1.6).sin()), 5.0, 0.25);
            }
        }
        px
    })
}

fn b01(d: f32) -> f32 { (0.5 - d).clamp(0.0, 1.0) }

pub const CEREAL: [u32; 4] = [0xE8A33D, 0xE4572E, 0x76B041, 0x9A5FC0];

fn hoop(px: &mut Px, p: Vec2, r: f32, c: u32) {
    let s = |p: Vec2| ring(p, r * 0.68, r * 0.32);
    if p.length() > r * 1.8 { return; }
    px.shadow(p, 3.0, &s);
    px.body(p, &s, rgb(c), r * 0.3, 0.55);
}

fn hexagon(p: Vec2, r: f32) -> f32 {
    let q = p.abs();
    (q.x * 0.866 + q.y * 0.5).max(q.y) - r
}

/// The cars that have to be earned, seen from above with the nose up. Painted four times life size, to stay sharp when shown large.
pub fn car(paint: usize) -> Picture {
    const K: f32 = 4.0;
    fn bx(c: Vec2, half: Vec2, r: f32) -> impl Fn(Vec2) -> f32 { move |w| rbox(w / K - c, half, r) * K }
    /// A part with a dark outline.
    fn part(px: &mut Px, w: Vec2, f: &dyn Fn(Vec2) -> f32, c: Vec3, relief: f32) {
        px.fill(f(w) - 1.2 * K, rgb(0x1B1F2A), 1.0);
        px.body(w, f, c, 2.6 * K, relief);
    }
    fn wheels(px: &mut Px, w: Vec2, x: f32, front: f32, back: f32, half: Vec2) {
        for (sx, y) in [(-x, front), (x, front), (-x, back), (x, back)] { part(px, w, &bx(vec2(sx, y), half, 2.0), rgb(0x2A2F3A), 0.5); }
    }
    Picture::bake(Vec2::ZERO, vec2(18.5, 34.0) * K, move |w| {
        let mut px = Px::default();
        let l = w / K;
        let (glass, lamp) = (rgb(0x22303F), rgb(0xFFF1B8));
        match paint {
            5 => {
                let c = rgb(0xFF7A1A);
                wheels(&mut px, w, 13.6, -20.0, 21.0, vec2(4.0, 8.0));
                part(&mut px, w, &bx(vec2(0.0, -30.5), vec2(15.0, 2.4), 1.2), rgb(0x2A2F3A), 0.4);
                part(&mut px, w, &bx(vec2(0.0, 30.2), vec2(15.5, 2.8), 1.2), rgb(0x2A2F3A), 0.4);
                part(&mut px, w, &bx(vec2(0.0, 9.0), vec2(11.0, 9.5), 4.5), c * 0.85, 0.5);
                let body = |w: Vec2| { let l = w / K; (sd_capsule(l, vec2(0.0, -27.0), vec2(0.0, 25.0), 0.0) - (4.0 + 5.5 * smooth(-27.0, 2.0, l.y))) * K };
                part(&mut px, w, &body, c, 0.55);
                px.fill((l.x.abs() - 1.3).max(l.y + 5.0).max(-l.y - 27.0) * K, Vec3::ONE, 1.0);
                px.body(w, &|w| ((w / K - vec2(0.0, 6.0)).length() - 5.0) * K, rgb(0x1B1F2A), 5.0, -0.5);
                px.body(w, &|w| ((w / K - vec2(0.0, 6.6)).length() - 3.1) * K, rgb(0xF4F4F0), 9.0, 0.6);
            }
            6 => {
                let c = rgb(0x2EC4B6);
                wheels(&mut px, w, 14.2, -20.0, 21.0, vec2(4.0, 9.0));
                part(&mut px, w, &bx(vec2(0.0, -31.6), vec2(10.5, 1.4), 0.7), rgb(0xC4CBD6), 0.5);
                part(&mut px, w, &bx(vec2(0.0, 0.5), vec2(13.0, 30.5), 4.0), c, 0.5);
                px.body(w, &bx(vec2(0.0, 16.0), vec2(10.0, 12.5), 2.0), c * 0.6, 7.0, -0.6);
                for k in 0..4 { px.fill(((l.y - (7.0 + k as f32 * 6.0)).abs() - 0.45).max(l.x.abs() - 9.5) * K, c * 0.45, 0.8); }
                px.body(w, &bx(vec2(0.0, -15.0), vec2(10.5, 4.0), 2.0), glass, 6.0, -0.4);
                px.body(w, &bx(vec2(0.0, -6.0), vec2(11.0, 5.6), 2.6), c.lerp(Vec3::ONE, 0.3), 9.0, 0.6);
                px.fill(rbox(l - vec2(0.0, -24.5), vec2(4.0, 1.3), 0.6) * K, c * 0.55, 1.0);
                for sx in [-8.5, 8.5] { px.fill(((l - vec2(sx, -28.6)).length() - 1.9) * K, lamp, 1.0); }
            }
            _ => {
                let c = rgb(0x9B5DE5);
                let gold = rgb(0xFFD23F);
                wheels(&mut px, w, 14.6, -19.5, 20.5, vec2(3.2, 7.5));
                part(&mut px, w, &bx(vec2(0.0, 30.6), vec2(13.0, 2.2), 1.0), c * 0.55, 0.4);
                let body = bx(vec2(0.0, 0.0), vec2(14.2, 31.5), 9.0);
                part(&mut px, w, &body, c, 0.55);
                for sx in [-3.2, 3.2] { px.fill(((l.x - sx).abs() - 1.5).max(body(w) / K + 1.2) * K, gold, 1.0); }
                px.body(w, &bx(vec2(0.0, -11.0), vec2(10.6, 4.8), 3.0), glass, 6.0, -0.4);
                px.body(w, &bx(vec2(0.0, 19.5), vec2(9.6, 3.4), 2.4), glass, 6.0, -0.4);
                px.body(w, &bx(vec2(0.0, 4.0), vec2(11.0, 9.4), 4.0), c.lerp(Vec3::ONE, 0.25), 9.0, 0.6);
                for sx in [-3.2, 3.2] { px.fill(((l.x - sx).abs() - 1.5).max((l.y - 4.0).abs() - 8.6) * K, gold, 1.0); }
                for sx in [-9.0, 9.0] { px.fill(((l - vec2(sx, -28.6)).length() - 1.9) * K, lamp, 1.0); }
            }
        }
        px
    })
}

/// One loose flower, white so that it can be tinted.
fn yarn_ball(px: &mut Px, w: Vec2, r: f32, c: Vec3) {
    let b = |w: Vec2| w.length() - r;
    px.shadow(w, r * 0.3, &b);
    let strand = ((w.x * 0.9 + w.y * 0.5) * 0.35 + w.length() / r * 3.0).sin() * ((w.y - w.x * 0.4) * 0.3).sin();
    px.body(w, &b, c * (0.86 + 0.16 * strand), r * 0.8, 0.5);
}

/// A ball of wool.
pub fn yarn(r: f32) -> Picture {
    Picture::bake(Vec2::ZERO, Vec2::splat(r + 50.0), move |w| { let mut px = Px::default(); yarn_ball(&mut px, w, r, rgb(0xE85D75)); px })
}

pub fn ball(r: f32) -> Picture {
    Picture::bake(Vec2::ZERO, Vec2::splat(r + 50.0), move |w| {
        let mut px = Px::default();
        let b = |w: Vec2| w.length() - r;
        px.shadow(w, 24.0, &b);
        let k = ((w.y.atan2(w.x) / std::f32::consts::TAU + 1.0) * 6.0) as usize % 6;
        px.body(w, &b, rgb([0xE53935, 0xFAFAFA, 0x1E88E5, 0xFAFAFA, 0xFDD835, 0xFAFAFA][k]), r * 0.8, 0.5);
        px.fill(w.length() - r * 0.16, Vec3::ONE, 1.0);
        px
    })
}

/// One piece of popcorn, white so that it can be tinted.
pub fn kernel() -> Picture {
    Picture::bake(Vec2::ZERO, Vec2::splat(16.0), |w| {
        let mut px = Px::default();
        let f = |w: Vec2| (0..3).map(|k| (w - Vec2::from_angle(k as f32 * 2.094) * 4.0).length() - 5.0).fold(1e6, f32::min);
        px.shadow(w, 3.0, &f);
        px.body(w, &f, rgb(0xF6F6F6), 4.0, 0.4);
        px
    })
}

/// One bead, white so that it can be tinted.
pub fn bead() -> Picture {
    Picture::bake(Vec2::ZERO, Vec2::splat(16.0), |w| {
        let mut px = Px::default();
        let f = |w: Vec2| ring(w, 5.5, 3.6);
        px.shadow(w, 3.0, &f);
        px.body(w, &f, rgb(0xF6F6F6), 3.0, 0.6);
        px
    })
}

/// A cushion to bounce on.
pub fn cushion(s: &Spring) -> Picture {
    let (ang, half) = (s.ang, s.half);
    Picture::bake(s.pos, Vec2::splat(half.length() + 30.0), move |w| {
        let mut px = Px::default();
        let b = |w: Vec2| rbox(to_local(w, Vec2::ZERO, ang), half, 14.0);
        let l = to_local(w, Vec2::ZERO, ang);
        px.shadow(w, 10.0, &b);
        px.body(w, &b, rgb(0x7E57C2) * if (l.y * 0.12).sin() > 0.7 { 0.85 } else { 1.0 }, 14.0, 0.5);
        for k in -2..=2 {
            let y = (l.y - k as f32 * half.y * 0.38).abs();
            px.fill(((l.x + y * 0.8 - half.x * 0.25).abs() - 5.0).max(y - 17.0), rgb(0xFFFFFF), 0.9);
        }
        px
    })
}

/// A woven rug with diamonds, 1024 by 1024, repeating.
pub fn rug(base: u32, accent: u32) -> Picture {
    surface(move |p| {
        let weave = 0.93 + 0.07 * (p.x * 1.20264).sin() * (p.y * 1.20264).sin() + 0.06 * hash((p.x * 0.5) as i32, (p.y * 0.5) as i32);
        let q = (p / 256.0 - (p / 256.0).floor() - 0.5).abs() * 256.0;
        rgb(base).lerp(rgb(accent), smooth(9.0, 5.0, (q.x + q.y - 64.0).abs()) * 0.8) * weave
    })
}

/// A foam play mat, 1024 by 1024, repeating.
pub fn foam(base: u32) -> Picture {
    surface(move |p| {
        let dots = ((p.x * 0.3927).sin() * (p.y * 0.3927).sin()).abs();
        let q = p - (p / 512.0).floor() * 512.0;
        let seam = q.x.min(q.y).min(512.0 - q.x).min(512.0 - q.y);
        rgb(base) * (0.93 + 0.07 * dots) * (0.8 + 0.2 * smooth(0.0, 5.0, seam))
    })
}

pub fn flower() -> Picture {
    Picture::bake(Vec2::ZERO, Vec2::splat(16.0), |w| {
        let mut px = Px::default();
        let f = |w: Vec2| (0..5).map(|k| (w - Vec2::from_angle(k as f32 * 1.2566) * 5.5).length() - 4.6).fold(1e6, f32::min);
        px.shadow(w, 3.0, &f);
        px.body(w, &f, rgb(0xF4F4F4), 3.0, 0.3);
        px.fill(w.length() - 3.2, rgb(0x707070), 1.0);
        px
    })
}

/// A ladybird walking along its own x axis.
pub fn ladybug(r: f32) -> Picture {
    Picture::bake(Vec2::ZERO, Vec2::splat(r + 50.0), move |w| {
        let mut px = Px::default();
        let dark = rgb(0x1B1F2A);
        let head = |w: Vec2| (w - vec2(r * 0.72, 0.0)).length() - r * 0.36;
        let body = |w: Vec2| vec2(w.x * 0.92, w.y).length() - r * 0.85;
        px.shadow(w, 16.0, &|w| body(w).min(head(w)));
        px.body(w, &head, dark, r * 0.2, 0.5);
        for s in [-1.0, 1.0] { px.fill((w - vec2(r * 0.92, s * r * 0.17)).length() - r * 0.07, Vec3::ONE, 1.0); }
        px.body(w, &body, rgb(0xE02B2B), r * 0.7, 0.6);
        px.fill(w.y.abs() - 1.6, dark, b01(body(w)));
        for (x, y, q) in [(0.3, 0.42, 0.16), (-0.25, 0.45, 0.19), (-0.62, 0.2, 0.12)] {
            for s in [-1.0, 1.0] { px.fill((w - vec2(x * r, s * y * r)).length() - q * r, dark, b01(body(w) + 2.0)); }
        }
        px
    })
}

/// A row of toadstools to bounce on.
pub fn mushrooms(s: &Spring) -> Picture {
    let (ang, half) = (s.ang, s.half);
    Picture::bake(s.pos, Vec2::splat(half.length() + 30.0), move |w| {
        let mut px = Px::default();
        let step = half.y * 2.0 / 5.0;
        let place = move |w: Vec2| { let l = to_local(w, Vec2::ZERO, ang); vec2(l.x, ((l.y + half.y) / step).rem_euclid(1.0) * step - step / 2.0) };
        let cap = move |w: Vec2| if to_local(w, Vec2::ZERO, ang).y.abs() > half.y { 1e3 } else { place(w).length() - half.x * 0.93 };
        px.shadow(w, 12.0, &cap);
        px.body(w, &cap, rgb(0xD7263D), 20.0, 0.6);
        for (dx, dy, q) in [(0.0, 0.0, 6.0), (12.0, 10.0, 4.0), (-12.0, -9.0, 4.5), (-9.0, 13.0, 3.5), (11.0, -12.0, 3.5)] {
            px.fill((place(w) - vec2(dx, dy)).length() - q, Vec3::ONE, b01(cap(w) + 3.0));
        }
        px
    })
}

/// A saw blade, to be spun.
pub fn saw(r: f32) -> Picture {
    Picture::bake(Vec2::ZERO, Vec2::splat(r + 12.0), move |w| {
        let mut px = Px::default();
        let a = w.y.atan2(w.x);
        let tooth = (a / std::f32::consts::TAU * 20.0).rem_euclid(1.0);
        let d = w.length() - r * (0.86 + 0.16 * tooth);
        px.fill(d, rgb(0xB4BFC9) * (0.92 + 0.1 * (w.length() * 0.8).sin()), 1.0);
        px.fill(d.max(r * 0.84 - w.length()), rgb(0xE9EEF2), 0.8);
        px.fill(ring(w, r * 0.6, 1.5), rgb(0x7F8B96), 0.9);
        for k in 0..4 { px.fill((w - Vec2::from_angle(k as f32 * 1.5708) * r * 0.42).length() - r * 0.08, rgb(0x2E3238), 1.0); }
        px.fill(w.length() - r * 0.24, rgb(0xE8453C), 1.0);
        px.fill(w.length() - r * 0.09, rgb(0x2E3238), 1.0);
        px
    })
}

/// One loose nut, white so that it can be tinted.
pub fn nut() -> Picture {
    Picture::bake(Vec2::ZERO, Vec2::splat(16.0), |w| {
        let mut px = Px::default();
        let b = |w: Vec2| hexagon(w, 8.0) - 1.0;
        px.shadow(w, 4.0, &b);
        px.body(w, &b, rgb(0xF2F2F2), 4.0, 0.6);
        px.fill(w.length() - 4.0, rgb(0x2E3238), 0.85);
        px
    })
}

fn surface(paint: impl Fn(Vec2) -> Vec3) -> Picture {
    const N: usize = 1024;
    let mut bytes = Vec::with_capacity(N * N * 4);
    for y in 0..N {
        for x in 0..N {
            let c = paint(vec2(x as f32 + 0.5, y as f32 + 0.5)).clamp(Vec3::ZERO, Vec3::ONE);
            bytes.extend([(c.x * 255.0) as u8, (c.y * 255.0) as u8, (c.z * 255.0) as u8, 255]);
        }
    }
    Picture::new(N, N, bytes)
}

/// Steel sheet with raised lozenges, 1024 by 1024, repeating.
pub fn tread_plate(base: u32) -> Picture {
    surface(move |p| {
        let cell = (p / 64.0).floor();
        let q = p - (cell + 0.5) * 64.0;
        let s = if (cell.x + cell.y) as i32 % 2 == 0 { 1.0 } else { -1.0 };
        let l = vec2(q.x + q.y * s, q.y - q.x * s) * 0.7071;
        let d = (l.x / 24.0).powi(2) + (l.y / 6.5).powi(2) - 1.0;
        let light = if d < 0.0 { 0.1 - 0.14 * (q.x + q.y) / 24.0 } else { -0.12 * smooth(0.9, 0.0, d) };
        rgb(base) * (0.93 + 0.1 * noise(p / 64.0, 16, 16) + 0.05 * noise(vec2(p.x / 128.0, p.y / 2.0), 8, 512) + light)
    })
}

/// Painted sheet metal with scratches, 1024 by 1024, repeating.
pub fn painted_metal(base: u32) -> Picture {
    surface(move |p| {
        let cloud = noise(p / 128.0, 8, 8) * 0.12 + noise(p / 8.0, 128, 128) * 0.04;
        let scratch = smooth(0.86, 0.97, noise(vec2(p.x / 128.0 + p.y / 512.0, p.y / 2.0), 8, 512));
        let seam = (p.y % 512.0).min(512.0 - p.y % 512.0);
        rgb(base).lerp(rgb(0xD9C4BC), scratch * 0.3) * (0.9 + cloud) * (0.7 + 0.3 * smooth(0.0, 4.0, seam))
    })
}

/// Checked cloth, 1024 by 1024, repeating.
pub fn gingham(base: u32) -> Picture {
    surface(move |p| {
        let stripe = |v: f32| ((v / 64.0).floor() as i32 & 1) as f32;
        rgb(base) * (1.0 - 0.13 * (stripe(p.x) + stripe(p.y))) * (0.95 + 0.07 * hash((p.x * 0.5) as i32, (p.y * 0.5) as i32))
    })
}

/// Cutting mat with a printed grid, 1024 by 1024, repeating.
pub fn cutting_mat(base: u32, ink: u32) -> Picture {
    surface(move |p| {
        let line = |step: f32, w: f32| { let q = (p / step - (p / step).round()).abs() * step; smooth(w + 0.8, w - 0.8, q.x.min(q.y)) };
        let cut = smooth(0.9, 0.98, noise(vec2(p.x / 256.0, p.y / 2.0 + (p.x * 0.0061359).sin() * 6.0), 4, 512));
        let c = rgb(base) * (0.94 + 0.08 * noise(p / 16.0, 64, 64));
        c.lerp(rgb(ink), (line(32.0, 0.6) * 0.16).max(line(256.0, 1.8) * 0.5)) * (1.0 - 0.14 * cut)
    })
}

/// A rubber duck seen from above, looking along its own x axis.
fn duck_body(px: &mut Px, w: Vec2, loc: &dyn Fn(Vec2) -> Vec2, r: f32) {
    let l = loc(w);
    let body = |w: Vec2| { let l = loc(w) + vec2(r * 0.08, 0.0); let tail = smooth(-r * 0.4, -r, l.x); (vec2(l.x * 0.86, l.y * (1.12 + 0.9 * tail)).length() - r * 0.84) * 0.8 };
    px.shadow(w, r * 0.35, &body);
    px.body(w, &body, rgb(0xFFD21F), r * 0.5, 0.5);
    for s in [-1.0, 1.0] {
        let wing = move |w: Vec2| { let q = loc(w) - vec2(-r * 0.2, s * r * 0.5); (vec2(q.x * 0.55, q.y).length() - r * 0.22) * 0.9 };
        px.body(w, &wing, rgb(0xF7BE0A), r * 0.16, 0.5);
    }
    let beak = |w: Vec2| { let q = loc(w) - vec2(r * 0.88, 0.0); (vec2(q.x, q.y * 0.75).length() - r * 0.22) * 0.9 };
    px.body(w, &beak, rgb(0xFF7A1A), r * 0.14, 0.5);
    let head = |w: Vec2| (loc(w) - vec2(r * 0.4, 0.0)).length() - r * 0.44;
    px.shadow(w, r * 0.2, &head);
    px.body(w, &head, rgb(0xFFDB3B), r * 0.34, 0.5);
    for s in [-1.0, 1.0] {
        let eye = l - vec2(r * 0.58, s * r * 0.23);
        px.fill(eye.length() - r * 0.1, rgb(0x1B1F2A), 1.0);
        px.fill((eye + r * 0.03).length() - r * 0.035, Vec3::ONE, 1.0);
    }
}

/// A duck to be turned in the direction it swims.
pub fn duck(r: f32) -> Picture {
    Picture::bake(Vec2::ZERO, Vec2::splat(r + 50.0), move |w| { let mut px = Px::default(); duck_body(&mut px, w, &|w| w, r); px })
}

/// One loose bath pearl, white so that it can be tinted.
pub fn pearl() -> Picture {
    Picture::bake(Vec2::ZERO, Vec2::splat(16.0), |w| {
        let mut px = Px::default();
        let b = |w: Vec2| w.length() - 8.0;
        px.shadow(w, 4.0, &b);
        px.body(w, &b, rgb(0xF0F0F0), 7.0, 0.5);
        px.fill((w + 2.6).length() - 2.0, Vec3::ONE, 0.9);
        px
    })
}

pub fn sponge(s: &Spring) -> Picture {
    let (ang, half) = (s.ang, s.half);
    Picture::bake(s.pos, Vec2::splat(half.length() + 30.0), move |w| {
        let mut px = Px::default();
        let b = |w: Vec2| rbox(to_local(w, Vec2::ZERO, ang), half, 9.0);
        let l = to_local(w, Vec2::ZERO, ang);
        px.shadow(w, 10.0, &b);
        px.body(w, &b, if l.x > half.x * 0.45 { rgb(0x4CAF6E) } else { rgb(0xFFD84D) }, 8.0, 0.5);
        // Pores of different sizes, and an arrow pointing up and over.
        let cell = (l / 15.0).floor();
        let (i, j) = (cell.x as i32, cell.y as i32);
        let q = l - (cell + 0.3 + 0.4 * vec2(hash(i, j), hash(j + 9, i))) * 15.0;
        if b(w) < -5.0 { px.fill(q.length() - 1.5 - 3.0 * hash(i + 5, j + 2), px.c * 0.78, 0.8); }
        for k in -2..=2 {
            let y = (l.y - k as f32 * half.y * 0.38).abs();
            px.fill(((l.x + y * 0.8 - half.x * 0.25).abs() - 5.0).max(y - 17.0), rgb(0xFFFFFF), 0.9);
        }
        px
    })
}

/// Square tiles with joints, 1024 by 1024, repeating. `per_side` must divide 1024.
pub fn tiles(base: u32, joint: u32, per_side: i32, seed: i32) -> Picture {
    const N: usize = 1024;
    let size = N as f32 / per_side as f32;
    let mut bytes = Vec::with_capacity(N * N * 4);
    for y in 0..N {
        for x in 0..N {
            let p = vec2(x as f32 + 0.5, y as f32 + 0.5);
            let cell = (p / size).floor();
            let q = p - (cell + 0.5) * size;
            let d = rbox(q, Vec2::splat(size / 2.0 - 2.0), size * 0.04);
            let tone = 0.95 + 0.1 * hash(cell.x as i32 + seed, cell.y as i32);
            let gleam = 0.05 * noise(p / 64.0, 16, 16) - 0.025;
            let edge = smooth(-5.0, 0.0, d) * if q.x + q.y < 0.0 { 0.12 } else { -0.12 };
            let c = rgb(joint).lerp((rgb(base) * (tone + gleam + edge)).min(Vec3::ONE), (0.5 - d).clamp(0.0, 1.0));
            bytes.extend([(c.x * 255.0) as u8, (c.y * 255.0) as u8, (c.z * 255.0) as u8, 255]);
        }
    }
    Picture::new(N, N, bytes)
}

/// Polished marble, 1024 by 1024, repeating.
pub fn marble_top(base: u32, vein: u32) -> Picture {
    const N: usize = 1024;
    let mut bytes = Vec::with_capacity(N * N * 4);
    for y in 0..N {
        for x in 0..N {
            let p = vec2(x as f32, y as f32) / 1024.0;
            let warp = noise(p * 8.0, 8, 8) + 0.5 * noise(p * 16.0, 16, 16) + 0.25 * noise(p * 32.0, 32, 32);
            let band = ((p.x * 2.0 + p.y + warp * 0.42) * std::f32::consts::TAU).sin().abs();
            let thin = ((p.y * 3.0 - p.x + warp * 0.6) * std::f32::consts::TAU).sin().abs();
            let v = 0.36 * (1.0 - smooth(0.0, 0.22, band)) + 0.22 * (1.0 - smooth(0.0, 0.1, thin)) + 0.16 * warp;
            let c = rgb(base).lerp(rgb(vein), v.min(1.0));
            bytes.extend([(c.x * 255.0) as u8, (c.y * 255.0) as u8, (c.z * 255.0) as u8, 255]);
        }
    }
    Picture::new(N, N, bytes)
}

/// One loose push pin, white so that it can be tinted.
pub fn pin() -> Picture {
    Picture::bake(Vec2::ZERO, Vec2::splat(16.0), |w| {
        let mut px = Px::default();
        let b = |w: Vec2| w.length() - 8.5;
        px.shadow(w, 5.0, &b);
        px.body(w, &b, rgb(0xE8E8E8), 4.0, 0.5);
        px.shadow(w, 2.0, &|w| w.length() - 4.5);
        px.body(w, &|w| w.length() - 4.8, rgb(0xFFFFFF), 3.0, 0.4);
        px
    })
}

pub fn marble(r: f32) -> Picture {
    Picture::bake(Vec2::ZERO, Vec2::splat(r + 50.0), move |w| {
        let mut px = Px::default();
        let b = |w: Vec2| w.length() - r;
        px.shadow(w, 24.0, &b);
        let twist = (w.x * 0.09 + (w.y * 0.07).sin() * 1.8).sin();
        let c = rgb(0x8FD3E8).lerp(rgb(0x2456A6), smooth(0.2, 0.6, twist)).lerp(rgb(0xFFF3B0), smooth(-0.75, -0.95, twist));
        px.body(w, &b, c, r * 0.8, 0.5);
        px.fill((w + vec2(0.36, 0.42) * r).length() - r * 0.2, Vec3::ONE, 0.75);
        px
    })
}

/// One loose piece of cereal, white so that it can be tinted.
pub fn cereal() -> Picture {
    Picture::bake(Vec2::ZERO, Vec2::splat(16.0), |w| { let mut p = Px::default(); hoop(&mut p, w, 11.0, 0xF4F4F4); p })
}

fn metal(px: &mut Px, w: Vec2, f: &dyn Fn(Vec2) -> f32) {
    if f(w) > 30.0 { return; }
    px.shadow(w, 6.0, f);
    px.body(w, f, rgb(0xC9D3DC), 7.0, 0.75);
}

fn plate(px: &mut Px, w: Vec2, l: Vec2, r: f32, seed: i32) {
    let rim = |w: Vec2| w.length() - r;
    px.shadow(w, 18.0, &rim);
    px.body(w, &rim, rgb(0xF5F2EA), 12.0, 0.35);
    px.fill(ring(w, r * 0.9, 3.5), [rgb(0x3D6FB6), rgb(0xE4572E), rgb(0x4C956C)][seed as usize % 3], 0.9);
    px.body(w, &|w| w.length() - r * 0.7, rgb(0xEFEBE1), 16.0, -0.22);
    match seed % 3 {
        0 => {
            for (c, s) in [(vec2(-0.24, -0.12), 0.27), (vec2(0.2, 0.2), 0.25)] {
                let (c, s) = (c * r, s * r);
                let white = move |w: Vec2| { let q = w - c; q.length() - s * (1.0 + 0.16 * (q.y.atan2(q.x) * 3.0 + c.x).sin()) };
                px.shadow(w, 5.0, &white);
                px.body(w, &white, rgb(0xFFFDF8), 9.0, 0.3);
                px.body(w, &|w| (w - c).length() - s * 0.42, rgb(0xFFB703), s * 0.42, 0.45);
                px.fill((w - c + vec2(0.15, 0.17) * s).length() - s * 0.08, Vec3::ONE, 0.8);
            }
            for k in [-1.0, 1.0] {
                let strip = move |w: Vec2| { let q = w - vec2(0.18, -0.36) * r; let y = q.y - k * r * 0.075 - (q.x * 0.07).sin() * 5.0; sd_box(vec2(q.x, y), vec2(r * 0.25, r * 0.055)) - 3.0 };
                px.shadow(w, 5.0, &strip);
                let band = ((w.y - (w.x * 0.07).sin() * 5.0) * 0.45).sin();
                px.body(w, &strip, if band > 0.2 { rgb(0xF0B9A0) } else { rgb(0xA83232) }, 5.0, 0.4);
            }
        }
        1 => {
            for i in 0..4 {
                let c = vec2(hash(i, seed) - 0.5, hash(i, seed + 1) - 0.5) * r * 0.09 - vec2(0.0, i as f32 * 4.0);
                let cake = move |w: Vec2| (w - c).length() - r * 0.48;
                px.shadow(w, 8.0, &cake);
                px.body(w, &cake, rgb(0xF0C27B), 5.0, 0.4);
                px.fill(cake(w) + 10.0, rgb(0xC07F38) * (0.92 + 0.16 * speckle(w * 0.06)), 1.0);
            }
            let syrup = |w: Vec2| { let a = w.y.atan2(w.x); w.length() - r * (0.3 + 0.09 * (a * 4.0).sin() + 0.05 * (a * 7.0 + 1.0).cos()) };
            px.body(w, &syrup, rgb(0x7A3B10), 9.0, 0.5);
            let butter = |w: Vec2| rbox(Vec2::from_angle(0.4).rotate(w), Vec2::splat(r * 0.11), 6.0);
            px.shadow(w, 7.0, &butter);
            px.body(w, &butter, rgb(0xFFE566), 7.0, 0.6);
        }
        _ => {
            let pieces = [(0.0, 0x8BC34A), (1.25, 0xE53935), (2.5, 0x8BC34A), (3.8, 0xE53935), (5.0, 0x8BC34A)];
            for (a, c) in pieces {
                let at = Vec2::from_angle(a) * r * 0.36;
                let s = move |w: Vec2| (w - at).length() - r * 0.19;
                px.shadow(w, 5.0, &s);
                px.body(w, &s, rgb(c) * 0.85, 4.0, 0.4);
                px.fill(s(w) + 6.0, rgb(c).lerp(Vec3::ONE, 0.35), 1.0);
                let q = w - at;
                for k in 0..6 { px.fill((q - Vec2::from_angle(k as f32 * 1.047) * r * 0.1).length() - 3.2, rgb(0xFFF3C4), 0.9); }
            }
            let cheese = |w: Vec2| rbox(Vec2::from_angle(-0.3).rotate(w), Vec2::splat(r * 0.15), 8.0);
            px.shadow(w, 8.0, &cheese);
            px.body(w, &cheese, rgb(0xFFCA3A), 7.0, 0.5);
            for k in 0..4 { let c = vec2(hash(k, 1) - 0.5, hash(k, 2) - 0.5) * r * 0.2; px.body(w, &|w| (w - c).length() - 6.0, rgb(0xE5A91F), 5.0, -0.5); }
        }
    }
    let _ = l;
}

/// Ramps are books propped up at the far end.
pub fn ramp(r: &Ramp, i: usize) -> Picture {
    let (ang, half, height) = (r.ang, r.half, r.height);
    Picture::bake(r.pos, Vec2::splat(half.length() + 60.0), move |w| {
        let mut px = Px::default();
        let l = to_local(w, Vec2::ZERO, ang);
        let up = (l.x / half.x * 0.5 + 0.5).clamp(0.0, 1.0);
        let b = |w: Vec2| rbox(to_local(w, Vec2::ZERO, ang), half, 5.0);
        px.shadow(w, 6.0 + height * 0.5 * up, &b);
        let cover = [rgb(0x2E9E6B), rgb(0x3D6FB6), rgb(0xD9772B)][i % 3];
        px.body(w, &b, cover * (0.78 + 0.42 * up), 6.0, 0.5);
        // Pages peeking out at the raised end.
        px.fill(sd_box(l - vec2(half.x - 5.0, 0.0), vec2(5.0, half.y - 6.0)), rgb(0xFBF6E3), 1.0);
        for k in 0..3 {
            let x = l.x - (-half.x * 0.52 + k as f32 * half.x * 0.5) + l.y.abs() * 0.5;
            let d = (x.abs() - half.x * 0.1).max(l.y.abs() - half.y * 0.62);
            px.fill(d.max(b(w) + 6.0), rgb(0xFFE14D), 0.95);
        }
        px
    })
}

/// The bridge is a wooden ruler.
pub fn ruler(shape: &Shape) -> Option<Picture> {
    let Shape::Box { c, half, ang } = *shape else { return None };
    Some(Picture::bake(c, Vec2::splat(half.x + 40.0), move |w| {
        let mut px = Px::default();
        let b = |w: Vec2| rbox(to_local(w, Vec2::ZERO, ang), half, 4.0);
        let l = to_local(w, Vec2::ZERO, ang);
        px.shadow(w, 14.0, &b);
        let grain = 0.9 + 0.14 * noise(vec2(l.x * 0.012, l.y * 0.35) + 100.0, 4096, 4096);
        px.body(w, &b, rgb(0xF0C05A) * grain, 5.0, 0.5);
        if b(w) < -3.0 {
            let k = (l.x / 10.0).round();
            let long = if k as i32 % 10 == 0 { 34.0 } else if k as i32 % 5 == 0 { 25.0 } else { 15.0 };
            px.fill(((l.x - k * 10.0).abs() - 0.9).max(l.y + half.y - long), rgb(0x4A3520), 0.85);
        }
        px
    }))
}

pub fn puddle(g: &Puddle) -> Picture {
    let mid = g.blobs[0].0;
    let reach = g.blobs.iter().map(|b| b.0.distance(mid) + b.1).fold(0.0, f32::max) + 30.0;
    let (g, (c, gloss)) = (g.clone(), match g.kind {
        Goo::Milk => (rgb(0xFBFBF7), 0.35),
        Goo::Jam => (rgb(0xB0122F), 0.75),
        Goo::Honey => (rgb(0xF0A010), 0.75),
        Goo::Coffee => (rgb(0x5A3320), 0.6),
        Goo::Ink => (rgb(0x17245C), 0.7),
        Goo::Glue => (rgb(0xE9EEF0), 0.65),
        Goo::Water => (rgb(0x63BFE6), 0.7),
        Goo::Foam => (rgb(0xF4FBFF), 0.5),
        Goo::Toothpaste => (rgb(0x5FD3BC), 0.7),
        Goo::Oil => (rgb(0x191A20), 0.85),
        Goo::Grease => (rgb(0xC99A3B), 0.6),
        Goo::Paint => (rgb(0x2F9BE6), 0.7),
        Goo::Mud => (rgb(0x6B4A2E), 0.45),
        Goo::Cola => (rgb(0x3B1F14), 0.7),
        Goo::Slime => (rgb(0x7BD23A), 0.7),
    });
    Picture::bake(mid, Vec2::splat(reach), move |w| {
        let mut px = Px::default();
        let f = |w: Vec2| g.sdf(w + mid);
        px.shadow(w, 3.0, &f);
        px.body(w, &f, c, 13.0, gloss);
        let d = f(w);
        if !matches!(g.kind, Goo::Milk | Goo::Glue | Goo::Water | Goo::Foam | Goo::Toothpaste | Goo::Oil | Goo::Paint) {
            px.fill(d + 10.0, c * (0.85 + 0.3 * speckle(w * 0.07 + 30.0)), 0.8);
            if g.kind == Goo::Jam {
                // Seeds.
                let cell = (w / 15.0).floor();
                let (a, b) = (cell.x as i32, cell.y as i32);
                let q = w - (cell + 0.3 + 0.4 * vec2(hash(a, b), hash(b, a + 7))) * 15.0;
                if hash(a + 3, b) > 0.45 && d < -12.0 { px.fill(vec2(q.x, q.y * 0.6).length() - 1.7, rgb(0xF3C878), 0.8); }
            }
        }
        if g.kind == Goo::Foam {
            // A heap of bubbles.
            let cell = (w / 19.0).floor();
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (-1, 0), (0, -1)] {
                let (i, j) = (cell.x as i32 + dx, cell.y as i32 + dy);
                let mid = (vec2(i as f32, j as f32) + vec2(hash(i, j), hash(j + 7, i))) * 19.0;
                let size = 5.0 + 8.0 * hash(i + 3, j + 5);
                if f(mid) < -size {
                    px.fill(((w - mid).length() - size).abs() - 0.9, rgb(0x8CC4E0), 0.8);
                    px.fill((w - mid + size * 0.35).length() - size * 0.2, Vec3::ONE, 0.9);
                }
            }
        }
        if g.kind == Goo::Toothpaste {
            px.fill(((w.x + w.y * 0.6) * 0.11 + (w.y * 0.05).sin() * 1.5).sin().abs() * 9.0 - 3.0, Vec3::ONE, 0.75 * b01(d + 9.0));
        }
        if g.kind == Goo::Oil {
            // Rainbow film.
            let t = (w.length() * 0.05 + 2.5 * speckle(w * 0.018 + 40.0)) * 1.4;
            let rainbow = vec3((t).sin(), (t + 2.1).sin(), (t + 4.2).sin()) * 0.5 + 0.5;
            px.fill(d + 12.0, rainbow * 0.75, 0.22);
        }
        // Reflection of the window.
        let shine = (f(w + vec2(9.0, 12.0)) + 15.0).abs() - 2.5;
        if d < -8.0 && w.x + w.y < 0.0 { px.fill(shine, Vec3::ONE, 0.55); }
        px
    })
}

pub fn orange(r: f32) -> Picture {
    Picture::bake(Vec2::ZERO, Vec2::splat(r + 50.0), move |w| {
        let mut px = Px::default();
        let b = |w: Vec2| w.length() - r;
        px.shadow(w, 24.0, &b);
        px.body(w, &b, rgb(0xFB8B24) * (0.93 + 0.1 * speckle(w * 0.35 + 40.0)), r * 0.95, 0.45);
        px.fill((w + vec2(0.36, 0.42) * r).length() - r * 0.16, Vec3::ONE, 0.4);
        px
    })
}

/// Wooden boards, 1024 by 1024, repeating in both directions.
pub fn wood(base: u32, dark: u32, seed: i32) -> Picture {
    const N: usize = 1024;
    let mut bytes = Vec::with_capacity(N * N * 4);
    for y in 0..N {
        for x in 0..N {
            let board = (y * 4 / N) as i32;
            let shift = hash(board, seed) * 1024.0;
            let (u, v) = (x as f32 + shift, y as f32);
            let wave = noise(vec2(u / 256.0, v / 64.0 + board as f32 * 5.0), 4, 4096);
            let grain = noise(vec2(u / 128.0, v / 3.0 + wave * 9.0), 8, 4096) * 0.5 + noise(vec2(u / 32.0, v / 1.5), 32, 4096) * 0.25 + wave * 0.4;
            let mut c = rgb(base).lerp(rgb(dark), (grain * 0.62).clamp(0.0, 1.0)) * (0.95 + 0.1 * hash(board, seed + 8));
            let seam = (v % 256.0).min(256.0 - v % 256.0).min({ let e = u % 1024.0; e.min(1024.0 - e) });
            c *= 0.62 + 0.38 * smooth(0.0, 3.0, seam);
            bytes.extend([(c.x * 255.0) as u8, (c.y * 255.0) as u8, (c.z * 255.0) as u8, 255]);
        }
    }
    Picture::new(N, N, bytes)
}
