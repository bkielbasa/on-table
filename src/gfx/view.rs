//! Draws the table, the scenery and the cars.
use crate::lang::tr;
use super::{effects::Effects, hud, paint::*, props};
use macroquad::prelude::*;
use on_table::ghost::Frame;
use on_table::sim::{track::{Kind, Theme, Wind, STEP}, Race, Track};

/// What a car is called when nobody has given it a better name.
pub fn car_name(paint: usize) -> &'static str {
    tr(["KETCHUP", "BLUEBERRY", "PICKLE", "MUSTARD", "PEPPER", "CHILI", "WASABI", "PLUM"], ["KECZUP", "JAGODA", "OGÓREK", "MUSZTARDA", "PIEPRZ", "CHILI", "WASABI", "ŚLIWKA"])[paint]
}

/// Printing on a package, in English and Polish.
struct Label { pos: Vec2, ang: f32, text: (&'static str, &'static str), size: u16, width: f32, color: u32 }

pub const CAR_COLORS: [u32; 8] = [0xE8453C, 0x2F9BE6, 0x5CC15A, 0xFFC93C, 0x5A6270, 0xFF7A1A, 0x2EC4B6, 0x9B5DE5];

/// How one player sees the race.
pub struct Look {
    /// Which of the two cameras follows the car.
    pub pane: usize,
    /// Left edge and width of the picture, as shares of the window.
    pub span: (f32, f32),
    /// Left and right swapped.
    pub mirror: bool,
    /// The recorded lap to show, and its car.
    pub ghost: Option<(Frame, usize)>,
}

pub struct View {
    pub cars: Vec<Texture2D>,
    pub font: Font,
    wood: [Texture2D; 4],
    sprites: Vec<Sprite>,
    labels: Vec<Label>,
    orange: Vec<Sprite>,
    cereal: Sprite,
    road: Vec<(Rect, Mesh)>,
    /// Position and height of the camera of each player.
    cams: [(Vec2, f32); 2],
}

/// What every map shares: cars and lettering.
pub struct Art { cars: Vec<Texture2D>, font: Font }

impl Art {
    /// Let a frame pass before drawing text.
    pub fn new() -> Art {
        let load = |b: &[u8]| { let t = Texture2D::from_file_with_format(b, Some(ImageFormat::Png)); t.set_filter(FilterMode::Linear); t };
        let cars = [
            &include_bytes!("../../assets/cars/red.png")[..], include_bytes!("../../assets/cars/blue.png"), include_bytes!("../../assets/cars/green.png"),
            include_bytes!("../../assets/cars/yellow.png"), include_bytes!("../../assets/cars/black.png"),
        ].map(load);
        let cars = cars.into_iter().chain((on_table::sim::car::PLAIN..on_table::sim::car::PAINTS).map(|p| props::car(p).texture())).collect();
        let mut font = load_ttf_font_from_bytes(include_bytes!("../../assets/PaytoneOne-Regular.ttf")).expect("built-in font");
        hud::prepare(&mut font, &[hud::TAG_SIZE, SMALL, LARGE]);
        Art { cars, font }
    }
    pub fn font(&self) -> &Font { &self.font }
}

/// Sizes of the printing on packages.
const SMALL: u16 = 46;
const LARGE: u16 = 92;

/// Paints everything a map needs. Slow, but can be done on another thread.
pub fn paint_map(t: &Track) -> Vec<Picture> {
    let mut jobs: Vec<Job> = vec![];
    let woods: &[(u32, u32)] = match t.theme {
        Theme::Kitchen => &[(0xDDA25E, 0x9A6231), (0x8C5A3C, 0x55311F), (0x86A9AE, 0x55797F), (0xC98F63, 0x8A5236)],
        Theme::Desk => &[(0x6B5347, 0x402E27), (0x8FA27A, 0x62744F), (0xB35C45, 0x7C3728), (0x86A9AE, 0x55797F)],
        Theme::Bathroom | Theme::Garage | Theme::Garden | Theme::Lounge | Theme::Playroom => &[],
    };
    for (i, &(base, dark)) in woods.iter().enumerate() { jobs.push(Box::new(move || props::wood(base, dark, i as i32 + 1))); }
    if t.theme == Theme::Bathroom {
        jobs.push(Box::new(|| props::marble_top(0xE4E1DC, 0x8E959E)));
        jobs.push(Box::new(|| props::tiles(0xC3D2DC, 0xA9BBC7, 2, 3)));
        jobs.push(Box::new(|| props::tiles(0xE8C7A8, 0xC09A7B, 8, 5)));
        jobs.push(Box::new(|| props::wood(0xD9BE8C, 0xAB8A58, 6)));
    }
    if t.theme == Theme::Garage {
        jobs.push(Box::new(|| props::wood(0xB98A56, 0x6F4C2C, 7)));
        jobs.push(Box::new(|| props::tread_plate(0x7C8995)));
        jobs.push(Box::new(|| props::painted_metal(0xA8392F)));
        jobs.push(Box::new(|| props::cutting_mat(0x2F6B57, 0xD8EBD0)));
    }
    if t.theme == Theme::Garden {
        jobs.push(Box::new(|| props::tiles(0xB9B2A4, 0x8E887C, 4, 9)));
        jobs.push(Box::new(|| props::wood(0xA9825A, 0x6B4E34, 8)));
        jobs.push(Box::new(|| props::gingham(0xC65B4B)));
        jobs.push(Box::new(|| props::wood(0x6E9A6A, 0x456B45, 9)));
    }
    if t.theme == Theme::Lounge {
        jobs.push(Box::new(|| props::rug(0x8C3F4E, 0xE8C99B)));
        jobs.push(Box::new(|| props::wood(0x7A5236, 0x4A2F1E, 10)));
        jobs.push(Box::new(|| props::wood(0xC9A56E, 0x8F6B3C, 11)));
        jobs.push(Box::new(|| props::marble_top(0xD9D4CC, 0x8E959E)));
    }
    if t.theme == Theme::Playroom {
        for base in [0xC8504F, 0x7659B5, 0xD9A63A, 0x4E9A5A] { jobs.push(Box::new(move || props::foam(base))); }
    }
    jobs.push(Box::new(match t.theme { Theme::Kitchen => props::cereal, Theme::Desk => props::pin, Theme::Bathroom => props::pearl, Theme::Garage => props::nut, Theme::Garden => props::flower, Theme::Lounge => props::kernel, Theme::Playroom => props::bead }));
    for r in &t.rollers { jobs.push(Box::new(|| match t.theme { Theme::Kitchen => props::orange(r.r), Theme::Desk => props::marble(r.r), Theme::Bathroom => props::duck(r.r), Theme::Garage => props::saw(r.r), Theme::Garden => props::ladybug(r.r), Theme::Lounge => props::yarn(r.r), Theme::Playroom => props::ball(r.r) })); }
    for d in &t.decks { jobs.push(Box::new(|| props::ruler(d).expect("bridges are boxes"))); }
    for p in t.props.iter().filter(|p| p.kind.is_flat()) { jobs.push(Box::new(|| props::prop(p))); }
    for s in &t.springs { jobs.push(Box::new(|| match t.theme { Theme::Garden => props::mushrooms(s), Theme::Lounge => props::cushion(s), _ => props::sponge(s) })); }
    for g in &t.puddles { jobs.push(Box::new(|| props::puddle(g))); }
    for p in t.props.iter().filter(|p| !p.kind.is_flat()) { jobs.push(Box::new(|| props::prop(p))); }
    for (i, r) in t.ramps.iter().enumerate() { jobs.push(Box::new(move || props::ramp(r, i))); }
    paint_all(&jobs)
}

impl View {
    /// `pictures` come from `paint_map` for the same track.
    pub fn new(t: &Track, pictures: &[Picture], art: &Art) -> View {
        let scenery = 5 + t.rollers.len();
        let sprites = pictures[scenery..].iter().map(Picture::sprite).collect();
        let mut books = [("REVERSE PARKING FOR BEGINNERS", "PARKOWANIE TYŁEM DLA OPORNYCH"), ("ATLAS OF GARAGES", "WIELKI ATLAS GARAŻY"), ("WAR AND PEACE AND TYRES", "WOJNA, POKÓJ I OPONY"), ("TAXES VOL. 9", "PODATKI, TOM 9")].into_iter().cycle();
        let mut notes = [("BUY MILK!", "KUPIĆ MLEKO!"), ("DEADLINE: YESTERDAY", "TERMIN: WCZORAJ"), ("DO NOT RACE HERE", "ZAKAZ WYŚCIGÓW"), ("PASSWORD: 1234", "HASŁO: 1234")].into_iter().cycle();
        let mut labels = vec![];
        for p in &t.props {
            let at = |x: f32, y: f32| p.pos + Vec2::from_angle(p.ang).rotate(vec2(x, y) * p.half);
            match p.kind {
                Kind::CerealBox => {
                    let w = p.half.x * 0.98;
                    let mut add = |y: f32, text, size, color| labels.push(Label { pos: at(0.42, y), ang: p.ang, text, size, width: w, color });
                    add(-0.18, ("CRUNCHY", "CHRUPIĄCE"), LARGE, 0xFFFFFF);
                    add(0.28, ("HOOPS", "KÓŁKA"), LARGE, 0xFFD23F);
                    add(0.68, ("NOW 4% FASTER", "TERAZ O 4% SZYBSZE"), SMALL, 0xFFFFFF);
                }
                Kind::MilkCarton => labels.push(Label { pos: at(0.36, 0.1), ang: p.ang, text: ("MILK", "MLEKO"), size: SMALL, width: 125.0, color: 0xFFFFFF }),
                Kind::Book => labels.push(Label { pos: at(0.08, 0.0), ang: p.ang, text: books.next().unwrap(), size: SMALL, width: p.half.x * 1.4, color: 0xF6E3B0 }),
                Kind::Sticky => labels.push(Label { pos: at(0.0, 0.0), ang: p.ang, text: notes.next().unwrap(), size: SMALL, width: p.half.x * 1.75, color: 0x4A3B1E }),
                Kind::Jar => labels.push(Label { pos: at(0.0, 0.0), ang: p.ang, text: ("CREAM", "KREM"), size: SMALL, width: p.half.x * 1.15, color: 0xB34A6E }),
                Kind::Perfume => labels.push(Label { pos: at(0.2, 0.0), ang: p.ang, text: ("EAU DE TYRE", "WODA OPONOWA"), size: SMALL, width: p.half.x * 1.1, color: 0x4A3B5E }),
                Kind::Bottle => labels.push(Label { pos: at(-0.16, 0.0), ang: p.ang, text: ("SHAMPOO", "SZAMPON"), size: SMALL, width: p.half.x * 0.95, color: 0x4A3B5E }),
                Kind::Tube => labels.push(Label { pos: at(-0.2, 0.0), ang: p.ang, text: ("EXTRA MINT", "MOCNA MIĘTA"), size: SMALL, width: p.half.x * 0.75, color: 0x1B8F78 }),
                Kind::PaintCan => labels.push(Label { pos: at(0.1, 0.42), ang: p.ang, text: ("PAINT", "FARBA"), size: SMALL, width: p.half.x * 0.9, color: 0xFFFFFF }),
                Kind::Battery => labels.push(Label { pos: at(0.0, 0.24), ang: p.ang, text: ("12 V", "12 V"), size: LARGE, width: p.half.x * 0.9, color: 0x2A2F3A }),
                Kind::Toolbox => labels.push(Label { pos: at(0.0, 0.5), ang: p.ang, text: ("HANDS OFF!", "NIE RUSZAĆ!"), size: SMALL, width: p.half.x * 1.1, color: 0xFFE9B0 }),
                Kind::Jerrycan => labels.push(Label { pos: at(0.0, 0.0), ang: p.ang, text: ("PETROL", "BENZYNA"), size: SMALL, width: p.half.x * 1.0, color: 0xB3261E }),
                Kind::SprayCan => labels.push(Label { pos: at(-0.12, 0.0), ang: p.ang, text: ("TURBO", "TURBO"), size: SMALL, width: p.half.x, color: 0xFFFFFF }),
                Kind::Blueprint => labels.push(Label { pos: at(0.3, -0.72), ang: p.ang, text: ("TOP SECRET CAR", "SUPERTAJNE AUTO"), size: SMALL, width: p.half.x * 1.1, color: 0xF4F8FF }),
                Kind::SeedPacket => labels.push(Label { pos: at(0.0, 0.6), ang: p.ang, text: ("CARROTS", "MARCHEW"), size: SMALL, width: p.half.x * 1.5, color: 0xFFFFFF }),
                Kind::Magazine => labels.push(Label { pos: at(0.0, -0.6), ang: p.ang, text: ("TV GUIDE", "PROGRAM TV"), size: SMALL, width: p.half.x * 1.5, color: 0xFFFFFF }),
                Kind::Phone => labels.push(Label { pos: at(-0.2, 0.0), ang: p.ang, text: ("BATTERY 4%", "BATERIA 4%"), size: SMALL, width: p.half.x * 1.1, color: 0xFFFFFF }),
                _ => {}
            }
        }
        View {
            cars: art.cars.clone(), font: art.font.clone(), sprites, labels,
            wood: std::array::from_fn(|i| pictures[i].texture()),
            cereal: pictures[4].sprite(),
            orange: pictures[5..scenery].iter().map(Picture::sprite).collect(),
            road: road(t), cams: [(t.center[0], 780.0); 2],
        }
    }

    pub fn snap(&mut self, p: Vec2) { for c in &mut self.cams { c.0 = p; } }

    /// Draws the race as seen by car `focus`. `blend` is how far we are between two simulation steps.
    pub fn draw(&mut self, race: &Race, fx: &Effects, paint: &[usize], focus: usize, tags: &[Option<String>], blend: f32, dt: f32, look: &Look) {
        let t = &*race.track;
        let place = |i: usize| {
            let c = &race.cars[i];
            let (p, h, z) = c.old;
            (p.lerp(c.pos, blend) + c.offset, h + (c.heading - h) * blend, z + (c.z - z) * blend)
        };
        // Look ahead in the direction of travel.
        let me = &race.cars[focus];
        let goal = place(focus).0 + if me.falling.is_some() { Vec2::ZERO } else { me.vel * 0.34 };
        let (at, height) = &mut self.cams[look.pane];
        *at += (goal - *at) * (1.0 - (-4.5 * dt).exp());
        *height += (750.0 + me.speed() * 0.17 - *height) * (1.0 - (-1.5 * dt).exp());
        let shake = vec2(rand::gen_range(-1.0, 1.0), rand::gen_range(-1.0, 1.0)) * fx.shake;
        let (sh, left, wide) = (screen_height(), screen_width() * look.span.0, screen_width() * look.span.1);
        let aspect = wide / sh;
        // A narrow picture looks from higher up, to see as far to the sides.
        let across = (height.max(1080.0 / aspect) * aspect).min(2200.0);
        let size = vec2(across, across / aspect);
        let cam = *at + shake;
        let dpi = screen_dpi_scale();
        let viewport = (look.span.1 < 1.0).then(|| ((left * dpi) as i32, 0, (wide * dpi) as i32, (sh * dpi) as i32));
        set_camera(&Camera2D { target: cam, zoom: vec2(if look.mirror { -2.0 } else { 2.0 } / size.x, 2.0 / size.y), viewport, ..Default::default() });
        let view = Rect::new(cam.x - size.x / 2.0, cam.y - size.y / 2.0, size.x, size.y);

        self.floor(view, cam, t.theme);
        for (i, &(a, b)) in t.tables.iter().enumerate() { self.table(view, a, b, i); }
        gl_use_default_material();
        for (r, m) in &self.road { if r.overlaps(&view) { draw_mesh(m); } }
        self.start_line(t);
        for b in &t.boosts { boost_pad(b.pos, b.ang, race.clock); }
        // Bridge first, then skids on top of it, then everything that stands on the table.
        let flat = t.decks.len() + t.props.iter().filter(|p| p.kind.is_flat()).count() + t.springs.len() + t.puddles.len();
        for s in &self.sprites[..flat] { s.draw(view); }
        fx.draw_ground(view, &self.cereal);
        for s in race.slicks.iter().filter(|s| !s.fake) { slick(s.pos, s.age); }
        for s in &self.sprites[flat..] { s.draw(view); }
        for l in &self.labels {
            let text = tr(l.text.0, l.text.1);
            let zoom = (l.width / measure_text(text, Some(&self.font), l.size, 1.0).width).min(1.0);
            let d = measure_text(text, Some(&self.font), l.size, zoom);
            let p = l.pos + Vec2::from_angle(l.ang).rotate(vec2(-d.width / 2.0, d.offset_y / 2.0));
            if view.overlaps(&Rect::new(l.pos.x - 200.0, l.pos.y - 200.0, 400.0, 400.0)) {
                draw_text_ex(text, p.x, p.y, TextParams { font: Some(&self.font), font_size: l.size, font_scale: zoom, rotation: l.ang, color: color(l.color, 1.0), ..Default::default() });
            }
        }
        for (i, s) in self.orange.iter().enumerate() {
            let r = t.rollers[i];
            let p = race.rollers[i];
            if t.theme == Theme::Garage {
                // The blade sticks out of a slot in the table.
                let d = (r.b - r.a).normalize();
                let (a, b) = (r.a - d * r.r, r.b + d * r.r);
                draw_line(a.x, a.y, b.x, b.y, 13.0, color(0x14161A, 0.9));
                draw_line(a.x, a.y, b.x, b.y, 3.0, color(0xFFC93C, 0.35));
                for (at, c, ang) in [(p + SHADOW_DIR * 9.0, Color::new(0.0, 0.0, 0.0, 0.35), 0.0), (p, WHITE, race.clock * 21.0)] {
                    let o = at - s.half;
                    draw_texture_ex(&s.tex, o.x, o.y, c, DrawTextureParams { dest_size: Some(s.half * 2.0), rotation: ang, ..Default::default() });
                }
                for k in 0..6 {
                    let life = (race.clock * 3.1 + hash(k, i as i32)).fract();
                    let q = p + Vec2::from_angle(k as f32 * 1.05 + race.clock * 2.0) * r.r * (0.9 + 0.9 * life);
                    draw_circle(q.x, q.y, 3.0 * (1.0 - life), color(0xFFD54A, 0.9 * (1.0 - life)));
                }
                continue;
            }
            if matches!(t.theme, Theme::Bathroom | Theme::Garden) {
                // Ducks and ladybirds look where they are going and turn round at the ends.
                let way = ((race.clock / r.period * std::f32::consts::TAU).sin() * 4.0).clamp(-1.0, 1.0);
                let ang = (r.b - r.a).to_angle() + (1.0 - way) * std::f32::consts::FRAC_PI_2 + 0.12 * (race.clock * 7.0).sin();
                let a = p - s.half;
                draw_texture_ex(&s.tex, a.x, a.y, WHITE, DrawTextureParams { dest_size: Some(s.half * 2.0), rotation: ang, ..Default::default() });
                continue;
            }
            s.draw_at(p, WHITE, view);
            // The stem travels over the surface as the orange rolls.
            let a = p.distance(r.a) / r.r;
            if a.cos() > 0.0 {
                let q = p + (r.b - r.a).normalize() * a.sin() * r.r * 0.85;
                draw_circle(q.x, q.y, 6.0 * a.cos().max(0.3), color(if t.theme == Theme::Kitchen { 0x4F7F2A } else { 0xFFFFFF }, 1.0));
            }
        }
        for p in t.props.iter().filter(|p| p.kind == Kind::Fan) { fan(p.pos, p.half.x, race.clock); }
        for p in t.props.iter().filter(|p| p.kind == Kind::Candle) { flame(p.pos, race.clock); }
        for m in &t.magnets {
            // Rings closing in on the magnet.
            for k in 0..4 {
                let f = (k as f32 / 4.0 - race.clock * 0.45).rem_euclid(1.0);
                draw_circle_lines(m.pos.x, m.pos.y, 95.0 + (m.reach - 95.0) * f, 5.0, color(0xFFF1C9, 0.75 * (1.0 - f) * (f * 8.0).min(1.0)));
            }
        }
        for g in &t.winds { wind(g, race.clock, t.theme == Theme::Bathroom); }

        for (k, &p) in t.crates.iter().enumerate() {
            if race.items && race.crates[k] == 0.0 && view.contains(p) { bonus_box(p, race.clock, k, 0xE8453C); }
        }
        // A trap is a box with a ribbon of the wrong colour.
        for (k, s) in race.slicks.iter().enumerate().filter(|s| s.1.fake) { bonus_box(s.pos, race.clock, k + 7, 0x9B3FD0); }
        if let Some((g, p)) = look.ghost { self.car(&self.cars[p], g.pos, g.heading, g.z, None, 0.0, t, Color::new(1.0, 1.0, 1.0, 0.42), false); }
        let mut order: Vec<usize> = (0..race.cars.len()).collect();
        order.sort_by(|&a, &b| place(a).2.total_cmp(&place(b).2));
        // Names are written afterwards, straight onto the window, so that a mirror does not turn the letters round.
        let mut notes: Vec<(&str, Vec2, f32, u32)> = vec![];
        for i in order {
            if race.out(i) { continue; }
            let (p, h, z) = place(i);
            let c = &race.cars[i];
            if race.is_battle() && c.falling.is_none() {
                // One balloon for each life, tied to the back of the car.
                let (back, n) = (Vec2::from_angle(h), race.lives[i] as f32);
                for k in 0..race.lives[i] {
                    let sway = 0.25 * (race.clock * 3.0 + k as f32 * 2.1 + i as f32).sin();
                    let b = p - (back * 54.0).rotate(Vec2::from_angle((k as f32 - (n - 1.0) / 2.0) * 0.5 + sway)) - vec2(0.0, z * 0.2);
                    draw_line(p.x - back.x * 16.0, p.y - back.y * 16.0, b.x, b.y, 1.5, color(0xFFFFFF, 0.8));
                    hud::balloon(b, 13.0, CAR_COLORS[paint[i]]);
                }
            }
            let tint = if c.slow > 0.0 { Color::new(0.6, 1.0, 0.55, 1.0) } else { WHITE };
            self.car(&self.cars[paint[i]], p, h, z, c.falling, c.ghost, t, tint, true);
            if c.shield > 0.0 && c.falling.is_none() {
                let r = 44.0 + 2.0 * (race.clock * 9.0).sin();
                // Flickers when about to run out.
                let a = if c.shield < 1.5 && (c.shield * 8.0) as i32 % 2 == 0 { 0.3 } else { 1.0 };
                draw_circle(p.x, p.y, r, color(0x7FE3FF, 0.16 * a));
                draw_circle_lines(p.x, p.y, r, 4.0, color(0x7FE3FF, 0.85 * a));
            }
            if c.slow > 0.0 && c.falling.is_none() { hud::item_icon(on_table::sim::Item::Snail, vec2(p.x, p.y - 50.0 - 3.0 * (race.clock * 8.0).sin()), 15.0); }
            let start = (race.player == Some(i) || race.second == Some(i)) && race.clock < 5.0;
            if start {
                let y = p.y - 62.0 - 6.0 * (race.clock * 7.0).sin().abs();
                draw_triangle(vec2(p.x - 15.0, y - 18.0), vec2(p.x + 15.0, y - 18.0), vec2(p.x, y), color(0xFFE14D, 1.0));
            }
            if let (Some(Some(tag)), None) = (tags.get(i), c.falling) {
                if start { notes.push((tag, vec2(p.x, p.y - 88.0), 1.0, CAR_COLORS[paint[i]])); }
                else if i != focus { notes.push((tag, vec2(p.x, p.y - 50.0), 0.7, CAR_COLORS[paint[i]])); }
            }
        }
        for s in &race.shots {
            let d = s.vel.normalize_or_zero();
            let (tail, flame) = (s.pos - d * 26.0, s.pos - d * (34.0 + 8.0 * (race.clock * 60.0).sin().abs()));
            draw_line(tail.x + 4.0, tail.y + 6.0, s.pos.x + 4.0, s.pos.y + 6.0, 8.0, Color::new(0.0, 0.0, 0.0, 0.3));
            draw_line(flame.x, flame.y, tail.x, tail.y, 6.0, color(0xFFD23F, 0.9));
            draw_line(tail.x, tail.y, s.pos.x, s.pos.y, 8.0, color(0xE6EEF5, 1.0));
            draw_circle(s.pos.x, s.pos.y, 5.0, color(0xE8453C, 1.0));
        }
        fx.draw_air();
        self.steam(t, race.clock, view);
        set_default_camera();
        let unit = sh / size.y;
        for (tag, p, zoom, paint) in notes {
            let r = (p - cam) / size;
            let x = left + wide * (0.5 + if look.mirror { -r.x } else { r.x });
            if x > left + 40.0 && x < left + wide - 40.0 { hud::name_tag(&self.font, tag, x, sh * (0.5 + r.y), zoom * unit, paint); }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn car(&self, tex: &Texture2D, p: Vec2, heading: f32, z: f32, falling: Option<f32>, ghost: f32, t: &Track, tint: Color, shadow: bool) {
        let size = vec2(37.0, 68.0);
        let sink = falling.map(|f| (f / 1.0).min(1.0)).unwrap_or(0.0);
        let scale = (1.0 + z / 230.0) * (1.0 - sink * 0.85);
        let blit = |at: Vec2, s: Vec2, c: Color| {
            let s = size * s;
            draw_texture_ex(tex, at.x - s.x / 2.0, at.y - s.y / 2.0, c, DrawTextureParams { dest_size: Some(s), rotation: heading + std::f32::consts::FRAC_PI_2, ..Default::default() });
        };
        if shadow && falling.is_none() && t.on_table(p) {
            let ground = t.ramps.iter().find(|r| r.shape().sdf(p) < 0.0).map_or(0.0, |r| r.height_at(p));
            let lift = (z - ground).max(0.0);
            blit(p + SHADOW_DIR * (7.0 + lift * 0.75), Vec2::splat(1.0 + lift / 400.0), Color::new(0.0, 0.0, 0.0, 0.38 - (lift / 400.0).min(0.2)));
        }
        let blink = if ghost > 0.0 && (ghost * 12.0) as i32 % 2 == 0 { 0.45 } else { 1.0 };
        let shade = 1.0 - sink * 0.6;
        blit(p, Vec2::splat(scale), Color::new(shade * tint.r, shade * tint.g, shade * tint.b, tint.a * blink * (1.0 - sink * sink)));
    }

    /// The floor lies far below and moves less than the table.
    fn floor(&self, view: Rect, cam: Vec2, theme: Theme) {
        // Tiles in the kitchen and bathroom, carpet squares by the desk, concrete in the garage.
        let (joint, even, odd) = match theme { Theme::Kitchen => (0x27303B, 0x36424F, 0x2C3743), Theme::Desk => (0x2A2440, 0x352D52, 0x2F2849), Theme::Bathroom => (0x123C46, 0x1E5A66, 0x1A505B), Theme::Garage => (0x1F2124, 0x35383D, 0x303338), Theme::Garden => (0x2E6B2F, 0x3F8E3C, 0x398536), Theme::Lounge => (0x2A1F1B, 0x4A372E, 0x443229), Theme::Playroom => (0x1E2A44, 0x2B3B5E, 0x263556) };
        // Not the whole window: another player's picture may be next to this one.
        draw_rectangle(view.x - 60.0, view.y - 60.0, view.w + 120.0, view.h + 120.0, color(joint, 1.0));
        const TILE: f32 = 230.0;
        let shift = cam * 0.45;
        let (x0, y0) = (((view.x - shift.x) / TILE).floor() as i32, ((view.y - shift.y) / TILE).floor() as i32);
        for y in y0..=y0 + (view.h / TILE) as i32 + 1 {
            for x in x0..=x0 + (view.w / TILE) as i32 + 1 {
                let c = if (x + y).rem_euclid(2) == 0 { even } else { odd };
                draw_rectangle(x as f32 * TILE + shift.x + 3.0, y as f32 * TILE + shift.y + 3.0, TILE - 6.0, TILE - 6.0, color(c, 1.0));
            }
        }
    }

    fn table(&self, view: Rect, a: Vec2, b: Vec2, i: usize) {
        for k in 0..6 {
            let g = 10.0 + k as f32 * 14.0;
            draw_rectangle(a.x - g * 0.2 + 25.0, a.y - g * 0.2 + 35.0, b.x - a.x + g, b.y - a.y + g, Color::new(0.0, 0.0, 0.0, 0.09));
        }
        let tex = &self.wood[i % 4];
        const N: f32 = 1024.0;
        let (lo, hi) = (a.max(view.point()), b.min(view.point() + view.size()));
        if lo.x >= hi.x || lo.y >= hi.y { return; }
        let mut y = (lo.y / N).floor() * N;
        while y < hi.y {
            let mut x = (lo.x / N).floor() * N;
            while x < hi.x {
                let (p, q) = (vec2(x, y).max(a), vec2(x + N, y + N).min(b));
                draw_texture_ex(tex, p.x, p.y, WHITE, DrawTextureParams { dest_size: Some(q - p), source: Some(Rect::new(p.x - x, p.y - y, q.x - p.x, q.y - p.y)), ..Default::default() });
                x += N;
            }
            y += N;
        }
        // Rounded-over edge: light on the near sides, dark on the far ones.
        let (w, h, e) = (b.x - a.x, b.y - a.y, 14.0);
        let (light, dark) = (Color::new(1.0, 0.95, 0.8, 0.3), Color::new(0.1, 0.04, 0.0, 0.42));
        draw_rectangle(a.x, a.y, w, e, light);
        draw_rectangle(a.x, a.y, e, h, light);
        draw_rectangle(a.x, b.y - e, w, e, dark);
        draw_rectangle(b.x - e, a.y, e, h, dark);
    }

    fn start_line(&self, t: &Track) {
        let (p, d) = (t.center[0], t.dirs[0]);
        let r = d.perp();
        let cell = t.half_width / 7.0;
        for row in 0..3i32 {
            for k in -7..7i32 {
                let q = p + d * (row as f32 - 1.0) * cell + r * (k as f32 + 0.5) * cell;
                let c = if (row + k).rem_euclid(2) == 0 { color(0xFFFFFF, 0.95) } else { color(0x22262E, 0.95) };
                draw_rectangle_ex(q.x, q.y, cell, cell, DrawRectangleParams { offset: vec2(0.5, 0.5), rotation: d.to_angle(), color: c });
            }
        }
    }

    fn steam(&self, t: &Track, time: f32, view: Rect) {
        for p in t.props.iter().filter(|p| p.kind == Kind::Mug && view.overlaps(&Rect::new(p.pos.x - 150.0, p.pos.y - 250.0, 300.0, 400.0))) {
            for k in 0..7 {
                let a = (time * 0.35 + k as f32 / 7.0) % 1.0;
                let x = p.pos.x + ((a * 5.0 + k as f32).sin() * 22.0) - a * 20.0;
                draw_circle(x, p.pos.y - a * 130.0, 16.0 + a * 30.0, Color::new(1.0, 1.0, 1.0, 0.13 * (a * 3.14).sin()));
            }
        }
    }
}

/// A wrapped box with a bonus inside.
fn bonus_box(p: Vec2, time: f32, k: usize, ribbon: u32) {
    let a = 0.25 * (time * 2.2 + k as f32).sin();
    let size = 42.0 * (1.0 + 0.07 * (time * 5.0 + k as f32 * 1.7).sin());
    let rect = |at: Vec2, w: f32, h: f32, c: Color| draw_rectangle_ex(at.x, at.y, w, h, DrawRectangleParams { offset: vec2(0.5, 0.5), rotation: a, color: c });
    rect(p + SHADOW_DIR * 9.0, size + 6.0, size + 6.0, Color::new(0.0, 0.0, 0.0, 0.3));
    rect(p, size + 7.0, size + 7.0, color(0x1B1F2A, 1.0));
    rect(p, size, size, color(0xFFC93C, 1.0));
    rect(p, size, 9.0, color(ribbon, 1.0));
    rect(p, 9.0, size, color(ribbon, 1.0));
    draw_circle(p.x, p.y, 7.5, color(0xFFF3DC, 1.0));
}

/// Oil somebody left behind.
fn slick(p: Vec2, age: f32) {
    let grow = (age * 4.0).min(1.0);
    for (dx, dy, r) in [(0.0, 0.0, 24.0), (16.0, 8.0, 15.0), (-14.0, 10.0, 13.0), (-6.0, -15.0, 12.0)] { draw_circle(p.x + dx, p.y + dy, r * grow, color(0x15161B, 0.9)); }
    draw_circle(p.x - 7.0, p.y - 6.0, 5.0 * grow, color(0x8A7CC8, 0.55));
}

/// Spinning blades under a wire cage.
fn fan(p: Vec2, r: f32, time: f32) {
    for k in 0..4 {
        let a = time * 17.0 + k as f32 * std::f32::consts::FRAC_PI_2;
        for j in 0..5 {
            let (s, e) = (a + j as f32 * 0.16, a + (j + 1) as f32 * 0.16);
            draw_triangle(p, p + Vec2::from_angle(s) * r * 0.82, p + Vec2::from_angle(e) * r * 0.82, color(0x7FB7E6, 0.35 + 0.1 * j as f32));
        }
    }
    for k in 1..4 { draw_circle_lines(p.x, p.y, r * 0.29 * k as f32, 2.5, color(0xE8EEF4, 0.8)); }
    for k in 0..12 {
        let d = Vec2::from_angle(k as f32 * 0.5236);
        let (a, b) = (p + d * r * 0.2, p + d * r * 0.9);
        draw_line(a.x, a.y, b.x, b.y, 2.0, color(0xE8EEF4, 0.6));
    }
    draw_circle(p.x, p.y, r * 0.2, color(0xF25C54, 1.0));
}

fn flame(p: Vec2, time: f32) {
    let sway = vec2((time * 5.0).sin() + (time * 8.3).sin(), (time * 6.1).cos()) * 2.0;
    for (r, c, a) in [(120.0, 0xFFB347, 0.05), (75.0, 0xFFB347, 0.08), (40.0, 0xFFC561, 0.15), (15.0, 0xFF9A2E, 0.9), (8.0, 0xFFF1B8, 1.0)] {
        let r = r * (1.0 + 0.06 * (time * 11.0 + r).sin());
        draw_circle(p.x + sway.x, p.y + sway.y, r, color(c, a));
    }
}

/// Streaks of moving air.
fn wind(g: &Wind, time: f32, warm: bool) {
    let d = Vec2::from_angle(g.ang);
    for k in 0..16 {
        let t = (time * (0.9 + 0.5 * hash(k, 1)) + hash(k, 2)).fract();
        let side = (hash(k, 3) * 2.0 - 1.0) * g.half.y * 0.95;
        let a = g.pos + d * (t * 2.0 - 1.0) * g.half.x + d.perp() * (side + 7.0 * (t * 9.0 + k as f32).sin());
        let b = a - d * (50.0 + 40.0 * hash(k, 4));
        draw_line(a.x, a.y, b.x, b.y, 3.5, {
            let a = (t * std::f32::consts::PI).sin();
            if warm { color(0xFF7A3D, 0.6 * a) } else { color(0xFFFFFF, 0.4 * a) }
        });
    }
}

fn boost_pad(p: Vec2, ang: f32, time: f32) {
    let d = Vec2::from_angle(ang);
    let r = d.perp();
    draw_rectangle_ex(p.x, p.y, 100.0, 92.0, DrawRectangleParams { offset: vec2(0.5, 0.5), rotation: ang, color: color(0x7A1010, 0.75) });
    for k in 0..3 {
        let c = p + d * (k as f32 * 30.0 - 36.0);
        let glow = 0.35 + 0.65 * ((time * 2.4 - k as f32 / 3.0).rem_euclid(1.0));
        let col = color(if k == 2 { 0xFFD23F } else { 0xFF6B1A }, glow);
        for s in [-1.0, 1.0] {
            let (tip, out) = (c + d * 22.0, c + r * s * 38.0);
            draw_triangle(tip, tip + d * 14.0, out, col);
            draw_triangle(tip + d * 14.0, out, out + d * 14.0, col);
        }
    }
}

/// A pale dusting marks the road; on the pale furniture of a bathroom it is a blue mist.
fn road(t: &Track) -> Vec<(Rect, Mesh)> {
    let tint = if t.theme == Theme::Bathroom { rgb(0x2C8FB8) } else { rgb(0xFFF5DB) };
    let n = t.center.len();
    let mut out = vec![];
    let mut k = 0;
    while k < n {
        let mut before: Option<(Vec2, Vec2)> = None;
        let (mut v, mut idx): (Vec<Vertex>, Vec<u16>) = (vec![], vec![]);
        let (mut lo, mut hi) = (Vec2::MAX, Vec2::MIN);
        for j in 0..=16usize.min(n - k) {
            let i = (k + j) % n;
            let (c, r) = (t.center[i], t.dirs[i].perp());
            let home = t.tables.iter().min_by(|a, b| {
                let d = |t: &(Vec2, Vec2)| c.distance(c.clamp(t.0, t.1));
                d(a).total_cmp(&d(b))
            }).unwrap();
            // In a hairpin the inner edge stops at the middle of the bend, or the strip would fold over itself.
            let bend = t.dirs[(i + n - 2) % n].angle_between(t.dirs[(i + 2) % n]) / (4.0 * STEP);
            for (s, a) in [(-1.0, 0.0), (-0.93, 0.3), (0.93, 0.3), (1.0, 0.0)] {
                let reach = if s * bend > 0.0 { (t.half_width + 6.0).min(1.0 / bend.abs()) } else { t.half_width + 6.0 };
                let p = (c + r * s * reach).clamp(home.0, home.1);
                lo = lo.min(p);
                hi = hi.max(p);
                v.push(Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, Color::new(tint.x, tint.y, tint.z, a)));
            }
            let gap = t.edge_distance(c) < 0.0;
            if j > 0 {
                if before == Some(*home) && !gap {
                    let b = v.len() as u16 - 8;
                    for s in 0..3 { idx.extend([b + s, b + s + 1, b + s + 4, b + s + 1, b + s + 5, b + s + 4]); }
                }
            }
            before = Some(*home);
        }
        out.push((Rect::new(lo.x, lo.y, hi.x - lo.x, hi.y - lo.y), Mesh { vertices: v, indices: idx, texture: None }));
        k += 16;
    }
    out
}
