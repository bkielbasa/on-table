//! Race information and menus.
use super::{paint::{color, hash}, view::{car_name, View, CAR_COLORS}};
use crate::lang::tr;
use macroquad::prelude::*;
use on_table::cup::Cup;
use on_table::net::{Found, Seat};
use on_table::sim::{car::PAINTS, race::COUNTDOWN, track::Theme, Difficulty, Item, Race, Track};

pub const INK: u32 = 0x1B1F2A;
const GOLD: u32 = 0xFFD23F;

#[derive(Clone, Copy)]
pub enum Align { Left, Center, Right }

const SIZES: [u16; 4] = [28, 56, 112, 240];

/// Lettering is prepared in a few sizes and scaled from there. Adding new sizes in the middle of a frame
/// makes macroquad rebuild its letter sheet, which garbles text already drawn in that frame.
fn font_size(px: f32) -> (u16, f32) {
    let base = SIZES.into_iter().find(|&b| b as f32 >= px).unwrap_or(SIZES[3]);
    (base, px / base as f32)
}

/// Prepares all letters up front; call before drawing and then let a frame pass.
pub fn prepare(font: &mut Font, extra_sizes: &[u16]) {
    font.set_filter(FilterMode::Linear);
    let letters: Vec<char> = (' '..='~').chain("ĄĆĘŁŃÓŚŹŻ".chars()).collect();
    for &s in SIZES.iter().chain(extra_sizes) { font.populate_font_cache(&letters, s); }
}

/// Lettering with a dark outline, sized relative to a 720-pixel-high window.
pub fn text(font: &Font, s: &str, x: f32, y: f32, size: f32, c: Color, align: Align) { text_in(font, s, x, y, size, c, align, screen_width() * 0.96); }

/// The same, shrunk if needed to be no wider than `room`.
#[allow(clippy::too_many_arguments)]
pub fn text_in(font: &Font, s: &str, x: f32, y: f32, size: f32, c: Color, align: Align, room: f32) {
    let (px, mut zoom) = font_size(size * scale());
    let mut w = measure_text(s, Some(font), px, zoom).width;
    // Longer translations shrink to stay inside.
    if w > room { zoom *= room / w; w = room; }
    let x = match align { Align::Left => x, Align::Center => x - w / 2.0, Align::Right => x - w };
    let o = (size * 0.055 * scale()).max(1.5);
    let put = |dx: f32, dy: f32, c: Color| { draw_text_ex(s, x + dx, y + dy, TextParams { font: Some(font), font_size: px, font_scale: zoom, color: c, ..Default::default() }); };
    for k in 0..12 {
        let d = Vec2::from_angle(k as f32 * 0.5236) * o;
        put(d.x, d.y + o * 0.6, color(INK, c.a));
    }
    put(0.0, 0.0, c);
}

pub fn scale() -> f32 { (screen_height() / 720.0).min(screen_width() / 1000.0) }

pub fn clock(t: f32) -> String { format!("{}:{:05.2}", (t / 60.0) as u32, t % 60.0) }

fn ordinal(n: usize) -> &'static str { tr(["1ST", "2ND", "3RD", "4TH"], ["1.", "2.", "3.", "4."])[n - 1] }

fn panel(x: f32, y: f32, w: f32, h: f32) {
    draw_rectangle(x, y, w, h, color(INK, 0.82));
    draw_rectangle_lines(x, y, w, h, 5.0 * scale(), color(GOLD, 1.0));
}

/// A part of the window that belongs to one player.
#[derive(Clone, Copy)]
pub struct Pane {
    pub x: f32,
    pub w: f32,
    /// Left and right are swapped in the picture, so the small map is too.
    pub mirror: bool,
    /// The key that uses a bonus.
    pub item_key: &'static str,
    /// This player's keys, shown before the start.
    pub keys: Option<&'static str>,
}

impl Pane {
    pub fn whole(mirror: bool) -> Pane { Pane { x: 0.0, w: screen_width(), mirror, item_key: "E", keys: None } }
    fn shared(&self) -> bool { self.w < screen_width() }
    fn scale(&self) -> f32 { if self.shared() { (screen_height() / 720.0).min(self.w / 760.0) } else { scale() } }
}

/// The line between two players' pictures.
pub fn divider() {
    let (w, h) = (screen_width(), screen_height());
    draw_rectangle(w / 2.0 - 3.0 * scale(), 0.0, 6.0 * scale(), h, color(INK, 1.0));
}

pub fn item_icon(item: Item, c: Vec2, r: f32) {
    let tri = |a: Vec2, b: Vec2, d: Vec2, col: Color| draw_triangle(c + a * r, c + b * r, c + d * r, col);
    match item {
        Item::Turbo => {
            for (k, col) in [(1.0, 0xFF5A1F), (0.55, 0xFFD23F)] {
                let down = (1.0 - k) * 0.45;
                tri(vec2(0.0, -k + down), vec2(-0.6 * k, 0.2 * k + down), vec2(0.6 * k, 0.2 * k + down), color(col, 1.0));
                draw_circle(c.x, c.y + (0.3 * k + down) * r, 0.62 * k * r, color(col, 1.0));
            }
        }
        Item::Oil => {
            tri(vec2(0.0, -1.0), vec2(-0.55, 0.1), vec2(0.55, 0.1), color(0x15161B, 1.0));
            draw_circle(c.x, c.y + 0.3 * r, 0.62 * r, color(0x15161B, 1.0));
            draw_circle(c.x - 0.22 * r, c.y + 0.2 * r, 0.15 * r, color(0xFFFFFF, 0.75));
        }
        Item::Shield => {
            draw_circle(c.x, c.y, 0.85 * r, color(0x7FE3FF, 0.45));
            draw_circle_lines(c.x, c.y, 0.8 * r, 0.16 * r, color(0x2F9BE6, 1.0));
            draw_circle(c.x - 0.3 * r, c.y - 0.3 * r, 0.14 * r, color(0xFFFFFF, 0.95));
        }
        Item::Snail => {
            draw_ellipse(c.x - 0.1 * r, c.y + 0.58 * r, 0.9 * r, 0.22 * r, 0.0, color(0xD9A95B, 1.0));
            draw_line(c.x - 0.78 * r, c.y + 0.5 * r, c.x - 0.88 * r, c.y - 0.12 * r, 0.1 * r, color(0xD9A95B, 1.0));
            draw_circle(c.x - 0.88 * r, c.y - 0.16 * r, 0.11 * r, color(INK, 1.0));
            draw_circle(c.x + 0.12 * r, c.y, 0.6 * r, color(0xB5651D, 1.0));
            draw_circle_lines(c.x + 0.12 * r, c.y, 0.32 * r, 0.1 * r, color(0x7A3F10, 1.0));
        }
        Item::Teleport => {
            draw_circle_lines(c.x, c.y, 0.8 * r, 0.14 * r, color(0x9B5DE5, 1.0));
            draw_circle_lines(c.x, c.y, 0.45 * r, 0.12 * r, color(0x2EC4B6, 1.0));
            draw_circle(c.x, c.y, 0.14 * r, color(0x9B5DE5, 1.0));
        }
        Item::Trap => {
            draw_rectangle(c.x - 0.72 * r, c.y - 0.72 * r, 1.44 * r, 1.44 * r, color(0xFFC93C, 1.0));
            draw_rectangle(c.x - 0.72 * r, c.y - 0.13 * r, 1.44 * r, 0.26 * r, color(0x9B3FD0, 1.0));
            draw_rectangle(c.x - 0.13 * r, c.y - 0.72 * r, 0.26 * r, 1.44 * r, color(0x9B3FD0, 1.0));
            draw_circle(c.x, c.y, 0.3 * r, color(INK, 1.0));
            draw_circle(c.x, c.y, 0.13 * r, color(0xFF5A4D, 1.0));
        }
        Item::Shock => {
            tri(vec2(0.3, -1.0), vec2(-0.6, 0.18), vec2(0.12, 0.18), color(0xFF8A1F, 1.0));
            tri(vec2(-0.3, 1.0), vec2(0.6, -0.18), vec2(-0.12, -0.18), color(0xFF8A1F, 1.0));
        }
        Item::Rocket => {
            let red = color(0xE8453C, 1.0);
            tri(vec2(0.0, 1.0), vec2(-0.26, 0.5), vec2(0.26, 0.5), color(0xFF8A1F, 1.0));
            tri(vec2(-0.36, 0.1), vec2(-0.8, 0.62), vec2(-0.36, 0.56), red);
            tri(vec2(0.36, 0.1), vec2(0.8, 0.62), vec2(0.36, 0.56), red);
            draw_rectangle(c.x - 0.38 * r, c.y - 0.38 * r, 0.76 * r, 0.94 * r, color(0x5A6270, 1.0));
            tri(vec2(0.0, -1.0), vec2(-0.38, -0.36), vec2(0.38, -0.36), red);
        }
    }
}

/// A life in a battle.
pub fn balloon(c: Vec2, r: f32, paint: u32) {
    draw_triangle(vec2(c.x, c.y + r * 0.8), vec2(c.x - r * 0.3, c.y + r * 1.3), vec2(c.x + r * 0.3, c.y + r * 1.3), color(paint, 1.0));
    draw_circle(c.x, c.y, r + r * 0.14, color(INK, 1.0));
    draw_circle(c.x, c.y, r, color(paint, 1.0));
    draw_circle(c.x - r * 0.35, c.y - r * 0.35, r * 0.24, color(0xFFFFFF, 0.75));
}

fn item_name(item: Item) -> &'static str {
    match item { Item::Turbo => tr("TURBO", "TURBO"), Item::Oil => tr("OIL", "OLEJ"), Item::Shield => tr("SHIELD", "TARCZA"), Item::Snail => tr("SNAIL", "ŚLIMAK"), Item::Teleport => tr("TELEPORT", "TELEPORT"), Item::Trap => tr("TRAP", "PUŁAPKA"), Item::Shock => tr("SHOCK", "WSTRZĄS"), Item::Rocket => tr("ROCKET", "RAKIETA") }
}

/// `stage` is announced during the countdown.
pub fn race(v: &View, race: &Race, paint: &[usize], me: usize, names: &[String], stage: Option<&str>, pane: Pane) {
    let (f, s, h) = (&v.font, pane.scale(), screen_height());
    let (left, right, mid) = (pane.x, pane.x + pane.w, pane.x + pane.w / 2.0);
    let put = |t: &str, x: f32, y: f32, size: f32, c: Color, a: Align| text(f, t, x, y, size * s / scale(), c, a);
    let car = &race.cars[me];
    let battle = race.is_battle();
    if battle {
        for k in 0..race.lives[me] { balloon(vec2(left + (46.0 + k as f32 * 48.0) * s, 54.0 * s), 18.0 * s, CAR_COLORS[paint[me]]); }
        put(tr("BATTLE", "BITWA"), right - 24.0 * s, 48.0 * s, 38.0, WHITE, Align::Right);
        let rush = race.time > on_table::sim::race::BATTLE_RUSH;
        put(&clock((on_table::sim::race::BATTLE_LIMIT - race.time).max(0.0)), right - 24.0 * s, 84.0 * s, 28.0, if rush { color(0xFF5A4D, 1.0) } else { WHITE }, Align::Right);
        if rush && race.time < on_table::sim::race::BATTLE_RUSH + 3.0 && (race.time * 4.0) as i32 % 2 == 0 { put(tr("SHOWDOWN: WEAPONS ONLY!", "DOGRYWKA: SAMA BROŃ!"), mid, h * 0.3, 54.0, color(0xFF5A4D, 1.0), Align::Center); }
        if race.out(me) { put(tr("YOU ARE OUT!", "ODPADASZ!"), mid, h * 0.3, 60.0, color(0xFF5A4D, 1.0), Align::Center); }
        else if car.finished.is_some() && pane.shared() { put(tr("YOU WIN!", "WYGRANA!"), mid, h * 0.3, 60.0, color(GOLD, 1.0), Align::Center); }
    } else if car.finished.is_none() {
        let pos = race.position(me);
        put(ordinal(pos), left + 24.0 * s, 78.0 * s, 72.0, if pos == 1 { color(GOLD, 1.0) } else { WHITE }, Align::Left);
        put(&format!("{} {}/{}", tr("LAP", "OKRĄŻENIE"), race.lap(me), race.laps), right - 24.0 * s, 48.0 * s, 38.0, WHITE, Align::Right);
        put(&clock(race.time), right - 24.0 * s, 84.0 * s, 28.0, WHITE, Align::Right);
        if let Some(l) = car.laps.last() { put(&format!("{} {}", tr("LAST", "OSTATNIE"), clock(*l)), right - 24.0 * s, 112.0 * s, 20.0, color(0xBFE3FF, 1.0), Align::Right); }
    } else if pane.shared() {
        // Whoever is home first waits for the other.
        put(&format!("{}  {}", tr("FINISHED", "META"), ordinal(race.position(me))), mid, h * 0.3, 60.0, color(GOLD, 1.0), Align::Center);
    }
    for (k, i) in race.order().into_iter().enumerate() {
        let y = (112.0 + k as f32 * 26.0) * s;
        draw_rectangle(left + 24.0 * s, y, 18.0 * s, 18.0 * s, color(CAR_COLORS[paint[i]], 1.0));
        draw_rectangle_lines(left + 24.0 * s, y, 18.0 * s, 18.0 * s, 3.0 * s, color(INK, 1.0));
        put(&names[i], left + 50.0 * s, y + 16.0 * s, 18.0, if race.out(i) { color(0x8E97A6, 1.0) } else if i == me { color(GOLD, 1.0) } else { WHITE }, Align::Left);
        if battle { for l in 0..race.lives[i] { balloon(vec2(left + (216.0 + l as f32 * 19.0) * s, y + 8.0 * s), 6.5 * s, CAR_COLORS[paint[i]]); } }
    }
    minimap(race, paint, me, pane, s);
    // Who got whom, for a moment.
    if let Some(hit) = race.strikes.iter().rev().find(|k| (k.by == me) != (k.on == me) && race.clock - k.time < 2.4) {
        let (line, c) = match (hit.by == me, hit.blocked) {
            (true, false) => (format!("{} {}!", tr("GOT", "TRAFIONY:"), names[hit.on]), 0x7CE35B),
            (true, true) => (format!("{} {}", names[hit.on], tr("HAD A SHIELD", "MA TARCZĘ")), 0x7FE3FF),
            (false, false) => (format!("{} {}", names[hit.by], tr("GOT YOU!", "CIĘ DOPADA!")), 0xFF5A4D),
            (false, true) => (tr("THE SHIELD HELD", "TARCZA ZADZIAŁAŁA").into(), 0x7FE3FF),
        };
        text_in(f, &line, mid, h * 0.2, 34.0 * s / scale(), color(c, 1.0), Align::Center, pane.w * 0.9);
    }
    if race.items && car.finished.is_none() && !race.out(me) {
        // What was picked up, and the key that uses it.
        let c = vec2(left + 62.0 * s, 276.0 * s);
        draw_circle(c.x, c.y, 41.0 * s, color(INK, 0.9));
        draw_circle(c.x, c.y, 35.0 * s, color(if car.item.is_some() { 0xFFF3DC } else { 0x39415A }, 1.0));
        if let Some(item) = car.item {
            item_icon(item, c, 25.0 * s);
            put(&format!("{}  {}", pane.item_key, item_name(item)), c.x + 52.0 * s, c.y + 8.0 * s, 20.0, color(GOLD, 1.0), Align::Left);
        } else if car.slow > 0.0 {
            item_icon(Item::Snail, c, 22.0 * s);
            put(tr("SLOWED!", "ŚLIMACZE TEMPO!"), c.x + 52.0 * s, c.y + 8.0 * s, 20.0, color(0x9BD35A, 1.0), Align::Left);
        } else if car.shield > 0.0 {
            item_icon(Item::Shield, c, 22.0 * s);
            put(&format!("{:.0}", car.shield.ceil()), c.x + 52.0 * s, c.y + 8.0 * s, 22.0, color(0x7FE3FF, 1.0), Align::Left);
        }
    }

    if race.clock < COUNTDOWN {
        let to_go = COUNTDOWN - race.clock;
        let pop = 1.0 + 0.5 * (to_go.fract()).powi(3);
        put(&format!("{}", to_go.ceil() as i32), mid, h * 0.3, 150.0 * pop, WHITE, Align::Center);
        if let Some(t) = stage { put(t, mid, h * 0.09, 32.0, color(GOLD, 1.0), Align::Center); }
        if let Some(k) = pane.keys { text_in(f, k, mid, h * 0.66, 19.0 * s / scale(), WHITE, Align::Center, pane.w * 0.94); }
    } else if race.time < 0.9 {
        put(tr("GO!", "START!"), mid, h * 0.34, 170.0, color(0x7CE35B, 1.0), Align::Center);
    } else if car.finished.is_none() && car.wrong_way > 1.2 && (race.time * 4.0) as i32 % 2 == 0 {
        put(tr("WRONG WAY", "ZŁY KIERUNEK"), mid, h * 0.3, 64.0, color(0xFF5A4D, 1.0), Align::Center);
    } else if car.finished.is_none() && race.laps > 1 && car.laps.len() == race.laps - 1 && race.time - car.laps.iter().sum::<f32>() < 2.0 {
        put(tr("FINAL LAP!", "OSTATNIE OKRĄŻENIE!"), mid, h * 0.3, 64.0, color(GOLD, 1.0), Align::Center);
    }
}

/// Driving against the clock.
pub struct Trial<'a> {
    pub map: &'a str,
    pub best: Option<f32>,
    /// The time that earns a medal, and whether it has been earned.
    pub medal: (f32, bool),
    /// The lap just finished, how it compares with the record before it, and seconds since.
    pub last: Option<(f32, Option<f32>, f32)>,
}

pub fn trial(v: &View, race: &Race, paint: &[usize], t: &Trial, mirror: bool) {
    let (f, s, w, h) = (&v.font, scale(), screen_width(), screen_height());
    let car = &race.cars[0];
    text(f, tr("TIME TRIAL", "JAZDA NA CZAS"), 24.0 * s, 52.0 * s, 38.0, color(GOLD, 1.0), Align::Left);
    text(f, t.map, 24.0 * s, 82.0 * s, 20.0, WHITE, Align::Left);
    text(f, &format!("{} {}", tr("LAP", "OKRĄŻENIE"), car.laps.len() + 1), w - 24.0 * s, 44.0 * s, 28.0, WHITE, Align::Right);
    text(f, &clock(race.lap_time(0)), w - 24.0 * s, 100.0 * s, 60.0, WHITE, Align::Right);
    let best = t.best.map_or_else(|| "-:--.--".into(), clock);
    text(f, &format!("{} {best}", tr("RECORD", "REKORD")), w - 24.0 * s, 136.0 * s, 26.0, color(0xBFE3FF, 1.0), Align::Right);
    let shade = if t.medal.1 { color(GOLD, 1.0) } else { color(0xAAB2C0, 1.0) };
    text(f, &format!("{} {}", tr("MEDAL", "MEDAL"), clock(t.medal.0)), w - 24.0 * s, 168.0 * s, 24.0, shade, Align::Right);
    if t.medal.1 { text(f, tr("WON", "ZDOBYTY"), w - 24.0 * s, 192.0 * s, 16.0, shade, Align::Right); }
    minimap(race, paint, 0, Pane::whole(mirror), s);
    text(f, tr("R  BACK ON TRACK     ESC  PAUSE", "R  POWRÓT NA TRASĘ     ESC  PAUZA"), 24.0 * s, h - 24.0 * s, 17.0, WHITE, Align::Left);

    if race.clock < COUNTDOWN {
        let to_go = COUNTDOWN - race.clock;
        text(f, &format!("{}", to_go.ceil() as i32), w / 2.0, h * 0.3, 150.0 * (1.0 + 0.5 * to_go.fract().powi(3)), WHITE, Align::Center);
        let about = if t.best.is_some() { tr("BEAT YOUR GHOST", "POKONAJ SWOJEGO DUCHA") } else { tr("SET A LAP TIME: YOUR BEST LAP BECOMES A GHOST", "USTAW CZAS: NAJLEPSZE OKRĄŻENIE ZOSTANIE DUCHEM") };
        text(f, about, w / 2.0, h * 0.56, 30.0, color(GOLD, 1.0), Align::Center);
    } else if race.time < 0.9 {
        text(f, tr("GO!", "START!"), w / 2.0, h * 0.34, 170.0, color(0x7CE35B, 1.0), Align::Center);
    } else if let Some((lap, gap, _)) = t.last {
        text(f, &clock(lap), w / 2.0, h * 0.26, 72.0, WHITE, Align::Center);
        match gap {
            Some(g) if g >= 0.0 => text(f, &format!("+{g:.2}"), w / 2.0, h * 0.26 + 52.0 * s, 40.0, color(0xFF5A4D, 1.0), Align::Center),
            _ => {
                if let Some(g) = gap { text(f, &format!("{g:.2}"), w / 2.0, h * 0.26 + 52.0 * s, 40.0, color(0x7CE35B, 1.0), Align::Center); }
                text(f, tr("NEW RECORD!", "NOWY REKORD!"), w / 2.0, h * 0.26 + 104.0 * s, 44.0, color(GOLD, 1.0), Align::Center);
            }
        }
    } else if car.wrong_way > 1.2 && (race.time * 4.0) as i32 % 2 == 0 {
        text(f, tr("WRONG WAY", "ZŁY KIERUNEK"), w / 2.0, h * 0.3, 64.0, color(0xFF5A4D, 1.0), Align::Center);
    }
}

fn minimap(race: &Race, paint: &[usize], me: usize, pane: Pane, s: f32) {
    let t = &race.track;
    let end = t.tables.iter().fold(Vec2::ZERO, |m, t| m.max(t.1));
    let k = if pane.shared() { 150.0 } else { 215.0 } * s / end.x;
    let o = vec2(pane.x + pane.w - end.x * k - 24.0 * s, screen_height() - end.y * k - 24.0 * s);
    let at = |p: Vec2| o + vec2(if pane.mirror { end.x - p.x } else { p.x }, p.y) * k;
    for &(a, b) in &t.tables {
        let (p, q) = (at(a), at(b));
        draw_rectangle(p.x.min(q.x), p.y, (q.x - p.x).abs(), q.y - p.y, color(INK, 0.62));
    }
    let n = t.center.len();
    for (width, c) in [(7.0, color(INK, 0.9)), (3.5, color(0xFFF3DC, 0.95))] {
        for i in (0..n).step_by(4) {
            let (a, b) = (at(t.center[i]), at(t.center[(i + 4).min(n) % n]));
            draw_line(a.x, a.y, b.x, b.y, width * s, c);
        }
    }
    for i in (0..race.cars.len()).filter(|&i| i != me).chain([me]).filter(|&i| !race.out(i)) {
        let p = at(race.cars[i].pos);
        let r = if i == me { 7.0 } else { 5.0 } * s;
        draw_circle(p.x, p.y, r + 2.0 * s, if i == me { WHITE } else { color(INK, 1.0) });
        draw_circle(p.x, p.y, r, color(CAR_COLORS[paint[i]], 1.0));
    }
}

pub fn results(v: &View, race: &Race, paint: &[usize], me: usize, names: &[String], cup: Option<&Cup>, keys: &str) {
    let (f, s, w, h) = (&v.font, scale(), screen_width(), screen_height());
    // In a championship there are two more columns: points won and the new total.
    let extra = if cup.is_some() { 220.0 * s } else { 0.0 };
    let gains = Cup::gains(&race.order());
    let (pw, ph) = (640.0 * s + extra, 430.0 * s);
    let (x, y) = ((w - pw) / 2.0, (h - ph) / 2.0);
    panel(x, y, pw, ph);
    let place = race.position(me);
    let battle = race.is_battle();
    let title = match place {
        1 if battle => format!("{} {}!", names[me], tr("WINS THE BATTLE", "WYGRYWA BITWĘ")),
        3 | 4 if battle => tr("KNOCKED OUT", "POLEGŁEŚ W BOJU").into(),
        1 => format!("{} {}!", names[me], tr("WINS", "WYGRYWA")),
        2 => tr("SO CLOSE!", "BYŁO BLISKO!").into(),
        3 => tr("THIRD PLACE", "TRZECIE MIEJSCE").into(),
        _ => tr("LAST, BUT ALIVE", "NA SZARYM KOŃCU").into(),
    };
    text(f, &title, w / 2.0, y + 74.0 * s, if title.chars().count() > 15 { 42.0 } else { 56.0 }, if place == 1 { color(GOLD, 1.0) } else { WHITE }, Align::Center);
    for (k, i) in race.order().into_iter().enumerate() {
        let ry = y + (140.0 + k as f32 * 50.0) * s;
        let c = if i == me { color(GOLD, 1.0) } else { WHITE };
        text(f, ordinal(k + 1), x + 50.0 * s, ry, 32.0, c, Align::Left);
        draw_rectangle(x + 138.0 * s, ry - 24.0 * s, 26.0 * s, 26.0 * s, color(CAR_COLORS[paint[i]], 1.0));
        text(f, &names[i], x + 182.0 * s, ry, 32.0, c, Align::Left);
        let time = if battle {
            for l in 0..race.lives[i] { balloon(vec2(x + pw - 64.0 * s - l as f32 * 40.0 * s, ry - 12.0 * s), 14.0 * s, CAR_COLORS[paint[i]]); }
            race.gone[i].map(clock).unwrap_or_default()
        } else { race.cars[i].finished.map(clock).unwrap_or_else(|| tr("RACING", "W TRASIE").into()) };
        text(f, &time, x + pw - 50.0 * s - extra, ry, 32.0, c, Align::Right);
        if let Some(cup) = cup {
            text(f, &format!("+{}", gains[i]), x + pw - 140.0 * s, ry, 32.0, color(0x7CE35B, 1.0), Align::Right);
            text(f, &format!("{}", cup.points[i] + gains[i]), x + pw - 50.0 * s, ry, 32.0, c, Align::Right);
        }
    }
    let best = race.cars[me].laps.iter().copied().fold(f32::MAX, f32::min);
    let note = match cup {
        Some(c) => format!("{} {}/{}", tr("CHAMPIONSHIP: RACE", "MISTRZOSTWA: WYŚCIG"), c.round + 1, c.races),
        None if battle => tr("THE LAST CAR ON THE TABLE WINS", "WYGRYWA OSTATNI NA STOLE").into(),
        None => format!("{} {}", tr("YOUR BEST LAP", "TWOJE NAJLEPSZE OKRĄŻENIE"), clock(best)),
    };
    text(f, &note, w / 2.0, y + 350.0 * s, 24.0, color(0xBFE3FF, 1.0), Align::Center);
    text(f, keys, w / 2.0, y + 396.0 * s, 22.0, WHITE, Align::Center);
}

/// The end of a championship. `time` is for the confetti.
pub fn podium(v: &View, cup: &Cup, paint: &[usize], me: usize, names: &[String], keys: &str, time: f32) {
    let (f, s, w, h) = (&v.font, scale(), screen_width(), screen_height());
    draw_rectangle(0.0, 0.0, w, h, color(INK, 0.7));
    let order = cup.standings();
    for k in 0..90 {
        let (a, b, c) = (hash(k, 1), hash(k, 2), hash(k, 3));
        let y = ((a + time * (0.1 + 0.12 * b)).fract() * 1.1 - 0.05) * h;
        let x = c * w + (time * 2.0 + a * 6.0).sin() * 24.0 * s;
        draw_rectangle_ex(x, y, 13.0 * s, 8.0 * s, DrawRectangleParams { offset: vec2(0.5, 0.5), rotation: time * (2.0 + 4.0 * b) + a * 6.0, color: color(CAR_COLORS[k as usize % 4], 0.9) });
    }
    let winner = order[0];
    text(f, tr("CHAMPIONSHIP", "MISTRZOSTWA"), w / 2.0, h * 0.11, 34.0, color(0xBFE3FF, 1.0), Align::Center);
    text(f, &format!("{} {}!", names[winner], tr("IS THE CHAMPION", "Z PUCHAREM")), w / 2.0, h * 0.11 + 66.0 * s, 58.0, color(GOLD, 1.0), Align::Center);
    let floor = h * 0.8;
    // Second, first and third place, from left to right.
    for (k, x, tall, shade) in [(1, -1.0, 152.0, 0xB8C4D0), (0, 0.0, 200.0, 0xFFD23F), (2, 1.0, 112.0, 0xD08A4E)] {
        let i = order[k];
        let (x, bw, top) = (w / 2.0 + x * 230.0 * s, 216.0 * s, floor - tall * s);
        draw_rectangle(x - bw / 2.0, top, bw, tall * s, color(shade, 1.0));
        draw_rectangle(x - bw / 2.0, top, bw, 10.0 * s, color(0xFFFFFF, 0.45));
        draw_rectangle_lines(x - bw / 2.0, top, bw, tall * s, 6.0 * s, color(INK, 1.0));
        text(f, &format!("{}", k + 1), x, top + 62.0 * s, 56.0, WHITE, Align::Center);
        let hop = if k == 0 { (time * 5.0).sin().abs() * 14.0 * s } else { 0.0 };
        let d = vec2(52.0, 96.0) * s;
        draw_texture_ex(&v.cars[paint[i]], x - d.x / 2.0, top - d.y - 50.0 * s - hop, WHITE, DrawTextureParams { dest_size: Some(d), ..Default::default() });
        let c = if i == me { color(GOLD, 1.0) } else { WHITE };
        text(f, &names[i], x, top - 14.0 * s, 25.0, c, Align::Center);
        text(f, &format!("{} {}", cup.points[i], tr("PTS", "PKT")), x, floor - 14.0 * s, 24.0, WHITE, Align::Center);
    }
    let i = order[3];
    text(f, &format!("4.  {}   {} {}", names[i], cup.points[i], tr("PTS", "PKT")), w / 2.0, floor + 46.0 * s, 26.0, if i == me { color(GOLD, 1.0) } else { color(0xC4CBD6, 1.0) }, Align::Center);
    text(f, keys, w / 2.0, h - 30.0 * s, 24.0, WHITE, Align::Center);
}

/// News of what has just been earned; the last line sits at `y`, the others above it.
pub fn unlocked(v: &View, lines: &[String], y: f32) {
    for (k, l) in lines.iter().rev().enumerate() {
        text(&v.font, l, screen_width() / 2.0, y - k as f32 * 38.0 * scale(), 32.0, color(0x7CE35B, 1.0), Align::Center);
    }
}

/// Where news goes above the results of a race.
pub fn over_results() -> f32 { (screen_height() - 430.0 * scale()) / 2.0 - 24.0 * scale() }

fn padlock(cx: f32, cy: f32, s: f32) {
    draw_circle_lines(cx, cy - 14.0 * s, 19.0 * s, 8.0 * s, color(0xC4CBD6, 1.0));
    draw_rectangle(cx - 30.0 * s, cy - 10.0 * s, 60.0 * s, 46.0 * s, color(GOLD, 1.0));
    draw_circle(cx, cy + 8.0 * s, 7.0 * s, color(INK, 1.0));
    draw_rectangle(cx - 3.0 * s, cy + 8.0 * s, 6.0 * s, 16.0 * s, color(INK, 1.0));
}

pub enum Thumb<'a> { Map(&'a Track), Loading, Cup }

/// One choice in the map selector. `name` is "TITLE - SUBTITLE"; `locked` says what is still to be done.
pub struct Card<'a> {
    pub name: String,
    pub thumb: Thumb<'a>,
    pub won: bool,
    pub locked: Option<String>,
    /// The best lap against the clock, and whether it earned the medal.
    pub best: Option<(f32, bool)>,
}

/// Colours of the tables and of the floor, for small pictures of a map.
fn palette(theme: Theme) -> ([u32; 4], u32) {
    match theme {
        Theme::Kitchen => ([0xDDA25E, 0x8C5A3C, 0x86A9AE, 0xC98F63], 0x36424F),
        Theme::Desk => ([0x6B5347, 0x8FA27A, 0xB35C45, 0x86A9AE], 0x352D52),
        Theme::Bathroom => ([0xE4E1DC, 0xC3D2DC, 0xE8C7A8, 0xD9BE8C], 0x1E5A66),
        Theme::Garage => ([0xB98A56, 0x7C8995, 0xA8392F, 0x2F6B57], 0x35383D),
        Theme::Garden => ([0xB9B2A4, 0xA9825A, 0xC65B4B, 0x6E9A6A], 0x3F8E3C),
        Theme::Lounge => ([0x8C3F4E, 0x7A5236, 0xC9A56E, 0xD9D4CC], 0x4A372E),
        Theme::Playroom => ([0xC8504F, 0x7659B5, 0xD9A63A, 0x4E9A5A], 0x2B3B5E),
    }
}

/// Cards in a row of the map selector.
pub const COLUMNS: usize = 4;

pub fn maps(v: &View, cards: &[Card], selected: usize, time: f32) {
    let (f, s, w, h) = (&v.font, scale(), screen_width(), screen_height());
    draw_rectangle(0.0, 0.0, w, h, color(INK, 0.74));
    text(f, tr("CHOOSE A MAP", "WYBIERZ MAPĘ"), w / 2.0, 72.0 * s, 54.0, color(GOLD, 1.0), Align::Center);
    let (cw, ch, gap, top) = (296.0 * s, 262.0 * s, 22.0 * s, 100.0 * s);
    for (i, c) in cards.iter().enumerate() {
        let (col, row) = (i % COLUMNS, i / COLUMNS);
        let in_row = (cards.len() - row * COLUMNS).min(COLUMNS) as f32;
        let x = w / 2.0 - (in_row * cw + (in_row - 1.0) * gap) / 2.0 + col as f32 * (cw + gap);
        let y = top + row as f32 * (ch + gap);
        let on = i == selected;
        draw_rectangle(x, y, cw, ch, color(if on { 0x2B3245 } else { INK }, 0.95));
        let (bx, by, bw, bh) = (x + 12.0 * s, y + 12.0 * s, cw - 24.0 * s, 170.0 * s);
        match c.thumb {
            Thumb::Map(t) => {
                let (tops, floor) = palette(t.theme);
                draw_rectangle(bx, by, bw, bh, color(floor, 1.0));
                let end = t.tables.iter().fold(Vec2::ZERO, |m, t| m.max(t.1));
                let k = ((bw - 16.0 * s) / end.x).min((bh - 16.0 * s) / end.y);
                let o = vec2(bx + (bw - end.x * k) / 2.0, by + (bh - end.y * k) / 2.0);
                for (j, (a, b)) in t.tables.iter().enumerate() {
                    draw_rectangle(o.x + a.x * k + 3.0 * s, o.y + a.y * k + 4.0 * s, (b.x - a.x) * k, (b.y - a.y) * k, Color::new(0.0, 0.0, 0.0, 0.3));
                    draw_rectangle(o.x + a.x * k, o.y + a.y * k, (b.x - a.x) * k, (b.y - a.y) * k, color(tops[j % 4], 1.0));
                }
                let n = t.center.len();
                for (width, col) in [(5.5, color(INK, 0.85)), (2.6, color(0xFFF8E8, 1.0))] {
                    for i in (0..n).step_by(4) {
                        let (a, b) = (o + t.center[i] * k, o + t.center[(i + 4) % n] * k);
                        draw_line(a.x, a.y, b.x, b.y, width * s, col);
                    }
                }
                let p = o + t.center[0] * k;
                draw_circle(p.x, p.y, 5.5 * s, color(INK, 1.0));
                draw_circle(p.x, p.y, 3.5 * s, color(0xFF5A4D, 1.0));
            }
            Thumb::Loading => {
                draw_rectangle(bx, by, bw, bh, color(0x10131A, 1.0));
                text(f, &".".repeat(1 + (time * 2.0) as usize % 3), bx + bw / 2.0, by + bh / 2.0, 40.0, WHITE, Align::Center);
            }
            Thumb::Cup => {
                draw_rectangle(bx, by, bw, bh, color(0x3A2F5E, 1.0));
                let (cx, cy) = (bx + bw / 2.0, by + bh / 2.0 - 8.0 * s + (time * 3.0).sin() * 3.0 * s);
                let gold = color(GOLD, 1.0);
                for side in [-1.0, 1.0] { draw_circle_lines(cx + side * 42.0 * s, cy - 22.0 * s, 20.0 * s, 7.0 * s, color(0xE0AA3E, 1.0)); }
                draw_rectangle(cx - 42.0 * s, cy - 52.0 * s, 84.0 * s, 44.0 * s, gold);
                draw_circle(cx, cy - 8.0 * s, 42.0 * s, gold);
                draw_rectangle(cx - 42.0 * s, cy - 58.0 * s, 84.0 * s, 8.0 * s, color(0xFFF1B8, 1.0));
                draw_rectangle(cx - 8.0 * s, cy + 30.0 * s, 16.0 * s, 22.0 * s, color(0xE0AA3E, 1.0));
                draw_rectangle(cx - 34.0 * s, cy + 50.0 * s, 68.0 * s, 14.0 * s, gold);
                text(f, "1", cx, cy + 8.0 * s, 44.0, WHITE, Align::Center);
            }
        }
        let (title, sub) = c.name.split_once(" - ").unwrap_or((&c.name, ""));
        if let Some(why) = &c.locked {
            draw_rectangle(bx, by, bw, bh, color(INK, 0.78));
            padlock(bx + bw / 2.0, by + bh / 2.0, s);
            text(f, title, x + cw / 2.0, y + 214.0 * s, 26.0, color(0x9AA3B2, 1.0), Align::Center);
            text(f, why, x + cw / 2.0, y + 242.0 * s, 14.5, color(0xFF8A7A, 1.0), Align::Center);
        } else {
            text(f, title, x + cw / 2.0, y + 214.0 * s, 26.0, if on { color(GOLD, 1.0) } else { WHITE }, Align::Center);
            text(f, sub, x + cw / 2.0, y + 242.0 * s, 17.0, color(0xBFE3FF, 1.0), Align::Center);
        }
        if let (Some((best, medal)), None) = (c.best, &c.locked) {
            draw_rectangle(bx, by + bh - 26.0 * s, bw, 26.0 * s, color(INK, 0.72));
            text(f, &format!("{} {}", tr("BEST LAP", "REKORD"), clock(best)), bx + 8.0 * s, by + bh - 7.0 * s, 16.0, if medal { color(GOLD, 1.0) } else { WHITE }, Align::Left);
            if medal { text(f, tr("MEDAL", "MEDAL"), bx + bw - 8.0 * s, by + bh - 7.0 * s, 16.0, color(GOLD, 1.0), Align::Right); }
        }
        if c.won {
            // A medal for a race won here.
            let (mx, my) = (bx + bw - 24.0 * s, by + 26.0 * s);
            draw_circle(mx, my, 19.0 * s, color(INK, 1.0));
            draw_circle(mx, my, 15.0 * s, color(GOLD, 1.0));
            text(f, "1", mx, my + 8.0 * s, 22.0, WHITE, Align::Center);
        }
        let pulse = if on { 6.0 + (time * 6.0).sin() } else { 3.0 };
        draw_rectangle_lines(x, y, cw, ch, pulse * s, if on { color(GOLD, 1.0) } else { color(0x4A5266, 1.0) });
    }
    text(f, tr("ARROWS  CHOOSE     ENTER  OK     ESC  BACK", "STRZAŁKI  WYBÓR     ENTER  OK     ESC  WRÓĆ"), w / 2.0, h - 26.0 * s, 22.0, WHITE, Align::Center);
}

fn level_name(level: Difficulty) -> &'static str {
    match level { Difficulty::Easy => tr("EASY", "ŁATWY"), Difficulty::Normal => tr("NORMAL", "NORMALNY"), Difficulty::Hard => tr("HARD", "TRUDNY") }
}

fn rules(level: Difficulty, laps: usize) -> String {
    format!("{}: {}     {}: {laps}", tr("DIFFICULTY", "POZIOM"), level_name(level), tr("LAPS", "OKRĄŻENIA"))
}

/// What the menu shows besides the choices themselves.
pub struct Menu {
    /// Which cars can be chosen.
    pub open: [bool; PAINTS],
    /// Something still to be earned, and how.
    pub goal: Option<String>,
    /// Whether the mirror is on, once it has been earned.
    pub mirror: Option<bool>,
}

fn car_note(paint: usize) -> &'static str {
    match paint {
        5 => tr(" - FAST BUT LOOSE", " - SZYBKIE, ALE ŚLISKIE"),
        6 => tr(" - SHRUGS OFF MUD", " - BŁOTO MU NIESTRASZNE"),
        7 => tr(" - GOOD AT EVERYTHING", " - DOBRE WE WSZYSTKIM"),
        _ => "",
    }
}

#[allow(clippy::too_many_arguments)]
pub fn menu(v: &View, track: &str, name: &str, chosen: usize, level: Difficulty, laps: usize, time: f32, more: &Menu) {
    let (f, s, w, h) = (&v.font, scale(), screen_width(), screen_height());
    draw_rectangle(0.0, 0.0, w, h, color(INK, 0.45));
    text(f, "ON TABLE", w / 2.0, h * 0.25, 130.0, color(GOLD, 1.0), Align::Center);
    text(f, track, w / 2.0, h * 0.25 + 46.0 * s, 28.0, WHITE, Align::Center);
    for i in 0..PAINTS {
        let x = w / 2.0 + (i as f32 - (PAINTS - 1) as f32 / 2.0) * 96.0 * s;
        let big = if i == chosen { 1.35 + 0.05 * (time * 6.0).sin() } else { 0.85 };
        let d = vec2(52.0, 96.0) * s * big;
        let shade = if more.open[i] { WHITE } else { Color::new(0.16, 0.18, 0.24, 0.9) };
        draw_texture_ex(&v.cars[i], x - d.x / 2.0 + 5.0 * s, h * 0.5 - d.y / 2.0 + 7.0 * s, Color::new(0.0, 0.0, 0.0, 0.4), DrawTextureParams { dest_size: Some(d), ..Default::default() });
        draw_texture_ex(&v.cars[i], x - d.x / 2.0, h * 0.5 - d.y / 2.0, shade, DrawTextureParams { dest_size: Some(d), ..Default::default() });
        if !more.open[i] { padlock(x, h * 0.5, s * 0.5); }
    }
    text(f, &format!("{}: {name}", tr("DRIVER", "KIEROWCA")), w / 2.0, h * 0.25 + 92.0 * s, 28.0, color(0xBFE3FF, 1.0), Align::Center);
    text(f, &format!("{}{}", car_name(chosen), car_note(chosen)), w / 2.0, h * 0.5 + 104.0 * s, 32.0, color(CAR_COLORS[chosen], 1.0), Align::Center);
    text(f, &rules(level, laps), w / 2.0, h * 0.5 + 148.0 * s, 32.0, WHITE, Align::Center);
    text(f, tr("ENTER  RACE     2  TWO PLAYERS     C  TIME TRIAL     B  BATTLE     G  NETWORK GAME", "ENTER  WYŚCIG     2  DWÓCH GRACZY     C  JAZDA NA CZAS     B  BITWA     G  GRA SIECIOWA"), w / 2.0, h * 0.5 + 196.0 * s, 32.0, color(0x7CE35B, 1.0), Align::Center);
    if let Some(g) = &more.goal { text(f, &format!("{}  {g}", tr("TO UNLOCK:", "DO ZDOBYCIA:")), w / 2.0, h - 96.0 * s, 19.0, color(0xFFC9A8, 1.0), Align::Center); }
    let mirror = match more.mirror { Some(true) => tr("     X  MIRROR: ON", "     X  LUSTRO: TAK"), Some(false) => tr("     X  MIRROR: OFF", "     X  LUSTRO: NIE"), None => "" };
    text(f, &format!("{}{mirror}{}", tr("TAB  MAPS     N  NAME     LEFT / RIGHT  CAR     UP / DOWN  DIFFICULTY     L  LAPS     V  BATTLE FOR TWO", "TAB  MAPY     N  IMIĘ     LEWO / PRAWO  AUTO     GÓRA / DÓŁ  POZIOM     L  OKRĄŻENIA     V  BITWA DLA DWÓCH"), tr("     T  PO POLSKU", "     T  ENGLISH")), w / 2.0, h - 60.0 * s, 20.0, WHITE, Align::Center);
    text(f, tr(
        "DRIVE  ARROWS OR WASD     HOP  SPACE     BONUS  E     BACK ON TRACK  R     MUSIC  M     FULLSCREEN  F     QUIT  ESC",
        "JAZDA  STRZAŁKI LUB WASD     SKOK  SPACJA     BONUS  E     POWRÓT NA TRASĘ  R     MUZYKA  M     PEŁNY EKRAN  F     WYJŚCIE  ESC",
    ), w / 2.0, h - 28.0 * s, 17.0, WHITE, Align::Center);
}

/// Choosing whether to host a network game or join one.
pub fn online(v: &View, games: &[Found], selected: usize, address: &str, note: &str, time: f32) {
    let (f, s, w, h) = (&v.font, scale(), screen_width(), screen_height());
    draw_rectangle(0.0, 0.0, w, h, color(INK, 0.6));
    text(f, tr("NETWORK GAME", "GRA SIECIOWA"), w / 2.0, h * 0.16, 64.0, color(GOLD, 1.0), Align::Center);
    let (pw, x) = (760.0 * s, (w - 760.0 * s) / 2.0);
    let top = h * 0.22;
    panel(x, top, pw, 250.0 * s);
    text(f, tr("GAMES ON YOUR NETWORK", "GRY W TWOJEJ SIECI"), w / 2.0, top + 36.0 * s, 22.0, color(0xBFE3FF, 1.0), Align::Center);
    if games.is_empty() {
        let dots = ".".repeat(1 + (time * 2.0) as usize % 3);
        text(f, &format!("{}{dots}", tr("LOOKING", "SZUKAM")), w / 2.0, top + 130.0 * s, 30.0, WHITE, Align::Center);
    }
    for (i, g) in games.iter().enumerate() {
        let y = top + (78.0 + i as f32 * 38.0) * s;
        let on = i == selected && address.is_empty();
        if on { draw_rectangle(x + 16.0 * s, y - 27.0 * s, pw - 32.0 * s, 36.0 * s, color(GOLD, 0.25)); }
        let c = if on { color(GOLD, 1.0) } else { WHITE };
        text(f, if g.name.is_empty() { "?" } else { &g.name }, x + 36.0 * s, y, 28.0, c, Align::Left);
        text(f, &format!("{}     {}/4", g.addr.ip(), g.people), x + pw - 36.0 * s, y, 24.0, c, Align::Right);
    }
    let y = top + 296.0 * s;
    text(f, tr("OR TYPE THE HOST'S ADDRESS:", "ALBO WPISZ ADRES GOSPODARZA:"), w / 2.0, y, 22.0, color(0xBFE3FF, 1.0), Align::Center);
    let cursor = if (time * 2.5) as i32 % 2 == 0 { "_" } else { " " };
    text(f, &format!("{address}{cursor}"), w / 2.0, y + 46.0 * s, 36.0, WHITE, Align::Center);
    text(f, note, w / 2.0, y + 96.0 * s, 26.0, color(0xFF8A7A, 1.0), Align::Center);
    text(f, tr("F2  HOST A GAME     ENTER  JOIN     UP / DOWN  CHOOSE     ESC  MENU", "F2  ZAŁÓŻ GRĘ     ENTER  DOŁĄCZ     GÓRA / DÓŁ  WYBÓR     ESC  MENU"), w / 2.0, h - 36.0 * s, 24.0, WHITE, Align::Center);
}

/// Waiting for everyone before a network race. `address` is given to the host only.
pub fn lobby(v: &View, seats: &[Seat], names: &[String], me: usize, laps: usize, map: &str, host: Option<(Difficulty, &str)>) {
    let (f, s, w, h) = (&v.font, scale(), screen_width(), screen_height());
    draw_rectangle(0.0, 0.0, w, h, color(INK, 0.6));
    text(f, tr("ON THE START LINE", "NA STARCIE"), w / 2.0, h * 0.17, 64.0, color(GOLD, 1.0), Align::Center);
    text(f, map, w / 2.0, h * 0.17 + 34.0 * s, 24.0, WHITE, Align::Center);
    let (pw, x, top) = (640.0 * s, (w - 640.0 * s) / 2.0, h * 0.25);
    panel(x, top, pw, 264.0 * s);
    for (k, i) in (0..seats.len()).rev().enumerate() {
        let y = top + (54.0 + k as f32 * 56.0) * s;
        let c = if i == me { color(GOLD, 1.0) } else if seats[i].human { WHITE } else { color(0x9AA3B2, 1.0) };
        let d = vec2(26.0, 48.0) * s;
        draw_texture_ex(&v.cars[seats[i].paint], x + 56.0 * s - d.x / 2.0, y - 10.0 * s - d.y / 2.0, WHITE, DrawTextureParams { dest_size: Some(d), rotation: std::f32::consts::FRAC_PI_2, ..Default::default() });
        text(f, &names[i], x + 112.0 * s, y, 30.0, c, Align::Left);
        let role = if k == 0 { tr("HOST", "GOSPODARZ") } else if seats[i].human { tr("PLAYER", "GRACZ") } else { tr("COMPUTER", "KOMPUTER") };
        text(f, role, x + pw - 36.0 * s, y, 22.0, c, Align::Right);
    }
    let y = top + 316.0 * s;
    match host {
        Some((level, address)) => {
            text(f, &rules(level, laps), w / 2.0, y, 30.0, WHITE, Align::Center);
            text(f, &format!("{}: {address}", tr("YOUR ADDRESS", "TWÓJ ADRES")), w / 2.0, y + 44.0 * s, 26.0, color(0xBFE3FF, 1.0), Align::Center);
            text(f, tr("ENTER  START", "ENTER  START"), w / 2.0, y + 100.0 * s, 40.0, color(0x7CE35B, 1.0), Align::Center);
            text(f, tr("TAB  MAPS     LEFT / RIGHT  CAR     UP / DOWN  DIFFICULTY     L  LAPS     ESC  CLOSE THE GAME", "TAB  MAPY     LEWO / PRAWO  AUTO     GÓRA / DÓŁ  POZIOM     L  OKRĄŻENIA     ESC  ZAMKNIJ GRĘ"), w / 2.0, h - 36.0 * s, 22.0, WHITE, Align::Center);
        }
        None => {
            text(f, &format!("{}: {laps}", tr("LAPS", "OKRĄŻENIA")), w / 2.0, y, 30.0, WHITE, Align::Center);
            text(f, tr("WAITING FOR THE HOST TO START", "CZEKAMY, AŻ GOSPODARZ ZACZNIE"), w / 2.0, y + 64.0 * s, 32.0, color(0x7CE35B, 1.0), Align::Center);
            text(f, tr("LEFT / RIGHT  CAR     ESC  LEAVE", "LEWO / PRAWO  AUTO     ESC  WYJDŹ"), w / 2.0, h - 36.0 * s, 22.0, WHITE, Align::Center);
        }
    }
}

pub fn enter_name(v: &View, name: &str, time: f32) {
    let (f, s, w, h) = (&v.font, scale(), screen_width(), screen_height());
    draw_rectangle(0.0, 0.0, w, h, color(INK, 0.6));
    text(f, tr("WHO IS DRIVING?", "KTO PROWADZI?"), w / 2.0, h * 0.34, 60.0, color(GOLD, 1.0), Align::Center);
    let (pw, ph) = (640.0 * s, 104.0 * s);
    panel((w - pw) / 2.0, h * 0.42, pw, ph);
    text(f, name, w / 2.0, h * 0.42 + 72.0 * s, 56.0, WHITE, Align::Center);
    if (time * 2.5) as i32 % 2 == 0 {
        let (px, zoom) = font_size(56.0 * s);
        let end = w / 2.0 + measure_text(name, Some(f), px, zoom).width / 2.0 + 6.0 * s;
        draw_rectangle(end, h * 0.42 + 26.0 * s, 5.0 * s, 52.0 * s, color(GOLD, 1.0));
    }
    text(f, tr("TYPE YOUR NAME     ENTER  SAVE     ESC  CANCEL", "WPISZ IMIĘ     ENTER  ZAPISZ     ESC  ANULUJ"), w / 2.0, h * 0.42 + 160.0 * s, 24.0, WHITE, Align::Center);
}

pub const TAG_SIZE: u16 = 30;

/// Name tag over a car, in world units.
pub fn name_tag(font: &Font, name: &str, x: f32, y: f32, zoom: f32, paint: u32) {
    let width = measure_text(name, Some(font), TAG_SIZE, zoom).width;
    for k in 0..9 {
        let (d, c) = if k < 8 { (Vec2::from_angle(k as f32 * 0.785) * 2.5 * zoom, color(INK, 0.95)) } else { (Vec2::ZERO, color(paint, 1.0).into_light()) };
        draw_text_ex(name, x - width / 2.0 + d.x, y + d.y, TextParams { font: Some(font), font_size: TAG_SIZE, font_scale: zoom, color: c, ..Default::default() });
    }
}

trait Light { fn into_light(self) -> Color; }
impl Light for Color {
    /// Paler, so that dark car colours can be read too.
    fn into_light(self) -> Color { Color::new(self.r * 0.6 + 0.4, self.g * 0.6 + 0.4, self.b * 0.6 + 0.4, self.a) }
}

/// A network race goes on behind this, so it is not called a pause there.
pub fn paused(v: &View, online: bool, keys: &str) {
    let (f, s, w, h) = (&v.font, scale(), screen_width(), screen_height());
    draw_rectangle(0.0, 0.0, w, h, color(INK, 0.6));
    let title = if online { tr("LEAVE THE RACE?", "KOŃCZYMY WYŚCIG?") } else { tr("PAUSED", "PAUZA") };
    text(f, title, w / 2.0, h * 0.42, 88.0, color(GOLD, 1.0), Align::Center);
    text(f, keys, w / 2.0, h * 0.42 + 70.0 * s, 28.0, WHITE, Align::Center);
}

pub fn loading(font: &Font) {
    clear_background(color(INK, 1.0));
    text(font, tr("SETTING THE TABLE...", "NAKRYWAM DO STOŁU..."), screen_width() / 2.0, screen_height() / 2.0, 48.0, color(GOLD, 1.0), Align::Center);
}
