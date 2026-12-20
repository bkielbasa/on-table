use super::shape::{to_local, Shape};
use macroquad::math::{vec2, Vec2};

/// Distance between neighbouring centreline samples.
pub const STEP: f32 = 20.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Plate, Bowl, Mug, Glass, CerealBox, MilkCarton, Fork, Knife, Spoon, Chopstick, RollingPin, Baguette,
    Sugar, Salt, Cookie, Donut, Toast, Apple, Napkin,
    Keyboard, Mouse, Book, Phone, Stapler, Tape, Cactus, Fan, Cube, Eraser, Coin, Marker, Pencil, Pen, Paper, Sticky,
    Toothbrush, Comb, Tube, Bottle, Soap, CottonPad, Towel, Sink, PaperRoll, Perfume, Cup, Candle, Jar, Mirror, Duck, Dryer,
    Wrench, Screwdriver, SprayCan, Nut, SparkPlug, PaintCan, Tyre, Battery, Toolbox, TapeMeasure, Gear, Jerrycan, Magnet, Hammer, Rag, Blueprint,
    Twig, Pebble, Acorn, Carrot, Hose, FlowerPot, WateringCan, Gnome, Trowel, Leaf, SeedPacket,
    Remote, Popcorn, Cushion, Needle, Coaster, Magazine, Newspaper, Yarn,
    Brick, Crayon, Teddy, Dice, Puzzle,
}

impl Kind {
    /// Lies flat: cars drive over it without noticing.
    pub fn is_flat(self) -> bool { matches!(self, Kind::Napkin | Kind::Paper | Kind::Sticky | Kind::Towel | Kind::Rag | Kind::Blueprint | Kind::Leaf | Kind::SeedPacket | Kind::Coaster | Kind::Magazine | Kind::Puzzle) }
}

/// Which room a map is in, for its looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Theme { Kitchen, Desk, Bathroom, Garage, Garden, Lounge, Playroom }

/// Anything lying on the table. `half.x` runs along `ang`; round things use `half.x` as the radius.
#[derive(Clone, Copy, Debug)]
pub struct Prop {
    pub kind: Kind,
    pub pos: Vec2,
    pub ang: f32,
    pub half: Vec2,
}

#[derive(Clone, Copy, Debug)]
pub struct Solid {
    pub shape: Shape,
    pub height: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Ramp {
    pub pos: Vec2,
    pub ang: f32,
    pub half: Vec2,
    pub height: f32,
}

impl Ramp {
    pub fn shape(&self) -> Shape {
        Shape::Box { c: self.pos, half: self.half, ang: self.ang }
    }
    /// Surface height below `p`, clamped to the ends of the ramp.
    pub fn height_at(&self, p: Vec2) -> f32 {
        let l = to_local(p, self.pos, self.ang);
        self.height * ((l.x + self.half.x) / (2.0 * self.half.x)).clamp(0.0, 1.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goo { Milk, Jam, Honey, Coffee, Ink, Glue, Water, Foam, Toothpaste, Oil, Grease, Paint, Mud, Cola, Slime }

impl Goo {
    /// Thin spills are slippery, thick ones slow a car down.
    pub fn is_slippery(self) -> bool { matches!(self, Goo::Milk | Goo::Coffee | Goo::Ink | Goo::Water | Goo::Foam | Goo::Oil) }
}

/// A stretch of road where a fan blows along `ang`.
#[derive(Clone, Copy, Debug)]
pub struct Wind { pub pos: Vec2, pub ang: f32, pub half: Vec2, pub force: f32 }

impl Wind {
    pub fn covers(&self, p: Vec2) -> bool {
        let l = to_local(p, self.pos, self.ang).abs();
        l.x < self.half.x && l.y < self.half.y
    }
}

/// Pulls cars in from up to `reach` away, but never harder than an engine can resist.
#[derive(Clone, Copy, Debug)]
pub struct Magnet { pub pos: Vec2, pub reach: f32, pub force: f32 }

impl Magnet {
    pub fn pull(&self, p: Vec2) -> Vec2 {
        let d = self.pos - p;
        d.normalize_or_zero() * self.force * ((1.0 - d.length() / self.reach) * 2.5).clamp(0.0, 1.0)
    }
}

/// Ramps of this height lead over a gap; lower ones only over scenery.
pub const GAP_RAMP_HEIGHT: f32 = 60.0;

/// A spill: several circles melted together.
#[derive(Clone, Debug)]
pub struct Puddle {
    pub kind: Goo,
    pub blobs: Vec<(Vec2, f32)>,
}

impl Puddle {
    pub fn sdf(&self, p: Vec2) -> f32 {
        let k = 40.0;
        self.blobs.iter().fold(1e6, |d: f32, &(c, r)| {
            let e = p.distance(c) - r;
            let h = (k - (d - e).abs()).max(0.0) / k;
            d.min(e) - h * h * k * 0.25
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Boost { pub pos: Vec2, pub ang: f32 }
pub const BOOST_HALF: Vec2 = vec2(45.0, 45.0);

/// A sponge that throws cars into the air.
#[derive(Clone, Copy, Debug)]
pub struct Spring { pub pos: Vec2, pub ang: f32, pub half: Vec2 }

impl Spring {
    pub fn shape(&self) -> Shape { Shape::Box { c: self.pos, half: self.half, ang: self.ang } }
}

/// A piece of fruit rolling back and forth between two points.
#[derive(Clone, Copy, Debug)]
pub struct Roller { pub a: Vec2, pub b: Vec2, pub r: f32, pub period: f32 }

impl Roller {
    pub fn pos(&self, t: f32) -> Vec2 {
        let s = 0.5 - 0.5 * (t / self.period * std::f32::consts::TAU).cos();
        self.a.lerp(self.b, s)
    }
}

pub struct Track {
    pub theme: Theme,
    /// Table tops as (min, max) corners.
    pub tables: Vec<(Vec2, Vec2)>,
    /// Flat bridges between tables.
    pub decks: Vec<Shape>,
    pub center: Vec<Vec2>,
    pub dirs: Vec<Vec2>,
    pub half_width: f32,
    pub props: Vec<Prop>,
    pub solids: Vec<Solid>,
    /// Cutlery that can be hopped over.
    pub lows: Vec<Shape>,
    pub ramps: Vec<Ramp>,
    pub puddles: Vec<Puddle>,
    pub boosts: Vec<Boost>,
    pub rollers: Vec<Roller>,
    pub winds: Vec<Wind>,
    pub magnets: Vec<Magnet>,
    pub springs: Vec<Spring>,
    /// Racing line for computer drivers, with a target speed per sample.
    pub line: Vec<Vec2>,
    pub line_speed: Vec<f32>,
    /// Places where drivers must hold the line: ramps and bridges.
    pub strict: Vec<bool>,
    respawn: Vec<usize>,
    /// Boxes with bonuses, in rows across the road.
    pub crates: Vec<Vec2>,
}

/// What a map file provides. Distances along the track are given in control-point units:
/// 3.5 is halfway between control points 3 and 4.
pub struct Builder {
    pub theme: Theme,
    pub points: Vec<Vec2>,
    pub start: f32,
    pub half_width: f32,
    pub tables: Vec<(Vec2, Vec2)>,
    pub decks: Vec<Shape>,
    pub props: Vec<Prop>,
    pub ramps: Vec<Ramp>,
    pub puddles: Vec<Puddle>,
    pub boosts: Vec<Boost>,
    pub rollers: Vec<Roller>,
    pub winds: Vec<Wind>,
    pub magnets: Vec<Magnet>,
    pub springs: Vec<Spring>,
}

impl Builder {
    pub fn new(theme: Theme, half_width: f32, start: f32, points: &[(f32, f32)]) -> Self {
        Builder {
            theme, half_width, start,
            points: points.iter().map(|&(x, y)| vec2(x, y)).collect(),
            tables: vec![], decks: vec![], props: vec![], ramps: vec![], puddles: vec![], boosts: vec![], rollers: vec![], winds: vec![], magnets: vec![], springs: vec![],
        }
    }

    fn spline(&self, u: f32) -> Vec2 {
        let n = self.points.len() as i32;
        let i = u.floor() as i32;
        let t = u - u.floor();
        let p = |k: i32| self.points[(i + k).rem_euclid(n) as usize];
        let (a, b, c, d) = (p(-1), p(0), p(1), p(2));
        0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t)
    }

    /// Position and direction at `u`, moved `side` units to the right of the centreline.
    pub fn at(&self, u: f32, side: f32) -> (Vec2, f32) {
        let dir = (self.spline(u + 0.01) - self.spline(u - 0.01)).normalize();
        (self.spline(u) + dir.perp() * side, dir.to_angle())
    }

    pub fn prop(&mut self, kind: Kind, x: f32, y: f32, ang: f32, hx: f32, hy: f32) {
        self.props.push(Prop { kind, pos: vec2(x, y), ang, half: vec2(hx, hy) });
    }

    /// Puts a prop on the track; `ang` is relative to the driving direction.
    pub fn on_track(&mut self, kind: Kind, u: f32, side: f32, ang: f32, hx: f32, hy: f32) {
        let (pos, dir) = self.at(u, side);
        self.props.push(Prop { kind, pos, ang: dir + ang, half: vec2(hx, hy) });
    }

    pub fn ramp(&mut self, u: f32, side: f32, half: Vec2, height: f32) {
        let (pos, ang) = self.at(u, side);
        self.ramps.push(Ramp { pos, ang, half, height });
    }

    pub fn boost(&mut self, u: f32, side: f32) {
        let (pos, ang) = self.at(u, side);
        self.boosts.push(Boost { pos, ang });
    }

    pub fn sponge(&mut self, u: f32) { self.spring(u, Kind::Tube); }

    /// Something springy across the whole road with a long thing right behind it: the only way on is up.
    pub fn spring(&mut self, u: f32, kind: Kind) {
        let (pos, ang) = self.at(u, 0.0);
        self.springs.push(Spring { pos, ang, half: vec2(30.0, self.half_width) });
        let tube = pos + Vec2::from_angle(ang) * 88.0;
        self.props.push(Prop { kind, pos: tube, ang: ang + std::f32::consts::FRAC_PI_2, half: vec2(self.half_width + 20.0, 20.0) });
    }

    /// A fan at `(x, y)` blowing along `ang` over the next `reach` units, `half_width` to each side.
    pub fn fan(&mut self, kind: Kind, x: f32, y: f32, ang: f32, reach: f32, half_width: f32, force: f32) {
        self.prop(kind, x, y, ang, 105.0, 105.0);
        let pos = vec2(x, y) + Vec2::from_angle(ang) * (105.0 + reach / 2.0);
        self.winds.push(Wind { pos, ang, half: vec2(reach / 2.0, half_width), force });
    }

    pub fn magnet(&mut self, x: f32, y: f32, ang: f32) {
        self.prop(Kind::Magnet, x, y, ang, 85.0, 85.0);
        self.magnets.push(Magnet { pos: vec2(x, y), reach: 600.0, force: 450.0 });
    }

    pub fn puddle(&mut self, kind: Goo, u: f32, side: f32, r: f32) {
        let (c, ang) = self.at(u, side);
        let d = Vec2::from_angle(ang);
        let blobs = vec![
            (c, r), (c + d * r * 1.0 + d.perp() * r * 0.2, r * 0.65), (c - d * r * 0.95 - d.perp() * r * 0.3, r * 0.6),
            (c + d.perp() * r * 0.8 + d * r * 0.4, r * 0.45), (c - d * r * 1.7, r * 0.22), (c + d * r * 1.55 - d.perp() * r * 0.5, r * 0.2),
        ];
        self.puddles.push(Puddle { kind, blobs });
    }

    pub fn build(self) -> Track {
        // Evenly spaced centreline, starting at the start line.
        let n = self.points.len() as f32;
        let fine: Vec<Vec2> = (0..=(n as usize * 200)).map(|k| self.spline(self.start + k as f32 / 200.0)).collect();
        let total: f32 = fine.windows(2).map(|w| w[0].distance(w[1])).sum();
        let count = (total / STEP).round() as usize;
        let spacing = total / count as f32;
        let (mut center, mut walked) = (vec![], 0.0);
        for w in fine.windows(2) {
            while center.len() < count && walked >= center.len() as f32 * spacing {
                center.push(w[0]);
            }
            walked += w[0].distance(w[1]);
        }
        while center.len() < count { center.push(fine[0]); }
        let dirs = (0..count)
            .map(|i| (center[(i + 1) % count] - center[(i + count - 1) % count]).normalize())
            .collect();

        let (mut solids, mut lows) = (vec![], vec![]);
        for p in &self.props {
            let axis = Vec2::from_angle(p.ang);
            let circle = Shape::Circle { c: p.pos, r: p.half.x };
            let boxy = Shape::Box { c: p.pos, half: p.half, ang: p.ang };
            let long = Shape::Capsule { a: p.pos - axis * (p.half.x - p.half.y), b: p.pos + axis * (p.half.x - p.half.y), r: p.half.y };
            match p.kind {
                Kind::Napkin | Kind::Paper | Kind::Sticky | Kind::Towel | Kind::Rag | Kind::Blueprint | Kind::Leaf | Kind::SeedPacket | Kind::Coaster | Kind::Magazine | Kind::Puzzle => {}
                Kind::Fork | Kind::Knife | Kind::Spoon | Kind::Chopstick | Kind::Pencil | Kind::Pen | Kind::Toothbrush | Kind::Comb | Kind::Wrench | Kind::Screwdriver | Kind::Twig | Kind::Needle => lows.push(Shape::Capsule {
                    a: p.pos - axis * p.half.x, b: p.pos + axis * p.half.x, r: 5.0,
                }),
                Kind::RollingPin | Kind::Baguette | Kind::Marker | Kind::Bottle | Kind::SprayCan | Kind::Carrot => solids.push(Solid { shape: long, height: 45.0 }),
                Kind::CerealBox | Kind::MilkCarton => solids.push(Solid { shape: boxy, height: 300.0 }),
                Kind::Hose | Kind::Newspaper | Kind::Crayon => solids.push(Solid { shape: long, height: 28.0 }),
                Kind::Remote | Kind::Dice => solids.push(Solid { shape: boxy, height: 40.0 }),
                Kind::Popcorn => solids.push(Solid { shape: circle, height: 38.0 }),
                Kind::Cushion | Kind::Brick => solids.push(Solid { shape: boxy, height: 110.0 }),
                Kind::Yarn => solids.push(Solid { shape: circle, height: 130.0 }),
                Kind::Teddy => solids.push(Solid { shape: circle, height: 300.0 }),
                Kind::Pebble | Kind::Acorn => solids.push(Solid { shape: circle, height: 38.0 }),
                Kind::FlowerPot | Kind::Gnome => solids.push(Solid { shape: circle, height: 300.0 }),
                Kind::WateringCan => solids.push(Solid { shape: boxy, height: 200.0 }),
                Kind::Trowel => solids.push(Solid { shape: long, height: 40.0 }),
                Kind::Tube => solids.push(Solid { shape: long, height: 28.0 }),
                Kind::SparkPlug => solids.push(Solid { shape: long, height: 35.0 }),
                Kind::Nut | Kind::Gear => solids.push(Solid { shape: circle, height: 35.0 }),
                Kind::PaintCan | Kind::Magnet => solids.push(Solid { shape: circle, height: 200.0 }),
                Kind::Tyre => solids.push(Solid { shape: circle, height: 130.0 }),
                Kind::Battery | Kind::Toolbox | Kind::TapeMeasure | Kind::Jerrycan => solids.push(Solid { shape: boxy, height: 200.0 }),
                Kind::Hammer => {
                    solids.push(Solid { shape: Shape::Capsule { a: p.pos - axis * p.half.x * 0.8, b: p.pos + axis * (p.half.x - 13.0), r: 13.0 }, height: 40.0 });
                    solids.push(Solid { shape: Shape::Box { c: p.pos - axis * p.half.x * 0.82, half: vec2(p.half.x * 0.18, p.half.y), ang: p.ang }, height: 60.0 });
                }
                Kind::Perfume => solids.push(Solid { shape: boxy, height: 150.0 }),
                Kind::Sink | Kind::PaperRoll | Kind::Cup | Kind::Candle | Kind::Jar | Kind::Duck | Kind::Dryer => solids.push(Solid { shape: circle, height: 300.0 }),
                Kind::Mouse => solids.push(Solid { shape: long, height: 60.0 }),
                Kind::Book | Kind::Stapler | Kind::Cube => solids.push(Solid { shape: boxy, height: 110.0 }),
                Kind::Keyboard | Kind::Phone | Kind::Eraser | Kind::Soap => solids.push(Solid { shape: boxy, height: 40.0 }),
                Kind::Tape => solids.push(Solid { shape: circle, height: 70.0 }),
                Kind::Cactus | Kind::Fan => solids.push(Solid { shape: circle, height: 300.0 }),
                Kind::Sugar | Kind::Toast => solids.push(Solid { shape: boxy, height: 40.0 }),
                Kind::Mug => {
                    solids.push(Solid { shape: circle, height: 200.0 });
                    solids.push(Solid { shape: Shape::Circle { c: p.pos + axis * p.half.x * 1.2, r: p.half.x * 0.33 }, height: 200.0 });
                }
                Kind::Cookie | Kind::Donut | Kind::Coin | Kind::CottonPad | Kind::Mirror => solids.push(Solid { shape: circle, height: 38.0 }),
                Kind::Plate | Kind::Bowl => solids.push(Solid { shape: circle, height: 90.0 }),
                Kind::Glass | Kind::Salt | Kind::Apple => solids.push(Solid { shape: circle, height: 200.0 }),
            }
        }

        let mut t = Track {
            theme: self.theme, winds: self.winds, magnets: self.magnets, springs: self.springs, tables: self.tables, decks: self.decks, center, dirs, half_width: self.half_width,
            props: self.props, solids, lows, ramps: self.ramps, puddles: self.puddles, boosts: self.boosts, rollers: self.rollers,
            line: vec![], line_speed: vec![], strict: vec![], respawn: vec![], crates: vec![],
        };
        t.find_respawns();
        t.find_line();
        t.place_crates();
        t
    }
}

impl Track {
    pub fn len(&self) -> f32 { self.center.len() as f32 * STEP }

    /// Wraps any sample number into the lap.
    pub fn wrap(&self, i: isize) -> usize { i.rem_euclid(self.center.len() as isize) as usize }

    /// Closest place on the track near sample `hint`: change in samples since `hint`, and sideways offset.
    pub fn locate(&self, p: Vec2, hint: f32) -> (f32, f32) {
        let base = hint.floor() as isize;
        let mut best = (0isize, f32::MAX);
        for k in -14..=14 {
            let d = p.distance_squared(self.center[self.wrap(base + k)]);
            if d < best.1 { best = (k, d); }
        }
        let i = self.wrap(base + best.0);
        let rel = p - self.center[i];
        let along = (rel.dot(self.dirs[i]) / STEP).clamp(-0.5, 0.5);
        (base as f32 + best.0 as f32 + along - hint, rel.dot(self.dirs[i].perp()))
    }

    pub fn on_table(&self, p: Vec2) -> bool {
        // A few units of forgiveness: the wheels may hang over the edge.
        self.edge_distance(p) > -10.0 || self.decks.iter().any(|d| d.sdf(p) < 6.0)
    }

    /// How far inside a table `p` is. Negative when outside all of them.
    pub fn edge_distance(&self, p: Vec2) -> f32 {
        self.tables.iter()
            .map(|(a, b)| (p.x - a.x).min(b.x - p.x).min(p.y - a.y).min(b.y - p.y))
            .fold(f32::MIN, f32::max)
    }

    pub fn goo_at(&self, p: Vec2) -> Option<Goo> {
        self.puddles.iter().find(|g| g.sdf(p) < 0.0).map(|g| g.kind)
    }

    pub fn respawn_index(&self, i: usize) -> usize { self.respawn[i] }

    fn find_respawns(&mut self) {
        let n = self.center.len();
        let ok: Vec<bool> = (0..n).map(|i| {
            let p = self.center[i];
            self.edge_distance(p) > 90.0
                && self.solids.iter().all(|s| s.shape.sdf(p) > 45.0)
                && self.lows.iter().all(|s| s.sdf(p) > 60.0)
                && self.rollers.iter().all(|r| Shape::Capsule { a: r.a, b: r.b, r: r.r }.sdf(p) > 60.0)
                && self.springs.iter().all(|s| (0..15).all(|k| s.shape().sdf(self.center[(i + k) % n]) > 20.0))
                // Leave a run-up before every ramp.
                && self.ramps.iter().all(|r| (0..35).all(|k| r.shape().sdf(self.center[(i + k) % n]) > 20.0))
        }).collect();
        assert!(ok.iter().any(|&b| b), "track has nowhere safe to respawn");
        self.respawn = (0..n).map(|i| (0..n).map(|k| (i + n - k) % n).find(|&j| ok[j]).unwrap()).collect();
    }

    /// Rows of boxes at even distances, moved along to where the road is clear.
    fn place_crates(&mut self) {
        const ROWS: usize = 6;
        const SIDES: [f32; 3] = [-80.0, 0.0, 80.0];
        let n = self.center.len();
        let clear = |i: usize| {
            let near = |k: isize| self.wrap(i as isize + k);
            (-8..=8).all(|k| !self.strict[near(k)])
                && self.dirs[near(-6)].angle_between(self.dirs[near(6)]).abs() < 0.45
                // Not where the road crosses itself or comes back close by.
                && (0..n).all(|j| { let apart = (j + n - i) % n; apart < 30 || apart > n - 30 || self.center[j].distance(self.center[i]) > self.half_width * 2.0 })
                && SIDES.iter().all(|&side| {
                    let p = self.center[i] + self.dirs[i].perp() * side;
                    self.edge_distance(p) > 70.0
                        && self.solids.iter().all(|s| s.shape.sdf(p) > 60.0)
                        && self.lows.iter().all(|s| s.sdf(p) > 90.0)
                        && self.puddles.iter().all(|g| g.sdf(p) > 40.0)
                        && self.boosts.iter().all(|b| b.pos.distance(p) > 130.0)
                        && self.ramps.iter().all(|r| r.shape().sdf(p) > 160.0)
                        && self.springs.iter().all(|s| s.shape().sdf(p) > 200.0)
                        && self.rollers.iter().all(|r| Shape::Capsule { a: r.a, b: r.b, r: r.r }.sdf(p) > 90.0)
                        && self.winds.iter().all(|w| !w.covers(p))
                })
        };
        let mut crates = vec![];
        for row in 0..ROWS {
            let from = n * row / ROWS + n / (ROWS * 2);
            let reach = n / (ROWS * 2) - 10;
            let Some(i) = (0..reach).flat_map(|k| [from + k, from + n - k]).map(|i| i % n).find(|&i| clear(i)) else { continue };
            crates.extend(SIDES.iter().map(|&side| self.center[i] + self.dirs[i].perp() * side));
        }
        self.crates = crates;
    }

    fn find_line(&mut self) {
        let n = self.center.len();
        let limit = self.half_width - 42.0;
        let mut strict = vec![false; n];
        let mut pinned: Vec<Option<f32>> = vec![None; n];
        let mut pin = |shape: Shape, pos: Vec2, before: isize, after: isize, t: &Track| {
            for i in 0..n {
                if shape.sdf(t.center[i]) < 0.0 || (shape.sdf(t.center[i]) < t.half_width && t.center[i].distance(pos) < 60.0) {
                    let side = (pos - t.center[i]).dot(t.dirs[i].perp());
                    for k in -before..=after {
                        let j = t.wrap(i as isize + k);
                        strict[j] = true;
                        pinned[j] = Some(side);
                    }
                }
            }
        };
        for r in &self.ramps { pin(r.shape(), r.pos, 9, 12, self); }
        for s in &self.springs { pin(s.shape(), s.pos, 5, 8, self); }
        for d in &self.decks {
            if let Shape::Box { c, .. } = *d { pin(*d, c, 7, 3, self); }
        }

        // Pull the line tight like a rubber band, pushing it off obstacles as it moves.
        let mut off = vec![0.0f32; n];
        let place = |off: &[f32], i: usize| self.center[i] + self.dirs[i].perp() * off[i];
        // Only things near the road can matter.
        let reach = self.half_width + 60.0;
        let solids: Vec<Vec<&Solid>> = self.center.iter().map(|&c| self.solids.iter().filter(|s| s.shape.sdf(c) < reach).collect()).collect();
        let spills: Vec<Vec<&Puddle>> = self.center.iter().map(|&c| self.puddles.iter().filter(|g| g.sdf(c) < reach).collect()).collect();
        for _ in 0..500 {
            for i in 0..n {
                if let Some(side) = pinned[i] { off[i] = side; continue; }
                let mid = (place(&off, (i + 5) % n) + place(&off, (i + n - 5) % n)) * 0.5;
                let right = self.dirs[i].perp();
                off[i] += ((mid - self.center[i]).dot(right) - off[i]) * 0.5;
                for _ in 0..3 {
                    let p = place(&off, i);
                    let near = |d: f32, gap: f32, nrm: Vec2| (d < gap).then(|| (gap - d) * nrm.dot(right));
                    for s in &solids[i] {
                        if let Some(m) = near(s.shape.sdf(p), 46.0, s.shape.normal(p)) { off[i] += m; }
                    }
                    for g in &spills[i] {
                        let d = g.sdf(p);
                        if d < 15.0 {
                            let away = g.sdf(p + right) - d;
                            off[i] += (15.0 - d).min(30.0) * if away >= 0.0 { 1.0 } else { -1.0 } * 0.5;
                        }
                    }
                }
                off[i] = off[i].clamp(-limit, limit);
            }
        }
        let line: Vec<Vec2> = (0..n).map(|i| place(&off, i)).collect();

        // Corner speed from curvature, then brake early enough for each corner.
        let mut speed: Vec<f32> = (0..n).map(|i| {
            let (a, b, c) = (line[(i + n - 6) % n], line[i], line[(i + 6) % n]);
            let turn = (b - a).angle_between(c - b).abs();
            let curve = turn / (0.5 * (a.distance(b) + b.distance(c))).max(1.0);
            (2.25 / curve.max(1e-4)).clamp(230.0, 2000.0)
        }).collect();
        for i in 0..n { if pinned[i].is_some() { speed[i] = speed[i].max(600.0); } }
        for _ in 0..2 {
            for i in (0..n).rev() {
                let next = speed[(i + 1) % n];
                speed[i] = speed[i].min((next * next + 2.0 * 480.0 * STEP).sqrt());
            }
        }
        self.line = line;
        self.line_speed = speed;
        self.strict = strict;
    }
}
