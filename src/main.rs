// No black console window behind the game on Windows.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod audio;
mod gfx;
mod lang;

use audio::Sfx;
use gfx::{effects::Effects, hud, paint::Picture, view::{car_name, paint_map, Art, Look, View}};
use lang::tr;
use macroquad::miniquad::conf::Icon;
use macroquad::prelude::*;
use on_table::cup::Cup;
use on_table::ghost::{Frame, Ghost, Recorder};
use on_table::net::{self, Client, Finder, Host, Refusal, Seat, Status, HOST_SLOT, PAINTS, PORT};
use on_table::profile;
use on_table::progress::{Progress, Reward, CAR_GOAL, CHAMPION, RACER, TRUCK};
use on_table::sim::{car::PLAIN, race::{CARS, COUNTDOWN, DEFAULT_LAPS, MAX_LAPS}, Difficulty, Event, Input, Item, Phase, Race, Track, Tune, DT};
use on_table::tracks::{ARENAS, MAPS};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc;

/// Alone, the player starts at the back of the grid.
const BACK: usize = CARS - 1;

enum Screen { Menu, Name, Online, Lobby, Race, Paused, Podium, /// Choosing a map; true if we came from the lobby.
    Maps(bool) }

/// What is being played on this computer.
#[derive(Clone, Copy, PartialEq)]
enum Mode { Race, /// Two people share the keyboard and the window.
    Duo, /// One car against the clock.
    Trial }

/// The connection to other players, if any.
enum Link { Alone, Host(Host), Guest(Client) }

/// A map ready to race on, or still being painted on another thread.
enum Place { Ready(Rc<Track>, View), Coming(mpsc::Receiver<(Track, Vec<Picture>)>), InUse }

fn prepare(map: usize) -> Place {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        // After the maps come the tables for battles.
        let track = if map < MAPS.len() { (MAPS[map].build)() } else { (ARENAS[map - MAPS.len()].build)() };
        let pictures = paint_map(&track);
        let _ = tx.send((track, pictures));
    });
    Place::Coming(rx)
}

impl Place {
    /// Waits for the painting to finish if it has not yet.
    fn open(self, art: &Art) -> (Rc<Track>, View) {
        match self {
            Place::Ready(t, v) => (t, v),
            Place::Coming(rx) => {
                let (track, pictures) = rx.recv().expect("map painting");
                let view = View::new(&track, &pictures, art);
                (Rc::new(track), view)
            }
            Place::InUse => unreachable!("the map in use is not opened again"),
        }
    }
}

struct Game {
    art: Art,
    places: Vec<Place>,
    /// Which of `MAPS` is on screen.
    map: usize,
    track: Rc<Track>,
    view: View,
    /// Points so far, if a championship is chosen instead of a single map.
    cup: Option<Cup>,
    /// What has been achieved, and where that is remembered.
    progress: Progress,
    progress_file: Option<PathBuf>,
    /// What the race on screen has unlocked.
    news: Vec<Reward>,
    mode: Mode,
    /// A fight instead of a race: which table it is on, and the map to go back to afterwards.
    battle: bool,
    arena: usize,
    home: usize,
    /// Left and right swapped, for those who know the maps too well.
    mirror: bool,
    /// The best lap against the clock on each map, the folder they are kept in, and the lap being driven.
    ghosts: Vec<Option<Ghost>>,
    ghost_dir: Option<PathBuf>,
    recorder: Recorder,
    /// The lap just finished against the clock, its distance to the record before it, and when it ended.
    lap_note: Option<(f32, Option<f32>, f32)>,
    race: Race,
    fx: Effects,
    /// Who drives each car on the grid.
    seats: Vec<Seat>,
    /// Our own car.
    me: usize,
    chosen: usize,
    /// The player's name; empty until one is given.
    name: String,
    level: Difficulty,
    laps: usize,
    link: Link,
    /// Number of the network race on screen, 0 for none.
    race_no: u32,
    left_over: f32,
    /// Keys pressed since the last step of the race, for each of the two people at the keyboard.
    latch: [Input; 2],
}

impl Game {
    fn new(art: Art) -> Game {
        // The first map is needed now; the others can be finished while the menu is up.
        let (track, view) = prepare(0).open(&art);
        let places = (0..MAPS.len() + ARENAS.len()).map(|i| if i == 0 { Place::InUse } else { prepare(i) }).collect();
        let race = Race::new(track.clone(), None, Difficulty::Normal, DEFAULT_LAPS, 7);
        let fx = Effects::new(&track);
        let mut g = Game {
            art, places, map: 0, cup: None, progress: Progress::default(), progress_file: None, news: vec![], mode: Mode::Race, battle: false, arena: 0, home: 0, mirror: false, ghosts: vec![None; MAPS.len()], ghost_dir: None, recorder: Recorder::default(), lap_note: None, track, view, race, fx, seats: vec![], me: BACK, chosen: 0, name: String::new(), level: Difficulty::Normal, laps: DEFAULT_LAPS,
            link: Link::Alone, race_no: 0, left_over: 0.0, latch: [Input::default(); 2],
        };
        g.restart(false);
        g
    }

    /// Changes the map. Set up a race afterwards.
    fn set_map(&mut self, map: usize) {
        if map == self.map { return; }
        let (track, view) = std::mem::replace(&mut self.places[map], Place::InUse).open(&self.art);
        let old = Place::Ready(std::mem::replace(&mut self.track, track), std::mem::replace(&mut self.view, view));
        self.places[self.map] = old;
        self.map = map;
    }

    fn map_name(&self) -> &'static str { let n = if self.map < MAPS.len() { MAPS[self.map].name } else { ARENAS[self.map - MAPS.len()].name }; tr(n.0, n.1) }

    /// Starts a fight for one or two people on the next table.
    fn start_battle(&mut self, mode: Mode) {
        if !self.battle { self.home = self.map; }
        self.battle = true;
        self.set_map(MAPS.len() + self.arena);
        self.mode = mode;
        self.restart(true);
    }

    /// What Enter in the menu or the lobby would start.
    fn title(&self) -> String {
        match &self.cup { Some(c) => format!("{} - {}: {}", tr("CHAMPIONSHIP", "MISTRZOSTWA"), tr("MAPS", "MAPY"), c.races), None => self.map_name().into() }
    }

    /// Number of maps that can be chosen.
    fn open(&self) -> usize { self.progress.open() }

    /// Place in the map selector: the maps, then the championship.
    fn choice(&self) -> usize { if self.cup.is_some() { MAPS.len() } else { self.map } }

    fn pick(&mut self, choice: usize) {
        self.cup = (choice >= MAPS.len()).then(|| Cup::new(self.open()));
        self.set_map(if choice < MAPS.len() { choice } else { 0 });
        self.restart(false);
        self.tell_guests();
    }

    /// Takes over one map that has been painted in the meantime.
    fn settle(&mut self) {
        for i in 0..self.places.len() {
            let Place::Coming(rx) = &self.places[i] else { continue };
            if let Ok((track, pictures)) = rx.try_recv() {
                let view = View::new(&track, &pictures, &self.art);
                self.places[i] = Place::Ready(Rc::new(track), view);
                return;
            }
        }
    }

    fn hard(&self) -> bool { self.level == Difficulty::Hard && !matches!(self.link, Link::Guest(_)) }

    fn keep(&mut self, got: Vec<Reward>) {
        self.news.extend(got);
        save(&self.progress_file, &self.progress.text());
    }

    fn news_lines(&self) -> Vec<String> {
        self.news.iter().map(|r| match *r {
            Reward::Map(m) => format!("{}: {}", tr("NEW MAP UNLOCKED", "NOWA MAPA ODBLOKOWANA"), tr(MAPS[m].name.0, MAPS[m].name.1)),
            Reward::Car(c) => format!("{}: {}", tr("NEW CAR UNLOCKED", "NOWE AUTO ODBLOKOWANE"), car_name(c)),
            Reward::Mirror => tr("MIRROR MODE UNLOCKED: X IN THE MENU", "TRYB LUSTRZANY ODBLOKOWANY: X W MENU").into(),
        }).collect()
    }

    /// Everything still to be earned, and how.
    fn goals(&self) -> Vec<String> {
        let p = &self.progress;
        let mut g = vec![];
        if p.open() < MAPS.len() {
            let n = MAPS[p.open()].name;
            g.push(format!("{}: {}", tr(n.0, n.1).split(" - ").next().unwrap_or(""), tr("WIN A RACE ON EVERY MAP BEFORE IT", "WYGRAJ WYŚCIG NA KAŻDEJ WCZEŚNIEJSZEJ MAPIE")));
        }
        if !p.car(RACER) { g.push(format!("{}: {} ({}/{CAR_GOAL})", car_name(RACER), tr("WIN ON 3 MAPS AT THE HARD LEVEL", "WYGRAJ NA 3 MAPACH NA POZIOMIE TRUDNYM"), p.hard_wins())); }
        if !p.car(TRUCK) { g.push(format!("{}: {} ({}/{CAR_GOAL})", car_name(TRUCK), tr("WIN 3 MEDALS AGAINST THE CLOCK", "ZDOBĄDŹ 3 MEDALE W JEŹDZIE NA CZAS"), p.medals())); }
        if !p.car(CHAMPION) { g.push(format!("{}: {}", car_name(CHAMPION), tr("WIN THE CHAMPIONSHIP AT THE HARD LEVEL", "WYGRAJ MISTRZOSTWA NA POZIOMIE TRUDNYM"))); }
        if !p.mirror() { g.push(format!("{}: {}", tr("MIRROR MODE", "TRYB LUSTRZANY"), tr("WIN THE CHAMPIONSHIP", "WYGRAJ MISTRZOSTWA"))); }
        g
    }

    fn draw_menu(&self, time: f32) {
        let name = self.names().last().cloned().unwrap_or_default();
        let goals = self.goals();
        let goal = (!goals.is_empty()).then(|| goals[(time / 4.0) as usize % goals.len()].clone());
        let more = hud::Menu { open: std::array::from_fn(|c| self.progress.car(c)), goal, mirror: self.progress.mirror().then_some(self.mirror) };
        hud::menu(&self.view, &self.title(), &name, self.chosen, self.level, self.laps, time, &more);
    }

    fn draw_maps(&self, selected: usize, time: f32) {
        let open = self.open();
        let mut cards: Vec<hud::Card> = MAPS.iter().enumerate().map(|(i, m)| {
            let track = match &self.places[i] { Place::Ready(t, _) => Some(&**t), Place::InUse => Some(&*self.track), Place::Coming(_) => None };
            let won = (0..i).filter(|&k| self.progress.won(k)).count();
            hud::Card {
                name: tr(m.name.0, m.name.1).into(), thumb: track.map_or(hud::Thumb::Loading, hud::Thumb::Map), won: self.progress.won(i),
                locked: (i >= open).then(|| format!("{} {won}/{i}", tr("WIN ON THE MAPS BEFORE IT:", "WYGRAJ NA WCZEŚNIEJSZYCH:"))),
                best: self.ghosts[i].as_ref().map(|g| (g.time, self.progress.medal(i))),
            }
        }).collect();
        cards.push(hud::Card { name: format!("{} - {}: {open}", tr("CHAMPIONSHIP", "MISTRZOSTWA"), tr("MAPS", "MAPY")), thumb: hud::Thumb::Cup, won: self.progress.mirror(), locked: None, best: None });
        hud::maps(&self.view, &cards, selected, time);
    }

    /// Ends whatever is being raced. A championship begun again starts from nothing.
    fn stop(&mut self) {
        if self.battle {
            self.battle = false;
            self.arena = (self.arena + 1) % ARENAS.len();
            self.set_map(self.home);
        }
        if self.cup.is_some() { self.cup = Some(Cup::new(self.open())); self.set_map(0); }
        self.restart(false);
        self.tell_guests();
    }

    /// Hands our choices to the host's side of the connection, which passes them on.
    fn tell_guests(&mut self) {
        if let Link::Host(h) = &mut self.link { (h.paint, h.laps, h.map, h.cup) = (self.chosen, self.laps, self.map, self.cup.clone()); }
    }

    /// After a race: the same again, or the next race of the championship, or the podium.
    fn go_on(&mut self) -> Screen {
        if self.battle {
            self.arena = (self.arena + 1) % ARENAS.len();
            self.start_battle(self.mode);
            return Screen::Race;
        }
        if let Some(c) = &mut self.cup {
            c.count(&self.race.order());
            if c.done() {
                self.tell_guests();
                self.fanfare();
                return Screen::Podium;
            }
            let map = c.round;
            self.set_map(map);
        }
        if self.online() { self.host_start(); } else { self.restart(true); }
        Screen::Race
    }

    /// The championship is over: a tune, and a prize for the winner.
    fn fanfare(&mut self) {
        let won = self.cup.as_ref().is_some_and(|c| c.standings()[0] == self.me);
        audio::play(if won { Sfx::Win } else { Sfx::Lap }, 1.0);
        if won {
            let got = self.progress.cup_won(self.hard());
            self.keep(got);
        }
    }

    /// In a championship every person's result counts, so the host waits for them, but not for ever.
    fn may_go_on(&self) -> bool {
        if self.battle { return true; }
        let Some(mine) = self.race.cars[self.me].finished else { return false };
        self.cup.is_none() || self.race.time - mine > 30.0 || (0..CARS).all(|i| !self.seats[i].human || self.race.cars[i].finished.is_some())
    }

    fn begin(&mut self, race: Race) {
        self.race = race;
        self.fx = Effects::new(&self.track);
        self.left_over = 0.0;
        self.latch = [Input::default(); 2];
        self.news.clear();
        self.recorder.clear();
        self.lap_note = None;
        self.view.snap(self.race.cars[self.me].pos);
    }

    fn race(&self, player: Option<usize>, laps: usize) -> Race {
        let seed = (macroquad::miniquad::date::now() * 1000.0) as u64 as u32;
        if self.battle { Race::battle(self.track.clone(), player, self.level, seed) } else { Race::new(self.track.clone(), player, self.level, laps, seed) }
    }

    /// Sets up a race on this computer only; without a player it is the show behind the menus.
    fn restart(&mut self, playing: bool) {
        self.race_no = 0;
        if !playing { self.mode = Mode::Race; }
        if self.mode == Mode::Trial {
            self.me = 0;
            self.begin(Race::alone(self.track.clone(), self.level));
        } else {
            self.me = BACK;
            self.begin(self.race(playing.then_some(BACK), self.laps));
            if self.mode == Mode::Duo { self.race.second = Some(BACK - 1); }
            if !playing { self.race.clock = COUNTDOWN; }
        }
        self.recolor();
    }

    /// Gives the computer drivers the colours the players did not pick.
    fn recolor(&mut self) {
        let me = Seat { human: true, name: self.name.clone(), paint: self.chosen };
        if self.mode == Mode::Trial {
            self.seats = vec![me];
        } else {
            // The second player gets the next plain car.
            let second = (self.mode == Mode::Duo).then(|| if self.chosen < PLAIN { (self.chosen + 1) % PLAIN } else { 0 });
            let computers = (0..PLAIN).filter(|&c| c != self.chosen && Some(c) != second).take(BACK - second.is_some() as usize);
            self.seats = computers.map(|paint| Seat { human: false, name: String::new(), paint })
                .chain(second.map(|paint| Seat { human: true, name: tr("PLAYER 2", "GRACZ 2").into(), paint }))
                .chain([me])
                .collect();
        }
        self.tune();
    }

    /// Every car drives the way its kind does.
    fn tune(&mut self) {
        for (c, s) in self.race.cars.iter_mut().zip(&self.seats) { c.tune = Tune::of(s.paint); }
    }

    fn start_online(&mut self, race_no: u32, seats: Vec<Seat>, me: usize, laps: usize) {
        self.me = me;
        self.race_no = race_no;
        self.begin(self.race(Some(me), laps));
        // The host drives the computer's cars; guests only drive their own.
        let host = matches!(self.link, Link::Host(_));
        self.race.remote = (0..CARS).map(|i| i != me && (!host || seats[i].human)).collect();
        self.seats = seats;
        self.tune();
    }

    /// Exchanges news with the other players. Returns the screen to switch to, if the host moved everyone on.
    fn network(&mut self) -> Option<Screen> {
        let on = self.race_no > 0;
        match &mut self.link {
            Link::Alone => None,
            Link::Host(h) => { h.poll(on.then_some(&mut self.race)); None }
            Link::Guest(c) => {
                c.poll(on.then_some((self.race_no, &mut self.race)));
                if c.status == Status::Lost { return None; }
                let l = c.lobby.clone()?;
                self.cup = l.cup.clone();
                if l.race_no == self.race_no {
                    if l.race_no == 0 && l.map != self.map {
                        self.set_map(l.map);
                        self.restart(false);
                    }
                    if l.race_no > 0 && l.cup.is_some_and(|c| c.done()) { return Some(Screen::Podium); }
                    return None;
                }
                self.set_map(l.map);
                if l.race_no > 0 {
                    self.start_online(l.race_no, l.seats, l.slot, l.laps);
                    Some(Screen::Race)
                } else {
                    self.restart(false);
                    Some(Screen::Lobby)
                }
            }
        }
    }

    fn host_start(&mut self) {
        self.tell_guests();
        if let Link::Host(h) = &mut self.link {
            h.start();
            let (no, seats, laps) = (h.race_no(), h.seats(), h.laps);
            self.start_online(no, seats, HOST_SLOT, laps);
        }
    }

    /// Back to the lobby with everyone for a host, to the menu for others.
    fn quit_race(&mut self) -> Screen {
        if let Link::Host(h) = &mut self.link {
            h.back_to_lobby();
            self.stop();
            return Screen::Lobby;
        }
        self.leave();
        Screen::Menu
    }

    fn leave(&mut self) {
        self.link = Link::Alone;
        self.stop();
    }

    fn online(&self) -> bool { !matches!(self.link, Link::Alone) }

    fn names_of(&self, seats: &[Seat], me: usize) -> Vec<String> {
        seats.iter().enumerate().map(|(i, s)| {
            if !s.name.is_empty() { s.name.clone() }
            else if i == me { tr("YOU", "TY").into() }
            else { car_name(s.paint).into() }
        }).collect()
    }
    fn names(&self) -> Vec<String> { self.names_of(&self.seats, self.me) }
    fn paints(&self) -> Vec<usize> { self.seats.iter().map(|s| s.paint).collect() }

    /// True once everyone at this keyboard is home.
    fn finished(&self) -> bool {
        let home = |i: usize| self.race.cars[i].finished.is_some() || self.race.out(i);
        if self.battle && self.race.over() { return self.race.player.is_some(); }
        self.race.player.is_some() && home(self.me) && self.race.second.map_or(true, home)
    }

    fn advance(&mut self, dt: f32, inputs: [Input; 2]) {
        for (l, i) in self.latch.iter_mut().zip(inputs) { l.hop |= i.hop; l.item |= i.item; }
        self.left_over += dt.min(0.1);
        while self.left_over >= DT {
            self.left_over -= DT;
            let before = self.race.clock;
            let [mine, theirs] = [0, 1].map(|k| Input { hop: self.latch[k].hop, item: self.latch[k].item, ..inputs[k] });
            self.race.second_input = theirs;
            self.race.step(mine, DT);
            self.latch = [Input::default(); 2];
            if self.mode == Mode::Trial { self.record(); }
            self.sounds(before);
        }
        self.fx.update(&self.race, dt);
        let c = &self.race.cars[self.me];
        if self.race.player.is_some() {
            let input = inputs[0];
            let rev = if self.race.clock < COUNTDOWN { input.throttle.max(0.0) * 0.28 } else { c.speed() / 640.0 + if c.grounded { 0.0 } else { 0.06 } };
            let loud = if c.falling.is_some() { 0.2 } else { 0.6 + 0.4 * input.throttle.abs() };
            audio::engine(rev.min(1.3), loud, ((c.slip - 150.0) / 150.0).clamp(0.0, 1.0));
        } else {
            audio::engine(0.0, 0.0, 0.0);
        }
    }

    /// Against the clock: keeps the lap for the ghost and compares it with the record.
    fn record(&mut self) {
        if self.race.phase() != Phase::Racing { return; }
        let c = &self.race.cars[0];
        let now = Frame { pos: c.pos, heading: c.heading, z: c.z };
        if let (true, Some(&time)) = (self.race.events.contains(&(0, Event::Lap)), c.laps.last()) {
            let lap = self.recorder.finish(time, now);
            let old = self.ghosts[self.map].as_ref().map(|g| g.time);
            self.lap_note = Some((time, old.map(|o| time - o), self.race.time));
            self.news.clear();
            if old.map_or(true, |o| time < o) {
                if let Some(dir) = &self.ghost_dir {
                    if let Err(e) = profile::save(&dir.join(format!("ghost-{}.bin", MAPS[self.map].id)), lap.encode()) { eprintln!("Could not save the lap: {e}"); }
                }
                self.ghosts[self.map] = Some(lap);
                audio::play(Sfx::Win, 0.8);
            }
            if time <= MAPS[self.map].medal && !self.progress.medal(self.map) {
                let got = self.progress.medal_won(self.map);
                self.keep(got);
            }
        }
        self.recorder.step(DT, now);
    }

    fn sounds(&mut self, before: f32) {
        let playing = self.race.player.is_some();
        if playing && self.race.clock <= COUNTDOWN + DT {
            if self.race.clock >= COUNTDOWN && before < COUNTDOWN { audio::play(Sfx::Go, 0.9); }
            else if before == 0.0 || before.floor() != self.race.clock.floor() { audio::play(Sfx::Beep, 0.9); }
        }
        let won = playing && self.race.events.iter().any(|&(i, e)| i == self.me && e == Event::Finish) && self.race.position(self.me) == 1;
        if won && !self.battle {
            let got = self.progress.race_won(self.map, self.hard());
            self.keep(got);
        }
        for &(i, e) in &self.race.events {
            let mine = i == self.me || Some(i) == self.race.second;
            let pos = self.race.cars[i].pos;
            self.fx.event(pos, e, mine && playing);
            let near = if mine { 1.0 } else { 0.45 * (1.0 - pos.distance(self.race.cars[self.me].pos) / 900.0).max(0.0) };
            if !playing || near == 0.0 { continue; }
            match e {
                Event::Hop => audio::play(Sfx::Hop, 0.6 * near),
                Event::Spring => audio::play(Sfx::Spring, 0.9 * near),
                Event::Land => audio::play(Sfx::Land, 0.9 * near),
                Event::Hit(f) if f > 90.0 => audio::play(Sfx::Hit, (f / 350.0).min(1.0) * near),
                Event::Bump => audio::play(Sfx::Clang, 0.9 * near),
                Event::Splash(_) | Event::Use(Item::Oil) => audio::play(Sfx::Splash, 0.8 * near),
                Event::Boost | Event::Use(Item::Turbo) => audio::play(Sfx::Boost, 0.8 * near),
                Event::Fall => audio::play(Sfx::Fall, 0.8 * near),
                Event::Pickup(_) if mine => audio::play(Sfx::Pickup, 0.8),
                Event::Crate if !mine => audio::play(Sfx::Select, 0.4 * near),
                Event::Use(Item::Shield) | Event::Blocked => audio::play(Sfx::Shield, 0.8 * near),
                Event::Spin | Event::Slowed => audio::play(Sfx::Oops, 0.9 * near),
                Event::Use(Item::Rocket) => audio::play(Sfx::Rocket, 0.8 * near),
                Event::Use(Item::Shock) | Event::Warp(_) => audio::play(Sfx::Zap, 0.9 * near),
                Event::Out if mine => audio::play(Sfx::Lose, 1.0),
                Event::Out => audio::play(Sfx::Fall, 0.8),
                Event::Lap if mine => audio::play(Sfx::Lap, 0.8),
                Event::Finish if mine => audio::play(if self.race.position(i) == 1 { Sfx::Win } else { Sfx::Lose }, 1.0),
                _ => {}
            }
        }
    }

    fn draw(&mut self, dt: f32) {
        let names = self.names();
        let playing = self.race.player.is_some();
        // Our own name shows at the start; other people's all the time.
        let tags: Vec<Option<String>> = (0..self.seats.len()).map(|i| (playing && self.seats[i].human).then(|| names[i].clone())).collect();
        let paints = self.paints();
        let (mirror, blend) = (self.mirror && playing, self.left_over / DT);
        match self.race.second {
            Some(other) => {
                for (pane, focus) in [(0, self.me), (1, other)] {
                    let look = Look { pane, span: (pane as f32 * 0.5, 0.5), mirror, ghost: None };
                    self.view.draw(&self.race, &self.fx, &paints, focus, &tags, blend, dt, &look);
                }
                hud::divider();
            }
            None => {
                let lap = (self.mode == Mode::Trial).then(|| self.ghosts[self.map].as_ref()?.at(self.race.lap_time(0))).flatten();
                let look = Look { pane: 0, span: (0.0, 1.0), mirror, ghost: lap.map(|f| (f, self.chosen)) };
                self.view.draw(&self.race, &self.fx, &paints, self.me, &tags, blend, dt, &look);
            }
        }
    }

    fn draw_race(&self) {
        let (paints, names, mirror) = (self.paints(), self.names(), self.mirror);
        if self.mode == Mode::Trial {
            let last = self.lap_note.map(|(t, gap, at)| (t, gap, self.race.time - at)).filter(|n| n.2 < 5.0);
            let t = hud::Trial { map: self.map_name(), best: self.ghosts[self.map].as_ref().map(|g| g.time), medal: (MAPS[self.map].medal, self.progress.medal(self.map)), last };
            hud::trial(&self.view, &self.race, &paints, &t, mirror);
            if last.is_some() { hud::unlocked(&self.view, &self.news_lines(), screen_height() * 0.66); }
            return;
        }
        let stage = self.cup.as_ref().filter(|_| !self.battle).map(|c| format!("{}/{}   {}", c.round + 1, c.races, self.map_name()));
        match self.race.second {
            Some(other) => {
                let half = screen_width() / 2.0;
                let keys = (
                    tr("DRIVE  WASD     HOP  LEFT SHIFT     BONUS  E     BACK ON TRACK  Q", "JAZDA  WASD     SKOK  LEWY SHIFT     BONUS  E     NA TRASĘ  Q"),
                    tr("DRIVE  ARROWS     HOP  RIGHT SHIFT     BONUS  RIGHT CTRL     BACK ON TRACK  BACKSPACE", "JAZDA  STRZAŁKI     SKOK  PRAWY SHIFT     BONUS  PRAWY CTRL     NA TRASĘ  BACKSPACE"),
                );
                hud::race(&self.view, &self.race, &paints, self.me, &names, stage.as_deref(), hud::Pane { x: 0.0, w: half, mirror, item_key: "E", keys: Some(keys.0) });
                hud::race(&self.view, &self.race, &paints, other, &names, stage.as_deref(), hud::Pane { x: half, w: half, mirror, item_key: "CTRL", keys: Some(keys.1) });
            }
            None => hud::race(&self.view, &self.race, &paints, self.me, &names, stage.as_deref(), hud::Pane::whole(mirror)),
        }
    }

    fn draw_podium(&self, time: f32) {
        let keys = match self.link {
            Link::Alone => tr("ENTER  MENU", "ENTER  MENU"),
            Link::Host(_) => tr("ENTER  START LINE", "ENTER  POCZEKALNIA"),
            Link::Guest(_) => tr("WAITING FOR THE HOST     ESC  LEAVE", "CZEKAMY NA GOSPODARZA     ESC  WYJDŹ"),
        };
        if let Some(c) = &self.cup { hud::podium(&self.view, c, &self.paints(), self.me, &self.names(), keys, time); }
        hud::unlocked(&self.view, &self.news_lines(), screen_height() * 0.11 + 112.0 * hud::scale());
    }

    fn draw_results(&self) {
        let last = self.cup.as_ref().is_some_and(|c| c.round + 1 == c.races);
        let keys = match self.link {
            _ if self.battle => tr("ENTER  NEXT TABLE     ESC  MENU", "ENTER  NASTĘPNY STÓŁ     ESC  MENU"),
            Link::Host(_) if !self.may_go_on() => tr("WAITING FOR THE OTHERS     ESC  END THE CHAMPIONSHIP", "CZEKAMY NA POZOSTAŁYCH     ESC  ZAKOŃCZ MISTRZOSTWA"),
            Link::Alone | Link::Host(_) if last => tr("ENTER  PODIUM     ESC  END THE CHAMPIONSHIP", "ENTER  PODIUM     ESC  ZAKOŃCZ MISTRZOSTWA"),
            Link::Alone | Link::Host(_) if self.cup.is_some() => tr("ENTER  NEXT RACE     ESC  END THE CHAMPIONSHIP", "ENTER  NASTĘPNY WYŚCIG     ESC  ZAKOŃCZ MISTRZOSTWA"),
            Link::Alone => tr("ENTER  RACE AGAIN     ESC  MENU", "ENTER  JESZCZE RAZ     ESC  MENU"),
            Link::Host(_) => tr("ENTER  RACE AGAIN     ESC  START LINE", "ENTER  JESZCZE RAZ     ESC  POCZEKALNIA"),
            Link::Guest(_) => tr("WAITING FOR THE HOST     ESC  LEAVE", "CZEKAMY NA GOSPODARZA     ESC  WYJDŹ"),
        };
        hud::results(&self.view, &self.race, &self.paints(), self.me, &self.names(), self.cup.as_ref().filter(|_| !self.battle), keys);
        hud::unlocked(&self.view, &self.news_lines(), hud::over_results());
    }

    fn draw_lobby(&self, address: &str) {
        match &self.link {
            Link::Host(h) => {
                let seats = h.seats();
                hud::lobby(&self.view, &seats, &self.names_of(&seats, HOST_SLOT), HOST_SLOT, h.laps, &self.title(), Some((self.level, address)));
            }
            Link::Guest(c) => if let Some(l) = &c.lobby { hud::lobby(&self.view, &l.seats, &self.names_of(&l.seats, l.slot), l.slot, l.laps, &self.title(), None); },
            Link::Alone => {}
        }
    }
}

fn held(keys: &[KeyCode]) -> f32 { keys.iter().any(|&k| is_key_down(k)) as i32 as f32 }
fn pressed(keys: &[KeyCode]) -> bool { keys.iter().any(|&k| is_key_pressed(k)) }

/// What the people at the keyboard are doing: one with all the keys, or two with half each.
fn controls(two: bool, mirror: bool) -> [Input; 2] {
    use KeyCode::*;
    let turn = if mirror { -1.0 } else { 1.0 };
    let read = |up: &[KeyCode], down: &[KeyCode], left: &[KeyCode], right: &[KeyCode], hop: &[KeyCode], item: &[KeyCode]| Input {
        throttle: held(up) - held(down), steer: (held(right) - held(left)) * turn, hop: pressed(hop), item: pressed(item),
    };
    if two {
        [read(&[W], &[S], &[A], &[D], &[LeftShift, Space], &[E, LeftControl]), read(&[Up], &[Down], &[Left], &[Right], &[RightShift, Period], &[RightControl, Slash])]
    } else {
        [read(&[Up, W], &[Down, S], &[Left, A], &[Right, D], &[Space, LeftShift, RightShift], &[E, LeftControl, RightControl, Slash]), Input::default()]
    }
}

/// Left and right pick a car, up and down the difficulty, L the number of laps, the rules. True if anything changed.
fn choose(game: &mut Game, rules: bool) -> bool {
    use KeyCode::*;
    const ALL: [Difficulty; 3] = [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard];
    let old = (game.chosen, game.level, game.laps, game.map, game.cup.is_some());
    let step = pressed(&[Right, D]) as usize + (PAINTS - 1) * pressed(&[Left, A]) as usize;
    // Cars not yet earned are passed over.
    while step > 0 {
        game.chosen = (game.chosen + step) % PAINTS;
        if game.progress.car(game.chosen) { break; }
    }
    if rules {
        let level = pressed(&[Up, W]) as i32 - pressed(&[Down, S]) as i32;
        let i = ALL.iter().position(|&d| d == game.level).unwrap() as i32;
        game.level = ALL[(i + level).clamp(0, 2) as usize];
        if is_key_pressed(L) { game.laps = game.laps % MAX_LAPS + 1; }
    }
    let changed = old != (game.chosen, game.level, game.laps, game.map, game.cup.is_some());
    if changed { audio::play(Sfx::Select, 0.5); }
    changed
}

/// State of the screen for finding a game.
#[derive(Default)]
struct Search { finder: Option<Finder>, selected: usize, address: String, note: String, lookup: Option<mpsc::Receiver<Option<SocketAddr>>> }

impl Search {
    fn open(note: &str) -> Search { Search { finder: Finder::new(PORT).ok(), note: note.into(), ..Default::default() } }

    fn typing(&mut self) {
        let mut add = |c: char| if (c.is_ascii_alphanumeric() || ".:-".contains(c)) && self.address.len() < 60 { self.address.push(c); };
        let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        while let Some(c) = get_char_pressed() { if !ctrl { add(c); } }
        if ctrl && is_key_pressed(KeyCode::V) {
            if let Some(t) = macroquad::miniquad::window::clipboard_get() { t.trim().chars().for_each(&mut add); }
        }
        if is_key_pressed(KeyCode::Backspace) { self.address.pop(); }
    }
}

fn refusal(r: Refusal) -> &'static str {
    match r {
        Refusal::Full => tr("THAT GAME IS FULL", "TA GRA JEST PEŁNA"),
        Refusal::Racing => tr("RACE IN PROGRESS, YOU WILL JOIN AFTERWARDS", "TRWA WYŚCIG, DOŁĄCZYSZ PO NIM"),
        Refusal::Version => tr("THE HOST HAS A DIFFERENT VERSION OF THE GAME", "GOSPODARZ MA INNĄ WERSJĘ GRY"),
    }
}

fn save(path: &Option<PathBuf>, text: &str) {
    if let Some(Err(e)) = path.as_deref().map(|p| profile::save(p, text)) { eprintln!("Could not save settings: {e}"); }
}

fn window() -> Conf {
    Conf {
        window_title: "On Table".into(), window_width: 1280, window_height: 720, high_dpi: true, sample_count: 4,
        icon: None::<Icon>, ..Default::default()
    }
}

#[macroquad::main(window)]
async fn main() {
    prevent_quit();
    let name_file = profile::default_path();
    let lang_file = name_file.as_ref().map(|p| p.with_file_name("language.txt"));
    lang::set_polish(lang_file.as_deref().and_then(profile::load).map_or_else(lang::system_is_polish, |l| l == "PL"));

    let art = Art::new();
    next_frame().await;
    for _ in 0..2 { hud::loading(art.font()); next_frame().await; }
    let mut game = Game::new(art);
    if let Ok(dir) = std::env::var("ONTABLE_SHOTS") { return screenshots(game, &dir).await; }
    if !audio::start() { eprintln!("No sound device found; playing without sound."); }

    game.progress_file = name_file.as_ref().map(|p| p.with_file_name("wins.txt"));
    game.progress = Progress::parse(&game.progress_file.as_deref().map(profile::load_list).unwrap_or_default());
    game.ghost_dir = name_file.as_ref().and_then(|p| p.parent().map(PathBuf::from));
    if let Some(dir) = &game.ghost_dir {
        for (g, m) in game.ghosts.iter_mut().zip(&MAPS) { *g = std::fs::read(dir.join(format!("ghost-{}.bin", m.id))).ok().and_then(|b| Ghost::decode(&b)); }
    }
    game.name = name_file.as_deref().and_then(profile::load).unwrap_or_default();
    game.recolor();
    // Ask for a name the first time the game is played.
    let mut typed = String::new();
    let mut screen = if game.name.is_empty() { Screen::Name } else { Screen::Menu };
    let mut search = Search::default();
    let mut address = String::new();
    let mut fullscreen = false;
    let mut cursor = 0;
    loop {
        use KeyCode::*;
        let dt = get_frame_time().min(0.1);
        if is_quit_requested() { break; }
        game.settle();
        // While typing, letters are letters.
        let typing = matches!(screen, Screen::Name | Screen::Online);
        if is_key_pressed(M) && !typing { audio::toggle_music(); }
        audio::song(match screen {
            Screen::Race | Screen::Paused if game.battle => audio::BATTLE_SONG,
            Screen::Race | Screen::Paused => audio::race_song(game.map),
            _ => 0,
        });
        if is_key_pressed(F11) || is_key_pressed(F) && !typing { fullscreen = !fullscreen; set_fullscreen(fullscreen); }
        let enter = pressed(&[Enter, KpEnter]);
        let escape = is_key_pressed(Escape);

        if let Some(s) = game.network() {
            if matches!(s, Screen::Podium) && !matches!(screen, Screen::Podium) { game.fanfare(); }
            screen = s;
        }
        if matches!(&game.link, Link::Guest(c) if c.status == Status::Lost) {
            game.leave();
            search = Search::open(tr("CONNECTION TO THE HOST WAS LOST", "UTRACONO POŁĄCZENIE Z GOSPODARZEM"));
            screen = Screen::Online;
        }

        // Behind every menu the computer drivers race on.
        if !matches!(screen, Screen::Race | Screen::Paused) {
            audio::quiet(false);
            game.advance(dt, [Input::default(); 2]);
            if matches!(screen, Screen::Podium) { audio::engine(0.0, 0.0, 0.0); }
            else if game.race.cars.iter().all(|c| c.finished.is_some()) { game.restart(false); }
            game.draw(dt);
        }
        let now = get_time() as f32;
        let mut next = None;
        match screen {
            Screen::Name => {
                while let Some(c) = get_char_pressed() { profile::type_char(&mut typed, c); }
                if is_key_pressed(Backspace) { typed.pop(); }
                hud::enter_name(&game.view, &typed, now);
                if enter {
                    game.name = profile::clean(&typed);
                    game.recolor();
                    save(&name_file, &game.name);
                    audio::play(Sfx::Select, 0.5);
                }
                if enter || escape { next = Some(Screen::Menu); }
            }
            Screen::Menu => {
                if choose(&mut game, true) { game.recolor(); }
                game.draw_menu(now);
                if is_key_pressed(X) && game.progress.mirror() { game.mirror = !game.mirror; audio::play(Sfx::Select, 0.5); }
                if is_key_pressed(T) {
                    lang::set_polish(!lang::polish());
                    save(&lang_file, tr("EN", "PL"));
                }
                if is_key_pressed(Tab) { cursor = game.choice(); next = Some(Screen::Maps(false)); }
                if is_key_pressed(N) { typed = game.name.clone(); next = Some(Screen::Name); }
                if is_key_pressed(G) { search = Search::open(""); next = Some(Screen::Online); }
                // Drop the key itself and anything typed earlier.
                while get_char_pressed().is_some() {}
                if escape { break; }
                let start = if enter || is_key_pressed(Space) { Some(Mode::Race) } else if is_key_pressed(Key2) { Some(Mode::Duo) } else if is_key_pressed(C) { Some(Mode::Trial) } else { None };
                if let Some(mode) = start {
                    game.mode = mode;
                    game.restart(true);
                    next = Some(Screen::Race);
                }
                let fight = if is_key_pressed(B) { Some(Mode::Race) } else if is_key_pressed(V) { Some(Mode::Duo) } else { None };
                if let Some(mode) = fight {
                    game.start_battle(mode);
                    next = Some(Screen::Race);
                }
            }
            Screen::Online => {
                search.typing();
                if let Some(f) = &mut search.finder { f.poll(); }
                let games = search.finder.as_ref().map(|f| f.games.clone()).unwrap_or_default();
                let step = is_key_pressed(Down) as usize + games.len().saturating_sub(1) * is_key_pressed(Up) as usize;
                search.selected = if games.is_empty() { 0 } else { (search.selected + step) % games.len() };

                let mut join = None;
                if enter {
                    if !search.address.is_empty() {
                        // Looking up a name can take seconds, so it happens on the side.
                        let (tx, rx) = mpsc::channel();
                        let text = search.address.clone();
                        std::thread::spawn(move || { let _ = tx.send(net::resolve(&text)); });
                        search.lookup = Some(rx);
                        search.note = tr("CONNECTING...", "ŁĄCZĘ...").into();
                    } else { join = games.get(search.selected).map(|g| g.addr); }
                }
                match search.lookup.as_ref().map(|rx| rx.try_recv()) {
                    Some(Ok(Some(a))) => { join = Some(a); search.lookup = None; }
                    Some(Ok(None) | Err(mpsc::TryRecvError::Disconnected)) => {
                        search.note = tr("NO SUCH ADDRESS", "NIE MA TAKIEGO ADRESU").into();
                        search.lookup = None;
                    }
                    _ => {}
                }
                if let Some(a) = join {
                    match Client::new(a, &game.name, game.chosen) {
                        Ok(c) => { game.link = Link::Guest(c); search.note = tr("CONNECTING...", "ŁĄCZĘ...").into(); }
                        Err(e) => search.note = e.to_string().to_uppercase(),
                    }
                }
                if let Link::Guest(c) = &game.link {
                    match c.status {
                        Status::Joined => next = Some(Screen::Lobby),
                        Status::Refused(r) => search.note = refusal(r).into(),
                        _ if c.waited() > 5.0 => {
                            search.note = tr("NO ANSWER. CHECK THE ADDRESS AND THE HOST'S FIREWALL", "BRAK ODPOWIEDZI. SPRAWDŹ ADRES I ZAPORĘ GOSPODARZA").into();
                        }
                        _ => {}
                    }
                }
                if is_key_pressed(F2) {
                    match Host::new(&game.name, game.chosen, game.laps, game.map, PORT) {
                        Ok(h) => {
                            address = net::local_address().map_or_else(|| "?".into(), |a| a.to_string());
                            game.link = Link::Host(h);
                            game.tell_guests();
                            next = Some(Screen::Lobby);
                        }
                        Err(_) => search.note = tr("ANOTHER GAME IS ALREADY HOSTED ON THIS COMPUTER", "NA TYM KOMPUTERZE DZIAŁA JUŻ INNA GRA").into(),
                    }
                }
                hud::online(&game.view, &games, search.selected, &search.address, &search.note, now);
                if escape { game.leave(); next = Some(Screen::Menu); }
                if next.is_some() { search.finder = None; }
            }
            Screen::Lobby => {
                let host = matches!(game.link, Link::Host(_));
                if choose(&mut game, host) {
                    game.tell_guests();
                    if let Link::Guest(c) = &mut game.link { c.paint = game.chosen; }
                }
                game.draw_lobby(&address);
                if host && is_key_pressed(Tab) { cursor = game.choice(); next = Some(Screen::Maps(true)); }
                if host && enter { game.host_start(); next = Some(Screen::Race); }
                if escape { game.leave(); next = Some(Screen::Menu); }
            }
            Screen::Race => {
                audio::quiet(true);
                let other = game.race.second;
                // Back on the track, for whoever asks and is still racing.
                let asks = [(Some(game.me), pressed(if other.is_some() { &[R, Q] } else { &[R] })), (other, pressed(&[Backspace, Delete]))];
                for (i, _) in asks.into_iter().filter(|a| a.1) {
                    if let Some(i) = i.filter(|&i| game.race.cars[i].finished.is_none()) { game.race.rescue(i); }
                }
                game.advance(dt, controls(other.is_some(), game.mirror));
                game.draw(dt);
                if game.finished() {
                    game.draw_results();
                    let guest = matches!(game.link, Link::Guest(_));
                    if escape { next = Some(game.quit_race()); }
                    else if enter && !guest && game.may_go_on() { next = Some(game.go_on()); }
                } else {
                    game.draw_race();
                    if pressed(&[Escape, P]) { next = Some(Screen::Paused); }
                }
            }
            Screen::Paused => {
                let online = game.online();
                // The others will not wait, so a network race goes on.
                if online { game.advance(dt, [Input::default(); 2]); } else { audio::engine(0.0, 0.0, 0.0); }
                game.draw(if online { dt } else { 0.0 });
                let keys = match game.link {
                    Link::Alone => tr("ENTER  CONTINUE     BACKSPACE  MENU", "ENTER  GRAJ DALEJ     BACKSPACE  MENU"),
                    Link::Host(_) => tr("ENTER  KEEP RACING     BACKSPACE  END IT FOR EVERYONE", "ENTER  JADĘ DALEJ     BACKSPACE  ZAKOŃCZ WSZYSTKIM"),
                    Link::Guest(_) => tr("ENTER  KEEP RACING     BACKSPACE  LEAVE", "ENTER  JADĘ DALEJ     BACKSPACE  WYJDŹ"),
                };
                hud::paused(&game.view, online, keys);
                if enter || pressed(&[Escape, P]) { next = Some(Screen::Race); }
                if is_key_pressed(Backspace) {
                    next = Some(game.quit_race());
                }
            }
            Screen::Maps(lobby) => {
                let (n, old) = (MAPS.len() + 1, cursor);
                cursor = (cursor + pressed(&[Right, D]) as usize + (n - 1) * pressed(&[Left, A]) as usize) % n;
                if pressed(&[Down, S]) && cursor + hud::COLUMNS < n { cursor += hud::COLUMNS; }
                if pressed(&[Up, W]) && cursor >= hud::COLUMNS { cursor -= hud::COLUMNS; }
                if cursor != old { audio::play(Sfx::Select, 0.4); }
                game.draw_maps(cursor, now);
                let back = if lobby { Screen::Lobby } else { Screen::Menu };
                if enter && cursor < MAPS.len() && cursor >= game.open() { audio::play(Sfx::Hit, 0.7); }
                else if enter { game.pick(cursor); audio::play(Sfx::Select, 0.5); next = Some(back); }
                else if escape || is_key_pressed(Tab) { next = Some(back); }
            }
            Screen::Podium => {
                game.draw_podium(now);
                let guest = matches!(game.link, Link::Guest(_));
                if escape || enter && !guest { next = Some(game.quit_race()); }
            }
        }
        if let Some(s) = next { screen = s; }
        next_frame().await;
    }
}

/// Development aid: lets the computer drive the player's car and saves pictures along the way.
async fn screenshots(mut game: Game, dir: &str) {
    let save = |name: &str| { get_screen_data().export_png(&format!("{dir}/{name}.png")); };
    if let Some(m) = std::env::var("ONTABLE_MAP").ok().and_then(|m| m.parse().ok()).filter(|&m| m < MAPS.len()) { game.set_map(m); game.restart(false); }
    game.name = "ŻÓŁĆ GRZEŚ".into();
    game.recolor();
    for _ in 0..40 { game.advance(1.0 / 60.0, [Input::default(); 2]); }
    let name = game.name.clone();
    for (polish, tag) in [(false, "en"), (true, "pl")] {
        lang::set_polish(polish);
        game.draw(0.1);
        game.draw_menu(0.0);
        save(&format!("menu-{tag}"));
        next_frame().await;
        game.draw(0.1);
        hud::enter_name(&game.view, &name, 0.0);
        save(&format!("name-{tag}"));
        next_frame().await;
        game.draw(0.1);
        hud::paused(&game.view, false, tr("ENTER  CONTINUE     BACKSPACE  MENU", "ENTER  GRAJ DALEJ     BACKSPACE  MENU"));
        save(&format!("paused-{tag}"));
        next_frame().await;
    }

    // The map selector, once every map is painted.
    for _ in 0..1200 {
        game.settle();
        if game.places.iter().all(|p| !matches!(p, Place::Coming(_))) { break; }
        next_frame().await;
    }
    for (tag, wins, at) in [("locked", 2, MAPS.len() - 1), ("open", MAPS.len(), MAPS.len())] {
        game.progress = Progress::parse(&MAPS[..wins].iter().map(|m| m.id.to_string()).collect::<Vec<_>>());
        game.draw(0.1);
        game.draw_maps(at, 0.0);
        save(&format!("maps-{tag}"));
        next_frame().await;
    }
    game.progress = Progress::default();

    // Battles on every table, the second one for two: ONTABLE_BATTLE=1.
    if std::env::var("ONTABLE_BATTLE").is_ok() {
        game.draw(0.1);
        game.draw_menu(0.0);
        save("battle-menu");
        next_frame().await;
        for (a, mode) in [Mode::Race, Mode::Duo].into_iter().enumerate() {
            if a == 0 { game.start_battle(mode); } else { game.mode = mode; game.go_on(); }
            game.race.autopilot = true;
            let mut k = 0;
            while !game.finished() && game.race.time < 600.0 {
                for _ in 0..6 { game.advance(1.0 / 60.0, [Input::default(); 2]); }
                if (game.race.clock * 10.0) as i32 % 80 < 1 && k < 5 || !game.race.shots.is_empty() && k < 8 && (game.race.clock * 10.0) as i32 % 9 == 0 {
                    game.draw(1.0 / 60.0);
                    game.draw_race();
                    save(&format!("battle{a}-{k}"));
                    k += 1;
                    next_frame().await;
                }
            }
            println!("battle {a} on {}: over {} after {:.0}s, lives {:?}, order {:?}", game.map_name(), game.race.over(), game.race.time, game.race.lives, game.race.order());
            game.draw(1.0 / 60.0);
            game.draw_results();
            save(&format!("battle{a}-result"));
            next_frame().await;
        }
        game.stop();
        println!("back on {}", game.map_name());
        return;
    }

    // Two players at one keyboard, then laps against the clock in a mirror: ONTABLE_MODES=1.
    if std::env::var("ONTABLE_MODES").is_ok() {
        game.progress = Progress::parse(&["cup".to_string(), "hard:kitchen".into(), "hard:desk".into(), "hard:garage".into(), "medal:desk".into()]);
        game.chosen = RACER;
        game.recolor();
        game.draw(0.1);
        game.draw_menu(0.0);
        save("modes-menu");
        next_frame().await;
        game.mode = Mode::Duo;
        game.restart(true);
        game.race.autopilot = true;
        for k in 0..4 {
            for _ in 0..[0, 45, 60, 150][k] { game.advance(0.1, [Input::default(); 2]); }
            for _ in 0..30 { game.advance(1.0 / 60.0, [Input::default(); 2]); game.draw(1.0 / 60.0); }
            game.draw_race();
            save(&format!("duo{k}"));
            next_frame().await;
        }
        println!("duo: items {:?}, slicks {}", game.race.cars.iter().map(|c| c.item).collect::<Vec<_>>(), game.race.slicks.len());
        game.stop();
        game.mode = Mode::Trial;
        game.restart(true);
        game.race.autopilot = true;
        for k in 0..4 {
            let laps = [0, 1, 1, 2][k];
            while game.race.cars[0].laps.len() < laps { game.advance(0.1, [Input::default(); 2]); }
            for _ in 0..[20, 1, 200, 1][k] { game.advance(0.1, [Input::default(); 2]); }
            if k == 2 { game.mirror = true; }
            for _ in 0..40 { game.advance(1.0 / 60.0, [Input::default(); 2]); game.draw(1.0 / 60.0); }
            game.draw_race();
            save(&format!("trial{k}"));
            next_frame().await;
        }
        println!("trial: laps {:?}, record {:?}, medal {}", game.race.cars[0].laps, game.ghosts[game.map].as_ref().map(|g| (g.time, g.frames.len())), game.progress.medal(game.map));
        game.mirror = false;
        game.draw_maps(1, 0.0);
        save("modes-maps");
        next_frame().await;
        return;
    }

    // Any places worth a closer look: ONTABLE_LOOK="x,y x,y".
    for (i, at) in std::env::var("ONTABLE_LOOK").unwrap_or_default().split_whitespace().enumerate() {
        let Some((x, y)) = at.split_once(',').and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?))) else { continue };
        game.view.snap(vec2(x, y));
        game.draw(0.0);
        save(&format!("look{i}"));
        next_frame().await;
    }

    // A whole championship in fast motion: ONTABLE_CUP=1.
    if std::env::var("ONTABLE_CUP").is_ok() {
        game.pick(MAPS.len());
        game.draw(0.1);
        game.draw_menu(0.0);
        save("cup-menu");
        next_frame().await;
        game.laps = 1;
        game.restart(true);
        loop {
            game.race.autopilot = true;
            game.draw(0.1);
            game.draw_race();
            let round = game.cup.as_ref().map_or(0, |c| c.round) + 1;
            save(&format!("cup-start{round}"));
            next_frame().await;
            while !game.finished() { game.advance(0.1, [Input::default(); 2]); }
            if round == 1 { game.news = vec![Reward::Map(MAPS.len() - 1), Reward::Car(RACER)]; }
            game.draw(0.1);
            game.draw_results();
            save(&format!("cup-result{round}"));
            next_frame().await;
            println!("race {round} on {}: order {:?}, cup before {:?}", game.map_name(), game.race.order(), game.cup);
            if matches!(game.go_on(), Screen::Podium) { break; }
        }
        println!("{:?}", game.cup);
        game.draw(0.1);
        game.draw_podium(3.0);
        save("cup-podium");
        next_frame().await;
        let end = game.quit_race();
        println!("menu {}, cup {:?}, map {}", matches!(end, Screen::Menu), game.cup, game.map);
        return;
    }

    // The same over the network, with both players in this program: ONTABLE_CUP_ONLINE=1.
    if std::env::var("ONTABLE_CUP_ONLINE").is_ok() {
        let mut guest = Game::new(Art::new());
        next_frame().await;
        guest.name = "ZUZIA".into();
        let host = Host::new(&game.name, 0, 1, 0, 0).expect("port");
        let server = SocketAddr::from(([127, 0, 0, 1], host.port()));
        game.link = Link::Host(host);
        guest.link = Link::Guest(Client::new(server, "ZUZIA", 3).expect("port"));
        game.pick(MAPS.len());
        game.laps = 1;
        game.tell_guests();
        let (mut mine, mut theirs, mut shown, mut end) = (Screen::Lobby, Screen::Lobby, 0, 0);
        while end < 60 {
            let on = guest.network();
            if let Some(s) = on { theirs = s; println!("guest: {} map {} cup {:?}", match theirs { Screen::Lobby => "lobby", Screen::Race => "race", Screen::Podium => "podium", _ => "?" }, guest.map, guest.cup); }
            game.network();
            let joined = matches!(&game.link, Link::Host(h) if h.people() == 2);
            for g in [&mut game, &mut guest] { g.race.autopilot = true; g.advance(0.07, [Input::default(); 2]); }
            guest.draw(0.07);
            match (&mine, &theirs) {
                (_, Screen::Lobby) => guest.draw_lobby(""),
                (_, Screen::Podium) => guest.draw_podium(3.0),
                _ if guest.finished() => guest.draw_results(),
                _ => guest.draw_race(),
            }
            shown += 1;
            if shown == 40 { save("guest-lobby"); }
            if shown > 60 && joined && matches!(mine, Screen::Lobby) && end == 0 { game.host_start(); mine = Screen::Race; }
            else if matches!(mine, Screen::Race) && game.may_go_on() && guest.finished() {
                save(&format!("guest-result{}", guest.map));
                println!("orders {:?} {:?}", game.race.order(), guest.race.order());
                mine = game.go_on();
            } else if matches!((&mine, &theirs), (Screen::Podium, Screen::Podium)) && end == 0 { end = 1; }
            if end > 0 { end += 1; }
            if end == 20 { save("guest-podium"); println!("host {:?}", game.cup); mine = game.quit_race(); }
            next_frame().await;
        }
        return;
    }

    // A network game with a guest that lives in the same program.
    let host = Host::new(&game.name, 0, 1, game.map, 0).expect("port");
    let server = SocketAddr::from(([127, 0, 0, 1], host.port()));
    let mut guest = Client::new(server, "ZUZIA", 3).expect("port");
    let mut finder = Finder::new(host.port()).expect("port");
    game.link = Link::Host(host);
    for _ in 0..60 {
        game.network();
        guest.poll(None);
        finder.poll();
        game.draw(1.0 / 60.0);
        next_frame().await;
    }
    game.draw(0.1);
    hud::online(&game.view, &finder.games, 0, "", refusal(Refusal::Racing), 0.0);
    save("online-pl");
    next_frame().await;
    game.draw(0.1);
    game.draw_lobby("192.168.1.5");
    save("lobby-pl");
    next_frame().await;
    game.host_start();
    let slot = guest.lobby.as_ref().expect("joined").slot;
    let mut theirs = Race::new(game.track.clone(), Some(slot), game.level, 1, 1);
    theirs.remote = (0..CARS).map(|i| i != slot).collect();
    game.race.autopilot = true;
    theirs.autopilot = true;
    let (mut frame, started) = (0, get_time());
    let mut shown = 0;
    while shown < 20 {
        let dt = get_frame_time();
        game.network();
        guest.poll(Some((game.race_no, &mut theirs)));
        game.advance(dt, [Input::default(); 2]);
        for _ in 0..(dt / DT).round() as usize { theirs.step(Input::default(), DT); }
        game.draw(dt);
        if game.finished() { game.draw_results(); shown += 1; } else { game.draw_race(); }
        if frame == 30 || frame % 200 == 199 || shown == 20 { save(&format!("net{:02}", (frame + 1) / 200 + (shown == 20) as i32)); }
        frame += 1;
        next_frame().await;
    }
    println!("{frame} frames in {:.1}s", get_time() - started);
}
