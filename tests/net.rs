use on_table::cup::Cup;
use on_table::net::*;
use on_table::sim::{race::*, CarState, Difficulty, Input, Race, Track, DT};
use on_table::tracks::kitchen::breakfast_rush;
use std::net::{SocketAddr, UdpSocket};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn race(t: &Rc<Track>, laps: usize, me: usize, remote: impl Fn(usize) -> bool) -> Race {
    let mut r = Race::new(t.clone(), Some(me), Difficulty::Normal, laps, 5);
    r.autopilot = true;
    r.remote = (0..CARS).map(remote).collect();
    r
}

fn local(port: u16) -> SocketAddr { ([127, 0, 0, 1], port).into() }

/// Runs both sides until `done` or a time limit.
fn wait(secs: f32, mut done: impl FnMut() -> bool) -> bool {
    let t = Instant::now();
    while t.elapsed().as_secs_f32() < secs {
        if done() { return true; }
        std::thread::sleep(Duration::from_millis(3));
    }
    false
}

#[test]
fn messages_survive_the_trip_and_rubbish_is_rejected() {
    let t = Rc::new(breakfast_rush());
    let mut r = race(&t, 2, 3, |_| false);
    for _ in 0..2000 { r.step(Input::default(), DT); }
    let mut cars: Vec<CarState> = (0..CARS).map(|i| r.state(i)).collect();
    cars[0].laps = vec![50.5, 49.0];
    cars[0].finished = Some(99.5);
    cars[1].falling = Some(0.4);
    (cars[2].item, cars[2].last, cars[2].used, cars[2].aim) = (Some(on_table::sim::Item::Snail), Some(on_table::sim::Item::Oil), 200, 1);
    (cars[2].shield, cars[2].slow, cars[2].spin) = (7.5, 2.0, 0.5);
    let seats: Vec<Seat> = (0..CARS).map(|i| Seat { human: i > 1, name: "ŻÓŁĆ".into(), paint: i }).collect();
    let all = [
        Msg::Find, Msg::Here { name: "ALA".into(), people: 2 }, Msg::Join { name: "OLA".into(), paint: 4 }, Msg::Refused(Refusal::Racing),
        Msg::Lobby(Lobby { seq: 9, slot: 2, laps: 5, map: 1, cup: None, race_no: 7, seats: seats.clone() }),
        Msg::Lobby(Lobby { seq: 9, slot: 2, laps: 5, map: 1, cup: Some(Cup { races: 4, round: 4, points: [40, 1, 2, 3], last: [10, 6, 3, 1] }), race_no: 7, seats }), Msg::Mine { race_no: 7, clock: 12.5, stamp: 3.0, car: cars[0].clone() },
        Msg::World { race_no: 7, clock: 12.5, echo: 3.0, cars }, Msg::Bye,
    ];
    let mut rng = 12345u32;
    for m in all {
        let data = m.encode();
        assert!(data.len() < 1200);
        assert_eq!(Msg::decode(&data), Some(m));
        for n in 0..data.len() { assert_eq!(Msg::decode(&data[..n]), None); }
        // Damaged packets may or may not decode, but must never crash the game, not even when used.
        for _ in 0..3000 {
            let mut bad = data.clone();
            for _ in 0..3 {
                rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
                let k = 6 + (rng >> 8) as usize % (bad.len().max(7) - 6);
                if k < bad.len() { bad[k] = (rng >> 20) as u8; }
            }
            if let Some(Msg::World { cars, clock, .. }) = Msg::decode(&bad) {
                let mut q = race(&t, 2, 3, |i| i != 3);
                q.clock = 10.0;
                for (i, c) in cars.iter().enumerate() { q.apply(i, c, clock); }
                for _ in 0..5 { q.step(Input::default(), DT); }
                assert!(q.cars.iter().all(|c| c.pos.is_finite()));
            }
        }
    }
}

#[test]
fn joining_colours_refusals_and_leaving() {
    let mut host = Host::new("HOST", 0, 3, 1, 0).unwrap();
    let at = local(host.port());
    let mut guests: Vec<Client> = (0..3).map(|i| Client::new(at, &format!("G{i}"), 0).unwrap()).collect();
    assert!(wait(3.0, || { host.poll(None); guests.iter_mut().for_each(|g| g.poll(None)); host.people() == 4 && guests.iter().all(|g| g.status == Status::Joined) }));
    let mut paints: Vec<usize> = host.seats().iter().map(|s| s.paint).collect();
    paints.sort();
    paints.dedup();
    assert_eq!(paints.len(), 4);
    let mut slots: Vec<usize> = guests.iter().map(|g| g.lobby.as_ref().unwrap().slot).collect();
    slots.sort();
    assert_eq!(slots, [0, 1, 2]);

    let mut late = Client::new(at, "LATE", 1).unwrap();
    assert!(wait(3.0, || { host.poll(None); guests.iter_mut().for_each(|g| g.poll(None)); late.poll(None); late.status == Status::Refused(Refusal::Full) }));
    guests.pop();
    host.start();
    assert!(wait(3.0, || { host.poll(None); guests.iter_mut().for_each(|g| g.poll(None)); late.poll(None); late.status == Status::Refused(Refusal::Racing) && host.people() == 3 }));
    // Everyone hears about the points, also after the last race.
    let mut cup = Cup::new(4);
    for _ in 0..4 {
        cup.count(&[2, 3, 0, 1]);
        host.cup = Some(cup.clone());
        assert!(wait(3.0, || { host.poll(None); guests.iter_mut().for_each(|g| g.poll(None)); guests.iter().all(|g| g.lobby.as_ref().unwrap().cup == host.cup) }));
    }
    host.back_to_lobby();
    assert!(wait(3.0, || { host.poll(None); guests.iter_mut().for_each(|g| g.poll(None)); late.poll(None); late.status == Status::Joined }));
    drop(host);
    assert!(wait(3.0, || { late.poll(None); late.status == Status::Lost }));
}

#[test]
fn games_are_found_on_this_computer() {
    let mut host = Host::new("ŻANETA", 0, 3, 1, 0).unwrap();
    let mut finder = Finder::new(host.port()).unwrap();
    assert!(wait(4.0, || { host.poll(None); finder.poll(); finder.games.iter().any(|g| g.name == "ŻANETA" && g.people == 1) }));
}

/// Passes packets on late and loses some, like a poor connection.
fn bad_connection(server: SocketAddr, delay_ms: u64, stop: Arc<AtomicBool>) -> SocketAddr {
    let (front, back) = (UdpSocket::bind(local(0)).unwrap(), UdpSocket::bind(local(0)).unwrap());
    for s in [&front, &back] { s.set_nonblocking(true).unwrap(); }
    let addr = front.local_addr().unwrap();
    std::thread::spawn(move || {
        let (mut guest, mut queue, mut n) = (None, std::collections::VecDeque::new(), 0u32);
        let mut buf = [0; 1500];
        while !stop.load(Ordering::Relaxed) {
            for (s, outward) in [(&front, true), (&back, false)] {
                while let Ok((len, from)) = s.recv_from(&mut buf) {
                    if outward { guest = Some(from); }
                    n += 1;
                    if n % 8 != 0 { queue.push_back((Instant::now() + Duration::from_millis(delay_ms + (n % 5) as u64 * 4), outward, buf[..len].to_vec())); }
                }
            }
            while queue.front().is_some_and(|q| q.0 <= Instant::now()) {
                let (_, outward, data) = queue.pop_front().unwrap();
                if outward { back.send_to(&data, server).unwrap(); } else if let Some(g) = guest { front.send_to(&data, g).unwrap(); }
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    });
    addr
}

/// A full one-lap race between a host and a guest over a slow, lossy connection.
#[test]
fn both_sides_see_the_same_race() {
    let t = Rc::new(breakfast_rush());
    let stop = Arc::new(AtomicBool::new(false));
    let mut host = Host::new("HOST", 0, 1, 1, 0).unwrap();
    let mut guest = Client::new(bad_connection(local(host.port()), 40, stop.clone()), "GUEST", 1).unwrap();
    assert!(wait(3.0, || { host.poll(None); guest.poll(None); guest.status == Status::Joined }));
    host.start();
    assert!(wait(3.0, || { host.poll(None); guest.poll(None); guest.race_no() == 1 }));
    assert_eq!(guest.lobby.as_ref().unwrap().map, 1);

    let slot = guest.lobby.as_ref().unwrap().slot;
    let mut a = race(&t, 1, HOST_SLOT, |i| i == slot);
    let mut b = race(&t, 1, slot, |i| i != slot);
    let (start, mut steps) = (Instant::now(), 0);
    let (mut errors, mut jumps) = (vec![], vec![]);
    let mut shown = b.cars[HOST_SLOT].pos;
    while !(0..CARS).all(|i| a.cars[i].finished.is_some() && b.cars[i].finished.is_some()) {
        assert!(start.elapsed().as_secs() < 170, "{:?} {:?}", a.cars.iter().map(|c| c.progress).collect::<Vec<_>>(), b.cars.iter().map(|c| c.progress).collect::<Vec<_>>());
        host.poll(Some(&mut a));
        guest.poll(Some((1, &mut b)));
        while (steps as f32) * DT < start.elapsed().as_secs_f32() {
            a.step(Input::default(), DT);
            b.step(Input::default(), DT);
            steps += 1;
            let now = b.cars[HOST_SLOT].pos + b.cars[HOST_SLOT].offset;
            if b.cars[HOST_SLOT].falling.is_none() && a.cars[HOST_SLOT].ghost == 0.0 && a.time > 2.0 { jumps.push(now.distance(shown)); }
            shown = now;
            if a.time > 2.0 && steps % 10 == 0 {
                assert!((a.clock - b.clock).abs() < 0.08, "clocks {} {}", a.clock, b.clock);
                for i in 0..CARS { if a.cars[i].falling.is_none() && b.cars[i].falling.is_none() { errors.push(a.cars[i].pos.distance(b.cars[i].pos)); } }
            }
        }
        std::thread::sleep(Duration::from_millis(4));
    }
    errors.sort_by(f32::total_cmp);
    jumps.sort_by(f32::total_cmp);
    let pc = |v: &[f32], p: f32| v[(v.len() as f32 * p) as usize];
    println!("position error: median {:.1}, 95% {:.1}; shown movement per step: median {:.1}, 99% {:.1}; round trip {:?}", pc(&errors, 0.5), pc(&errors, 0.95), pc(&jumps, 0.5), pc(&jumps, 0.99), guest.round_trip);
    assert!(pc(&errors, 0.5) < 15.0 && pc(&errors, 0.95) < 60.0);
    assert!(pc(&jumps, 0.99) < 20.0);
    assert_eq!(a.order(), b.order());
    for i in 0..CARS { assert_eq!(a.cars[i].laps.len(), 1); assert!((a.cars[i].finished.unwrap() - b.cars[i].finished.unwrap()).abs() < 0.01); }

    // When the guest leaves, the computer takes the car over.
    drop(guest);
    assert!(wait(6.0, || { host.poll(Some(&mut a)); !a.remote[slot] }));
    stop.store(true, Ordering::Relaxed);
}

#[test]
fn bonuses_used_on_one_computer_take_effect_on_the_others() {
    use on_table::sim::{Event, Item};
    let t = Rc::new(breakfast_rush());
    // The guest drives the last car; the host looks after the rest.
    let (mut guest, mut host) = (race(&t, 2, 3, |i| i != 3), race(&t, 2, 0, |i| i == 3));
    guest.autopilot = false;
    for r in [&mut guest, &mut host] { r.clock = COUNTDOWN; }
    let use_it = Input { item: true, ..Input::default() };

    guest.cars[3].item = Some(Item::Oil);
    guest.step(use_it, DT);
    for _ in 0..3 { host.apply(3, &guest.state(3), guest.clock); }
    assert_eq!((guest.slicks.len(), host.slicks.len()), (1, 1));
    assert!(host.slicks[0].pos.distance(guest.slicks[0].pos) < 5.0);
    host.step(Input::default(), DT);
    assert!(host.events.contains(&(3, Event::Use(Item::Oil))));

    // The car ahead belongs to the host, so the guest only says whom it aimed at.
    guest.cars[3].item = Some(Item::Snail);
    guest.step(use_it, DT);
    assert_eq!((guest.cars[3].aim, guest.cars[2].slow), (2, 0.0));
    host.apply(3, &guest.state(3), guest.clock);
    assert!(host.cars[2].slow > 2.0 && host.slicks.len() == 1);
    host.step(Input::default(), DT);
    assert!(host.events.contains(&(2, Event::Slowed)));
    // And the guest hears of it from the host.
    guest.apply(2, &host.state(2), host.clock);
    assert!(guest.cars[2].slow > 2.0);
}
