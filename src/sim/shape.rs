use macroquad::math::{vec2, Vec2};

/// Solid outlines described by signed distance: negative inside, positive outside.
#[derive(Clone, Copy, Debug)]
pub enum Shape {
    Circle { c: Vec2, r: f32 },
    Capsule { a: Vec2, b: Vec2, r: f32 },
    /// `half.x` runs along `ang`.
    Box { c: Vec2, half: Vec2, ang: f32 },
}

pub fn to_local(p: Vec2, c: Vec2, ang: f32) -> Vec2 {
    Vec2::from_angle(-ang).rotate(p - c)
}

pub fn sd_capsule(p: Vec2, a: Vec2, b: Vec2, r: f32) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
    p.distance(a + ab * t) - r
}

pub fn sd_box(p: Vec2, half: Vec2) -> f32 {
    let q = p.abs() - half;
    q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0)
}

impl Shape {
    pub fn sdf(&self, p: Vec2) -> f32 {
        match *self {
            Shape::Circle { c, r } => p.distance(c) - r,
            Shape::Capsule { a, b, r } => sd_capsule(p, a, b, r),
            Shape::Box { c, half, ang } => sd_box(to_local(p, c, ang), half),
        }
    }

    /// Direction that leads out of the shape fastest.
    pub fn normal(&self, p: Vec2) -> Vec2 {
        let e = 0.5;
        vec2(
            self.sdf(p + vec2(e, 0.0)) - self.sdf(p - vec2(e, 0.0)),
            self.sdf(p + vec2(0.0, e)) - self.sdf(p - vec2(0.0, e)),
        )
        .try_normalize()
        .unwrap_or(Vec2::X)
    }
}
