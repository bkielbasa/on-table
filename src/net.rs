//! Races over the network.
//!
//! One player hosts. The host runs the race and the computer drivers and passes news around. Every player's own car is
//! simulated on their own computer, so steering reacts at once however slow the connection is. Messages are small UDP
//! packets that may get lost: everything is repeated until it is out of date, so nothing needs to be sent again on request.
use crate::cup::Cup;
use crate::profile;
use crate::sim::race::{CARS, MAX_LAPS};
use crate::sim::{CarState, Item, Race};
use crate::tracks::MAPS;
use macroquad::math::{vec2, Vec2};
use std::io;
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

pub const PORT: u16 = 47650;
/// The host's place on the grid, at the back.
pub const HOST_SLOT: usize = CARS - 1;
pub use crate::sim::car::PAINTS;
use crate::sim::car::PLAIN;
const MAGIC: &[u8; 4] = b"OTBL";
/// Both sides must run the same version of the rules and the map. Raise it when either changes.
const VERSION: u8 = 9;
const SILENCE: Duration = Duration::from_secs(5);
const FRAME: Duration = Duration::from_millis(15);
const SLOW: Duration = Duration::from_millis(250);
const MAX_PACKET: usize = 1200;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Refusal { Full, Racing, Version }

/// One place on the grid.
#[derive(Clone, Debug, PartialEq)]
pub struct Seat { pub human: bool, pub name: String, pub paint: usize }

#[derive(Clone, Debug, PartialEq)]
pub struct Lobby {
    /// Grows with every message, to tell old from new.
    pub seq: u32,
    /// The place of whoever receives this.
    pub slot: usize,
    pub laps: usize,
    /// Which of `tracks::MAPS`.
    pub map: usize,
    /// Points before the race being run, if there is a championship.
    pub cup: Option<Cup>,
    /// Number of the race being run; 0 while waiting to start.
    pub race_no: u32,
    pub seats: Vec<Seat>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    Find,
    Here { name: String, people: usize },
    Join { name: String, paint: usize },
    Refused(Refusal),
    Lobby(Lobby),
    /// From a player: where their car is. `stamp` comes back in `World` to measure the delay.
    Mine { race_no: u32, clock: f32, stamp: f32, car: CarState },
    /// From the host: where every car is.
    World { race_no: u32, clock: f32, echo: f32, cars: Vec<CarState> },
    Bye,
}

// ---------------------------------------------------------------- Packets

struct Writer(Vec<u8>);

impl Writer {
    fn u8(&mut self, v: u8) { self.0.push(v); }
    fn u32(&mut self, v: u32) { self.0.extend(v.to_le_bytes()); }
    fn f32(&mut self, v: f32) { self.0.extend(v.to_le_bytes()); }
    fn vec2(&mut self, v: Vec2) { self.f32(v.x); self.f32(v.y); }
    fn opt(&mut self, v: Option<f32>) { self.u8(v.is_some() as u8); self.f32(v.unwrap_or(0.0)); }
    fn text(&mut self, s: &str) { self.u8(s.len() as u8); self.0.extend(s.as_bytes()); }
    fn car(&mut self, c: &CarState) {
        self.vec2(c.pos);
        self.vec2(c.vel);
        for v in [c.heading, c.z, c.vz, c.progress, c.ghost, c.boost, c.throttle, c.steer] { self.f32(v); }
        self.u8(c.grounded as u8);
        self.opt(c.falling);
        self.opt(c.finished);
        self.u8(c.laps.len() as u8);
        for &l in &c.laps { self.f32(l); }
        for v in [Item::code(c.item), Item::code(c.last), c.used, c.aim] { self.u8(v); }
        for v in [c.shield, c.slow, c.spin] { self.f32(v); }
    }
}

/// Reads a packet from a stranger: every step can fail, and numbers are kept within sane limits.
struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        if self.0.len() < n { return None; }
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        Some(a)
    }
    fn u8(&mut self) -> Option<u8> { Some(self.take(1)?[0]) }
    fn u32(&mut self) -> Option<u32> { Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?)) }
    fn f32(&mut self, limit: f32) -> Option<f32> {
        let v = f32::from_le_bytes(self.take(4)?.try_into().ok()?);
        v.is_finite().then(|| v.clamp(-limit, limit))
    }
    fn vec2(&mut self, limit: f32) -> Option<Vec2> { Some(vec2(self.f32(limit)?, self.f32(limit)?)) }
    fn opt(&mut self) -> Option<Option<f32>> {
        let some = self.u8()? != 0;
        let v = self.f32(1e5)?;
        Some(some.then_some(v))
    }
    fn below(&mut self, limit: usize) -> Option<usize> { Some(self.u8()? as usize).filter(|&v| v < limit) }
    fn text(&mut self) -> Option<String> {
        let n = self.u8()? as usize;
        Some(profile::clean(std::str::from_utf8(self.take(n)?).ok()?))
    }
    fn car(&mut self) -> Option<CarState> {
        let (pos, vel) = (self.vec2(2e4)?, self.vec2(3e3)?);
        let mut v = [0.0; 8];
        for (x, limit) in v.iter_mut().zip([1e4, 2e3, 3e3, 1e6, 5.0, 5.0, 1.0, 1.0]) { *x = self.f32(limit)?; }
        let grounded = self.u8()? != 0;
        let (falling, finished) = (self.opt()?, self.opt()?);
        let n = self.below(MAX_LAPS + 1)?;
        let laps = (0..n).map(|_| self.f32(1e5)).collect::<Option<_>>()?;
        let (item, last) = (Item::from_code(self.below(Item::ALL.len() + 1)?), Item::from_code(self.below(Item::ALL.len() + 1)?));
        let (used, aim) = (self.u8()?, self.u8()?);
        let (shield, slow, spin) = (self.f32(10.0)?.max(0.0), self.f32(5.0)?.max(0.0), self.f32(2.0)?.max(0.0));
        let [heading, z, vz, progress, ghost, boost, throttle, steer] = v;
        Some(CarState { pos, vel, heading, z, vz, grounded, falling, progress, ghost, boost, finished, laps, throttle, steer, item, shield, slow, spin, used, last, aim })
    }
}

impl Msg {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = Writer(MAGIC.to_vec());
        w.u8(VERSION);
        match self {
            Msg::Find => w.u8(0),
            Msg::Here { name, people } => { w.u8(1); w.text(name); w.u8(*people as u8); }
            Msg::Join { name, paint } => { w.u8(2); w.text(name); w.u8(*paint as u8); }
            Msg::Refused(r) => { w.u8(3); w.u8(match r { Refusal::Full => 0, Refusal::Racing => 1, Refusal::Version => 2 }); }
            Msg::Lobby(l) => {
                w.u8(4);
                w.u32(l.seq);
                w.u8(l.slot as u8);
                w.u8(l.laps as u8);
                w.u8(l.map as u8);
                w.u8(l.cup.is_some() as u8);
                if let Some(c) = &l.cup { w.u8(c.races as u8); w.u8(c.round as u8); w.0.extend(c.points); w.0.extend(c.last); }
                w.u32(l.race_no);
                for s in &l.seats { w.u8(s.human as u8); w.text(&s.name); w.u8(s.paint as u8); }
            }
            Msg::Mine { race_no, clock, stamp, car } => { w.u8(5); w.u32(*race_no); w.f32(*clock); w.f32(*stamp); w.car(car); }
            Msg::World { race_no, clock, echo, cars } => { w.u8(6); w.u32(*race_no); w.f32(*clock); w.f32(*echo); for c in cars { w.car(c); } }
            Msg::Bye => w.u8(7),
        }
        w.0
    }

    /// None for anything that is not a well-formed message of this game and version.
    pub fn decode(data: &[u8]) -> Option<Msg> {
        let mut r = Reader(data);
        if r.take(4)? != MAGIC || r.u8()? != VERSION { return None; }
        let msg = match r.u8()? {
            0 => Msg::Find,
            1 => Msg::Here { name: r.text()?, people: r.below(CARS + 1)? },
            2 => Msg::Join { name: r.text()?, paint: r.below(PAINTS)? },
            3 => Msg::Refused([Refusal::Full, Refusal::Racing, Refusal::Version][r.below(3)?]),
            4 => Msg::Lobby(Lobby {
                seq: r.u32()?,
                slot: r.below(CARS)?,
                laps: r.below(MAX_LAPS + 1)?.max(1),
                map: r.below(MAPS.len())?,
                cup: if r.u8()? != 0 {
                    Some(Cup { races: r.below(MAPS.len() + 1)?.max(1), round: r.below(MAPS.len() + 1)?, points: r.take(CARS)?.try_into().ok()?, last: r.take(CARS)?.try_into().ok()? })
                } else { None },
                race_no: r.u32()?,
                seats: (0..CARS).map(|_| Some(Seat { human: r.u8()? != 0, name: r.text()?, paint: r.below(PAINTS)? })).collect::<Option<_>>()?,
            }),
            5 => Msg::Mine { race_no: r.u32()?, clock: r.f32(1e5)?, stamp: r.f32(1e7)?, car: r.car()? },
            6 => Msg::World { race_no: r.u32()?, clock: r.f32(1e5)?, echo: r.f32(1e7)?, cars: (0..CARS).map(|_| r.car()).collect::<Option<_>>()? },
            7 => Msg::Bye,
            _ => return None,
        };
        r.0.is_empty().then_some(msg)
    }
}

/// True for a packet from this game in a different version.
fn other_version(data: &[u8]) -> bool { data.len() >= 5 && &data[..4] == MAGIC && data[4] != VERSION }

fn open(port: u16) -> io::Result<UdpSocket> {
    let s = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port))?;
    s.set_nonblocking(true)?;
    Ok(s)
}

/// All waiting packets, up to a limit so that a flood cannot freeze the game.
fn receive(sock: &UdpSocket) -> Vec<(SocketAddr, Vec<u8>)> {
    let mut buf = [0; MAX_PACKET];
    let mut out = vec![];
    for _ in 0..300 {
        match sock.recv_from(&mut buf) {
            Ok((n, from)) => out.push((from, buf[..n].to_vec())),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
            // For example "connection refused" for an earlier packet; others may still be waiting.
            Err(_) => {}
        }
    }
    out
}

/// This computer's address on the local network. Nothing is sent to find it out.
pub fn local_address() -> Option<Ipv4Addr> {
    let s = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    s.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
    match s.local_addr().ok()? { SocketAddr::V4(a) if !a.ip().is_unspecified() => Some(*a.ip()), _ => None }
}

/// True once every `every`.
fn due(last: &mut Option<Instant>, every: Duration) -> bool {
    let go = last.map_or(true, |t| t.elapsed() >= every);
    if go { *last = Some(Instant::now()); }
    go
}

// ---------------------------------------------------------------- Host

struct Guest { addr: SocketAddr, slot: usize, name: String, paint: usize, heard: Instant, stamp: f32, clock: f32 }

pub struct Host {
    sock: UdpSocket,
    guests: Vec<Guest>,
    pub name: String,
    pub paint: usize,
    pub laps: usize,
    pub map: usize,
    pub cup: Option<Cup>,
    race_no: u32,
    races: u32,
    /// Seats as they were at the start, so that names stay put during a race.
    grid: Vec<Seat>,
    seq: u32,
    last_lobby: Option<Instant>,
    last_world: Option<Instant>,
}

impl Host {
    pub fn new(name: &str, paint: usize, laps: usize, map: usize, port: u16) -> io::Result<Host> {
        Ok(Host {
            sock: open(port)?, guests: vec![], name: name.into(), paint, laps, map, cup: None, race_no: 0, races: 0, grid: vec![], seq: 0, last_lobby: None, last_world: None,
        })
    }

    pub fn port(&self) -> u16 { self.sock.local_addr().map(|a| a.port()).unwrap_or(0) }

    /// Who sits where. People keep the colour they asked for if it is free.
    pub fn seats(&self) -> Vec<Seat> {
        if self.race_no > 0 { return self.grid.clone(); }
        let mut seats: Vec<Seat> = (0..CARS).map(|_| Seat { human: false, name: String::new(), paint: PAINTS }).collect();
        let mut used = [false; PAINTS];
        let mut pick = |wish: usize| {
            let p = if used[wish] { (0..PAINTS).find(|&p| !used[p]).unwrap() } else { wish };
            used[p] = true;
            p
        };
        seats[HOST_SLOT] = Seat { human: true, name: self.name.clone(), paint: pick(self.paint) };
        for g in &self.guests { seats[g.slot] = Seat { human: true, name: g.name.clone(), paint: pick(g.paint) }; }
        // The computer drives plain cars.
        for s in seats.iter_mut().filter(|s| !s.human) { s.paint = (0..PLAIN).find(|&p| !used[p]).unwrap(); used[s.paint] = true; }
        seats
    }

    pub fn people(&self) -> usize { self.guests.len() + 1 }

    /// Number of the running race, 0 in the lobby.
    pub fn race_no(&self) -> u32 { self.race_no }

    pub fn start(&mut self) {
        self.race_no = 0;
        self.grid = self.seats();
        self.races += 1;
        self.race_no = self.races;
        for g in &mut self.guests { g.clock = f32::MIN; }
        self.last_lobby = None;
    }

    pub fn back_to_lobby(&mut self) {
        self.race_no = 0;
        self.last_lobby = None;
    }

    /// Call often. Reads news from the other players and sends them ours.
    pub fn poll(&mut self, mut race: Option<&mut Race>) {
        for (from, data) in receive(&self.sock) {
            let known = self.guests.iter().position(|g| g.addr == from);
            let Some(msg) = Msg::decode(&data) else {
                if other_version(&data) { self.refuse(from, Refusal::Version); }
                continue;
            };
            match (msg, known) {
                (Msg::Find, _) => self.send(from, &Msg::Here { name: self.name.clone(), people: self.people() }),
                (Msg::Join { name, paint }, Some(k)) => {
                    let g = &mut self.guests[k];
                    g.heard = Instant::now();
                    if self.race_no == 0 { (g.name, g.paint) = (name, paint); }
                }
                (Msg::Join { name, paint }, None) => {
                    let free = (0..CARS).rev().find(|&s| s != HOST_SLOT && self.guests.iter().all(|g| g.slot != s));
                    match free {
                        _ if self.race_no > 0 => self.refuse(from, Refusal::Racing),
                        None => self.refuse(from, Refusal::Full),
                        Some(slot) => {
                            self.guests.push(Guest { addr: from, slot, name, paint, heard: Instant::now(), stamp: 0.0, clock: f32::MIN });
                            self.last_lobby = None;
                        }
                    }
                }
                (Msg::Mine { race_no, clock, stamp, car }, Some(k)) => {
                    let g = &mut self.guests[k];
                    g.heard = Instant::now();
                    // Packets can overtake each other; old news is no news.
                    if race_no == self.race_no && clock > g.clock {
                        (g.clock, g.stamp) = (clock, stamp);
                        if let Some(r) = race.as_deref_mut() { r.apply(g.slot, &car, clock); }
                    }
                }
                (Msg::Mine { .. }, None) => self.send(from, &Msg::Bye),
                (Msg::Bye, Some(k)) => self.drop_guest(k, race.as_deref_mut()),
                _ => {}
            }
        }
        while let Some(k) = self.guests.iter().position(|g| g.heard.elapsed() > SILENCE) { self.drop_guest(k, race.as_deref_mut()); }

        if due(&mut self.last_lobby, SLOW) {
            let seats = self.seats();
            self.seq += 1;
            for g in &self.guests {
                self.send(g.addr, &Msg::Lobby(Lobby { seq: self.seq, slot: g.slot, laps: self.laps, map: self.map, cup: self.cup.clone(), race_no: self.race_no, seats: seats.clone() }));
            }
        }
        if let (Some(r), true) = (race, self.race_no > 0) {
            if due(&mut self.last_world, FRAME) {
                let cars: Vec<CarState> = (0..CARS).map(|i| r.state(i)).collect();
                for g in &self.guests {
                    self.send(g.addr, &Msg::World { race_no: self.race_no, clock: r.clock, echo: g.stamp, cars: cars.clone() });
                }
            }
        }
    }

    /// The computer takes over the car of anyone who leaves.
    fn drop_guest(&mut self, k: usize, race: Option<&mut Race>) {
        let g = self.guests.remove(k);
        if let Some(r) = race { r.remote[g.slot] = false; }
        self.last_lobby = None;
    }

    fn refuse(&self, to: SocketAddr, why: Refusal) { self.send(to, &Msg::Refused(why)); }
    fn send(&self, to: SocketAddr, m: &Msg) { let _ = self.sock.send_to(&m.encode(), to); }
}

impl Drop for Host {
    fn drop(&mut self) {
        for g in &self.guests { for _ in 0..3 { self.send(g.addr, &Msg::Bye); } }
    }
}

// ---------------------------------------------------------------- Client

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Status { Connecting, Joined, Refused(Refusal), Lost }

pub struct Client {
    sock: UdpSocket,
    pub server: SocketAddr,
    name: String,
    pub paint: usize,
    pub lobby: Option<Lobby>,
    pub status: Status,
    heard: Instant,
    born: Instant,
    /// Smoothed time for a message to get there and back, in seconds.
    pub round_trip: Option<f32>,
    news: (u32, f32),
    last_join: Option<Instant>,
    last_mine: Option<Instant>,
}

impl Client {
    pub fn new(server: SocketAddr, name: &str, paint: usize) -> io::Result<Client> {
        Ok(Client {
            sock: open(0)?, server, name: name.into(), paint, lobby: None, status: Status::Connecting, heard: Instant::now(), born: Instant::now(),
            round_trip: None, news: (0, f32::MIN), last_join: None, last_mine: None,
        })
    }

    /// Seconds since the attempt to join began.
    pub fn waited(&self) -> f32 { self.born.elapsed().as_secs_f32() }

    /// Number of the race the host is running, 0 in the lobby.
    pub fn race_no(&self) -> u32 { self.lobby.as_ref().map_or(0, |l| l.race_no) }

    /// Call often. `race` is the race with the given number, if one is on.
    pub fn poll(&mut self, mut race: Option<(u32, &mut Race)>) {
        if self.status == Status::Lost { return; }
        let now = self.born.elapsed().as_secs_f32();
        for (from, data) in receive(&self.sock) {
            if from != self.server { continue; }
            let Some(msg) = Msg::decode(&data) else {
                if other_version(&data) { self.status = Status::Refused(Refusal::Version); self.heard = Instant::now(); }
                continue;
            };
            self.heard = Instant::now();
            match msg {
                Msg::Lobby(l) => {
                    // A late packet must not bring back an earlier race.
                    if self.lobby.as_ref().map_or(true, |old| l.seq > old.seq) { self.lobby = Some(l); }
                    self.status = Status::Joined;
                }
                Msg::Refused(r) if self.lobby.is_none() => self.status = Status::Refused(r),
                Msg::World { race_no, clock, echo, cars } => {
                    let Some((no, r)) = race.as_mut() else { continue };
                    if *no != race_no || (race_no == self.news.0 && clock <= self.news.1) { continue; }
                    self.news = (race_no, clock);
                    if echo > 0.0 && now >= echo {
                        let t = (now - echo).min(1.0);
                        self.round_trip = Some(self.round_trip.map_or(t, |s| s + (t - s) * 0.1));
                    }
                    r.sync_clock(clock + self.round_trip.unwrap_or(0.0) * 0.5);
                    for (i, c) in cars.iter().enumerate() { r.apply(i, c, clock); }
                }
                Msg::Bye => { self.status = Status::Lost; return; }
                _ => {}
            }
        }
        if self.lobby.is_some() && self.heard.elapsed() > SILENCE { self.status = Status::Lost; return; }
        if due(&mut self.last_join, SLOW) { self.send(&Msg::Join { name: self.name.clone(), paint: self.paint }); }
        if let (Some((race_no, r)), Some(l)) = (race, &self.lobby) {
            if due(&mut self.last_mine, FRAME) {
                self.send(&Msg::Mine { race_no, clock: r.clock, stamp: now, car: r.state(l.slot) });
            }
        }
    }

    fn send(&self, m: &Msg) { let _ = self.sock.send_to(&m.encode(), self.server); }
}

impl Drop for Client {
    fn drop(&mut self) { for _ in 0..3 { self.send(&Msg::Bye); } }
}

// ---------------------------------------------------------------- Finding games

#[derive(Clone, Debug)]
pub struct Found { pub addr: SocketAddr, pub name: String, pub people: usize, seen: Instant }

/// Looks for games on the local network.
pub struct Finder { sock: UdpSocket, pub games: Vec<Found>, last: Option<Instant>, targets: Vec<SocketAddr> }

impl Finder {
    pub fn new(port: u16) -> io::Result<Finder> {
        let sock = open(0)?;
        sock.set_broadcast(true)?;
        let mut targets = vec![SocketAddr::from((Ipv4Addr::BROADCAST, port))];
        // Computers with several network cards may send the general broadcast the wrong way; home networks are nearly always /24.
        if let Some(a) = local_address() { let [x, y, z, _] = a.octets(); targets.push(SocketAddr::from(([x, y, z, 255], port))); }
        // Another copy on this very computer.
        targets.push(SocketAddr::from((Ipv4Addr::LOCALHOST, port)));
        Ok(Finder { sock, games: vec![], last: None, targets })
    }

    pub fn poll(&mut self) {
        if due(&mut self.last, Duration::from_secs(1)) {
            for t in &self.targets { let _ = self.sock.send_to(&Msg::Find.encode(), t); }
        }
        for (addr, data) in receive(&self.sock) {
            let Some(Msg::Here { name, people }) = Msg::decode(&data) else { continue };
            let found = Found { addr, name, people, seen: Instant::now() };
            if let Some(g) = self.games.iter_mut().find(|g| g.addr == addr) { *g = found; }
            else if self.games.len() < 5 { self.games.push(found); }
        }
        self.games.retain(|g| g.seen.elapsed() < Duration::from_secs(4));
        // Our own game would otherwise show up twice.
        if let Some(own) = local_address() {
            if self.games.iter().any(|g| g.addr.ip() == own) { self.games.retain(|g| !g.addr.ip().is_loopback()); }
        }
    }
}

/// Turns typed text such as "192.168.1.5" or "example.org:5000" into an address. May wait for a name lookup.
pub fn resolve(text: &str) -> Option<SocketAddr> {
    use std::net::ToSocketAddrs;
    let text = text.trim();
    let full = if text.contains(':') { text.to_string() } else { format!("{text}:{PORT}") };
    full.to_socket_addrs().ok()?.find(SocketAddr::is_ipv4)
}
