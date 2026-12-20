use macroquad::math::{vec2, Vec2};
use on_table::sim::{car::*, race::*, track::*, DT};
use on_table::tracks::{bathroom::morning_rush, desk::overtime, garage::late_shift, garden::garden_party, kitchen::breakfast_rush, ARENAS, MAPS};
use std::rc::Rc;

fn run(car: &mut Car, t: &Track, input: Input, secs: f32) -> Vec<Event> {
    let mut out = vec![];
    for _ in 0..(secs / DT) as usize { car.step(input, t, &vec![Vec2::splat(-9999.0); t.rollers.len()], DT, &mut out); }
    out
}
const GO: Input = Input { throttle: 1.0, steer: 0.0, hop: false, item: false };

fn gap_ramps(t: &Track) -> Vec<Ramp> { t.ramps.iter().copied().filter(|r| r.height == GAP_RAMP_HEIGHT).collect() }

/// A car just before a ramp to another table, at a given speed.
fn at_gap(t: &Track, ramp: &Ramp, speed: f32) -> Car {
    let dir = Vec2::from_angle(ramp.ang);
    let start = ramp.pos - dir * 130.0;
    let i = (0..t.center.len()).min_by(|&a, &b| t.center[a].distance(start).total_cmp(&t.center[b].distance(start))).unwrap();
    let mut c = Car::new(t, i as f32 * STEP, 0.0);
    c.pos = start;
    c.heading = ramp.ang;
    c.vel = dir * speed;
    c
}

#[test]
fn track_is_long_and_road_stays_on_the_tables() {
    for map in &MAPS {
        println!("{}", map.name.0);
        let t = (map.build)();
        assert!(t.len() > 30000.0, "{}", t.len());
        for (i, &p) in t.center.iter().enumerate() {
            let gap = gap_ramps(&t).iter().any(|r| r.pos.distance(p) < 480.0) || t.decks.iter().any(|d| d.sdf(p) < 180.0);
            assert!(gap || t.edge_distance(p) > t.half_width, "sample {i} at {p}");
        }
    }
}

#[test]
fn scenery_keeps_off_the_road() {
    for map in &MAPS {
        println!("{}", map.name.0);
        let t = (map.build)();
        for p in t.props.iter().filter(|p| p.half.x > 80.0 && !matches!(p.kind, Kind::Napkin | Kind::Paper | Kind::Sticky | Kind::Rag | Kind::Blueprint | Kind::Leaf | Kind::SeedPacket | Kind::Coaster | Kind::Magazine | Kind::Puzzle | Kind::Needle | Kind::Remote | Kind::Newspaper | Kind::Crayon | Kind::Twig | Kind::Carrot | Kind::Hose | Kind::Wrench | Kind::Screwdriver | Kind::SprayCan | Kind::Pencil | Kind::Pen | Kind::Marker | Kind::Towel | Kind::Toothbrush | Kind::Comb | Kind::Tube | Kind::Bottle | Kind::Fork | Kind::Knife | Kind::Spoon | Kind::Chopstick | Kind::RollingPin | Kind::Baguette)) {
            let d = t.center.iter().map(|c| c.distance(p.pos)).fold(f32::MAX, f32::min);
            assert!(d - p.half.x.max(p.half.y) > 110.0, "{:?} at {} is {} from the road centre", p.kind, p.pos, d);
        }
    }
}

#[test]
fn every_respawn_point_is_safe() {
    for map in &MAPS {
        println!("{}", map.name.0);
        let t = (map.build)();
        for i in 0..t.center.len() {
            let p = t.center[t.respawn_index(i)];
            assert!(t.edge_distance(p) > 80.0);
            assert!(t.solids.iter().all(|s| s.shape.sdf(p) > 40.0));
        }
    }
}

#[test]
fn gap_jump_needs_speed() {
    for map in &MAPS {
        println!("{}", map.name.0);
        let t = (map.build)();
        assert!(gap_ramps(&t).len() >= 2);
        for r in gap_ramps(&t) {
            let mut fast = at_gap(&t, &r, 600.0);
            assert!(!run(&mut fast, &t, GO, 1.0).contains(&Event::Fall));
            assert!((fast.pos - r.pos).dot(Vec2::from_angle(r.ang)) > 300.0);
            let mut slow = at_gap(&t, &r, 200.0);
            let coast = Input { throttle: 0.2, ..GO };
            assert!(run(&mut slow, &t, coast, 2.5).contains(&Event::Fall));
        }
    }
}

#[test]
fn respawn_before_the_gap_leaves_enough_run_up() {
    for map in &MAPS {
        println!("{}", map.name.0);
        let t = (map.build)();
        for r in gap_ramps(&t) {
            let mut c = at_gap(&t, &r, 300.0);
            c.respawn(&t, &mut vec![]);
            // Steer along the road like a person would.
            for _ in 0..(5.0 / DT) as usize {
                let aim = t.center[t.wrap(c.sample() as isize + 9)] - c.pos;
                let steer = (c.forward().angle_between(aim) * 4.0).clamp(-1.0, 1.0);
                let mut ev = vec![];
                c.step(Input { steer, ..GO }, &t, &vec![Vec2::splat(-9999.0); t.rollers.len()], DT, &mut ev);
                assert!(!ev.contains(&Event::Fall), "fell at {}", c.pos);
                if (c.pos - r.pos).dot(Vec2::from_angle(r.ang)) > 350.0 { break; }
            }
            assert!((c.pos - r.pos).dot(Vec2::from_angle(r.ang)) > 300.0);
        }
    }
}

#[test]
fn hop_clears_cutlery_and_driving_into_it_does_not() {
    for map in &MAPS {
        println!("{}", map.name.0);
        let t = (map.build)();
        for hop in [true, false] {
            for low in &t.lows {
                let on_table::sim::shape::Shape::Capsule { a, b, .. } = *low else { panic!() };
                let mid = (a + b) * 0.5;
                let i = (0..t.center.len()).min_by(|&x, &y| t.center[x].distance(mid).total_cmp(&t.center[y].distance(mid))).unwrap();
                let mut c = Car::new(&t, i as f32 * STEP, 0.0);
                c.pos = mid - t.dirs[i] * 60.0;
                c.vel = t.dirs[i] * 500.0;
                let ev = run(&mut c, &t, Input { hop, ..GO }, 0.2);
                assert_eq!(ev.contains(&Event::Bump), !hop);
            }
        }
    }
}

#[test]
fn driving_off_the_edge_falls_and_comes_back() {
    let t = breakfast_rush();
    let mut c = Car::new(&t, 200.0, 0.0);
    c.heading = std::f32::consts::FRAC_PI_2;
    let ev = run(&mut c, &t, GO, 3.0);
    assert!(ev.contains(&Event::Fall) && ev.contains(&Event::Respawn));
}

#[test]
fn cutting_across_the_table_does_not_count() {
    for map in &MAPS {
        println!("{}", map.name.0);
        let t = (map.build)();
        let mut c = Car::new(&t, 100.0, 0.0);
        let before = c.progress;
        c.pos = t.center[t.center.len() / 2];
        run(&mut c, &t, Input::default(), 1.0);
        assert!((c.progress - before).abs() < 1.0);
        run(&mut c, &t, Input::default(), 2.0);
        assert!(c.progress < 400.0 && c.pos.distance(t.center[0]) < 1000.0);
    }
}

#[test]
fn reversing_over_the_start_line_gives_no_lap() {
    for map in &MAPS {
        println!("{}", map.name.0);
        let t = Rc::new((map.build)());
        let mut r = Race::new(t, Some(0), Difficulty::Easy, DEFAULT_LAPS, 1);
        for k in 0..(12.0 / DT) as usize {
            let throttle = if (k / 240) % 2 == 0 { 1.0 } else { -1.0 };
            r.step(Input { throttle, ..GO }, DT);
        }
        assert!(r.cars[0].laps.is_empty());
    }
}

#[test]
fn computer_drivers_finish_races_at_every_level() {
    for map in &MAPS {
        println!("{}", map.name.0);
        let t = Rc::new((map.build)());
        let mut average = vec![];
        for d in [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard] {
            let (mut total, mut falls, mut bumps, mut respawns) = (0.0, 0, 0, 0);
            let mut winners = [0; CARS];
            for seed in 0..8 {
                let mut r = Race::new(t.clone(), None, d, DEFAULT_LAPS, seed * 31 + 5);
                while r.cars.iter().any(|c| c.finished.is_none()) {
                    r.step(Input::default(), DT);
                    for e in &r.events {
                        match e.1 { Event::Fall => falls += 1, Event::Bump => bumps += 1, Event::Respawn => respawns += 1, _ => {} }
                    }
                    assert!(r.time < 800.0, "{d:?} seed {seed}: {:?}", r.cars.iter().map(|c| (c.progress / t.len(), c.pos)).collect::<Vec<_>>());
                }
                winners[r.order()[0]] += 1;
                total += r.cars.iter().map(|c| c.finished.unwrap()).sum::<f32>() / CARS as f32;
            }
            println!("{d:?}: mean race {:.1}s, per race falls {:.1} respawns {:.1} bumps {:.1}, winners {winners:?}", total / 8.0, falls as f32 / 8.0, respawns as f32 / 8.0, bumps as f32 / 8.0);
            average.push(total / 8.0);
            assert!(falls < 8 * 24, "too many falls: {falls}");
        }
        assert!(average[0] > average[1] && average[1] > average[2], "{average:?}");
    }
}

#[test]
fn race_ends_after_the_chosen_number_of_laps() {
    let t = Rc::new(breakfast_rush());
    for laps in [1, 2, MAX_LAPS] {
        let mut r = Race::new(t.clone(), None, Difficulty::Hard, laps, 3);
        while r.cars.iter().any(|c| c.finished.is_none()) {
            r.step(Input::default(), DT);
            assert!((0..CARS).all(|i| r.lap(i) <= laps));
            assert!(r.time < 250.0 * laps as f32);
        }
        assert!(r.cars.iter().all(|c| c.laps.len() == laps));
    }
}

#[test]
fn fans_push_cars_aside_but_not_out_of_control() {
    let t = overtime();
    assert!(!t.winds.is_empty());
    for w in &t.winds {
        let i = (0..t.center.len()).min_by(|&a, &b| t.center[a].distance(w.pos).total_cmp(&t.center[b].distance(w.pos))).unwrap();
        let mut c = Car::new(&t, (i as f32 - 12.0) * STEP, 0.0);
        c.vel = c.forward() * 550.0;
        let mut still = c.clone();
        let calm = { let mut t = overtime(); t.winds.clear(); t };
        run(&mut c, &t, GO, 0.8);
        run(&mut still, &calm, GO, 0.8);
        let push = (c.pos - still.pos).dot(Vec2::from_angle(w.ang));
        assert!(push > 25.0 && push < 130.0, "{push}");
    }
}

#[test]
fn sponges_throw_cars_over_the_tubes() {
    let t = morning_rush();
    assert!(!t.springs.is_empty());
    for s in &t.springs {
        let dir = Vec2::from_angle(s.ang);
        let i = (0..t.center.len()).min_by(|&a, &b| t.center[a].distance(s.pos).total_cmp(&t.center[b].distance(s.pos))).unwrap();
        for speed in [260.0, 400.0, 640.0, 850.0] {
            let mut c = Car::new(&t, i as f32 * STEP, 0.0);
            c.pos = s.pos - dir * 60.0;
            c.vel = dir * speed;
            let ev = run(&mut c, &t, GO, 0.75);
            assert!(ev.contains(&Event::Spring) && !ev.iter().any(|e| matches!(e, Event::Hit(_))), "{speed}: {ev:?}");
            assert!((c.pos - s.pos).dot(dir) > 120.0, "{speed}");
        }
    }
}

#[test]
fn magnets_bend_the_way_but_let_go() {
    let t = late_shift();
    let calm = { let mut t = late_shift(); t.magnets.clear(); t };
    assert!(!t.magnets.is_empty());
    for m in &t.magnets {
        let i = (0..t.center.len()).min_by(|&a, &b| t.center[a].distance(m.pos).total_cmp(&t.center[b].distance(m.pos))).unwrap();
        let mut c = Car::new(&t, (i as f32 - 12.0) * STEP, 0.0);
        c.vel = c.forward() * 550.0;
        let mut still = c.clone();
        run(&mut c, &t, GO, 0.8);
        run(&mut still, &calm, GO, 0.8);
        let push = (c.pos - still.pos).dot((m.pos - t.center[i]).normalize());
        assert!(push > 20.0 && push < 130.0, "{push}");
        // Stuck to the magnet, a car can still drive away.
        for k in 0..8 {
            let out = Vec2::from_angle(k as f32 * 0.785);
            let mut c = Car::new(&t, i as f32 * STEP, 0.0);
            c.pos = m.pos + out * 105.0;
            c.heading = out.to_angle();
            let start = c.pos;
            run(&mut c, &t, GO, 1.2);
            assert!((c.pos - start).dot(out) > 40.0, "stuck at {}", c.pos);
        }
    }
}

#[test]
fn every_map_has_boxes_in_clear_places() {
    for map in &MAPS {
        let t = (map.build)();
        println!("{}: {} boxes", map.name.0, t.crates.len());
        assert!(t.crates.len() >= 12, "{}", t.crates.len());
        for &p in &t.crates {
            assert!(t.edge_distance(p) > 60.0 && t.solids.iter().all(|s| s.shape.sdf(p) > 50.0) && t.goo_at(p).is_none(), "{p}");
        }
    }
}

/// A race just after the start signal.
fn started(t: &Rc<Track>) -> Race {
    let mut r = Race::new(t.clone(), Some(0), Difficulty::Easy, DEFAULT_LAPS, 1);
    r.clock = COUNTDOWN;
    r
}

#[test]
fn boxes_give_one_bonus_and_come_back() {
    let t = Rc::new(breakfast_rush());
    let mut r = started(&t);
    r.cars[0].pos = t.crates[0];
    r.step(Input::default(), DT);
    assert!(r.events.contains(&(0, Event::Crate)) && r.events.iter().any(|e| matches!(e, (0, Event::Pickup(_)))));
    let first = r.cars[0].item;
    assert!(first.is_some() && first != Some(Item::Snail), "the leader got {first:?}");
    assert_eq!(r.crates[0], CRATE_REST);
    // A second box changes nothing while the first bonus is kept.
    r.cars[0].pos = t.crates[1];
    r.step(Input::default(), DT);
    assert!(r.crates[1] > 0.0 && r.cars[0].item == first);
    for _ in 0..(CRATE_REST / DT) as usize + 2 { r.cars[0].pos = t.crates[5]; r.step(Input::default(), DT); }
    assert_eq!(r.crates[0], 0.0);
    // Without bonuses nothing is picked up.
    let mut plain = started(&t);
    plain.items = false;
    plain.cars[0].pos = t.crates[0];
    plain.step(Input::default(), DT);
    assert!(plain.cars[0].item.is_none() && plain.crates[0] == 0.0);
}

#[test]
fn oil_spins_the_next_car_unless_it_is_shielded() {
    let t = Rc::new(breakfast_rush());
    for shielded in [false, true] {
        let mut r = started(&t);
        r.cars[0].item = Some(Item::Oil);
        r.step(Input { item: true, ..Input::default() }, DT);
        assert!(r.events.contains(&(0, Event::Use(Item::Oil))) && r.cars[0].item.is_none() && r.cars[0].used == 1);
        let slick = r.slicks[0];
        assert!((r.cars[0].pos - slick.pos).dot(r.cars[0].forward()) > 30.0);
        // Its owner is safe for a moment.
        r.cars[0].pos = slick.pos;
        r.step(Input::default(), DT);
        assert_eq!(r.slicks.len(), 1);
        let ahead = r.cars[0].forward() * 300.0;
        r.cars[0].pos += ahead;
        r.cars[1].pos = slick.pos;
        r.cars[1].shield = if shielded { 3.0 } else { 0.0 };
        let heading = r.cars[1].heading;
        r.step(Input::default(), DT);
        assert!(r.slicks.is_empty());
        assert!(r.events.contains(&(1, if shielded { Event::Blocked } else { Event::Spin })), "{:?}", r.events);
        assert_eq!(r.cars[1].spin > 0.0, !shielded);
        assert_eq!(r.cars[1].shield, 0.0);
        if !shielded {
            // Exactly once round.
            r.cars[1].vel = Vec2::ZERO;
            let mut c = r.cars[1].clone();
            run(&mut c, &t, Input::default(), 1.0);
            assert!(((c.heading - heading) - std::f32::consts::TAU).abs() < 0.1, "{}", c.heading - heading);
        }
    }
}

#[test]
fn snail_slows_the_car_ahead_and_turbo_speeds_up() {
    let t = Rc::new(breakfast_rush());
    let mut r = started(&t);
    // The computer in second place uses it at once.
    r.cars[1].item = Some(Item::Snail);
    r.step(Input { throttle: 1.0, ..Input::default() }, DT);
    assert!(r.events.contains(&(0, Event::Slowed)) && r.cars[0].slow > 2.0 && r.cars[1].aim == 0, "{:?}", r.events);
    assert!(r.strikes.iter().any(|s| s.by == 1 && s.on == 0 && !s.blocked));
    let mut plain = started(&t);
    plain.step(GO, DT);
    for q in [&mut r, &mut plain] {
        q.cars[0].vel = q.cars[0].forward() * 600.0;
        for _ in 0..(0.4 / DT) as usize { q.step(GO, DT); }
    }
    assert!(r.cars[0].speed() < plain.cars[0].speed() * 0.5, "{} {}", r.cars[0].speed(), plain.cars[0].speed());
    // A snail costs its victim more than a thousand units of road.
    for q in [&mut r, &mut plain] { for _ in 0..(4.0 / DT) as usize { q.cars[0].step(GO, &t, &[], DT, &mut vec![]); } }
    let lost = plain.cars[0].progress - r.cars[0].progress;
    assert!(lost > 1000.0, "{lost}");

    // The leader's snail is not wasted: it goes to the car behind.
    let mut r = started(&t);
    r.cars[0].item = Some(Item::Snail);
    r.step(Input { item: true, ..GO }, DT);
    assert!(r.cars[0].item.is_none() && r.cars[1].slow > 2.0, "{:?}", r.events);

    let mut r = started(&t);
    r.cars[0].item = Some(Item::Turbo);
    r.step(Input { item: true, ..GO }, DT);
    assert!(r.cars[0].boost > 1.0);
}

#[test]
fn special_cars_drive_differently() {
    let t = breakfast_rush();
    let top = |paint: usize| {
        let mut c = Car::new(&t, 200.0, 0.0);
        c.tune = Tune::of(paint);
        c.vel = c.forward() * 660.0;
        let ev = run(&mut c, &t, GO, 0.5);
        assert!(!ev.iter().any(|e| matches!(e, Event::Hit(_) | Event::Bump)), "{ev:?}");
        c.speed()
    };
    let (plain, racer, truck) = (top(0), top(5), top(6));
    assert!(racer > plain + 20.0 && truck < plain - 10.0, "{plain} {racer} {truck}");
    assert_eq!(Tune::of(3), Tune::PLAIN);

    // Out of the mud.
    let g = garden_party();
    let mud = g.puddles.iter().find(|p| p.kind == Goo::Mud).unwrap().blobs[0].0;
    let i = (0..g.center.len()).min_by(|&a, &b| g.center[a].distance(mud).total_cmp(&g.center[b].distance(mud))).unwrap();
    let crawl = |paint: usize| {
        let mut c = Car::new(&g, i as f32 * STEP, 0.0);
        c.tune = Tune::of(paint);
        c.pos = mud;
        run(&mut c, &g, GO, 0.25);
        c.speed()
    };
    assert!(crawl(6) > crawl(0) * 1.15, "{} {}", crawl(6), crawl(0));
}

#[test]
fn a_computer_driver_laps_alone() {
    let mut wrong = false;
    for map in &MAPS {
        let t = Rc::new((map.build)());
        let mut best = vec![];
        for d in [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard] {
            let mut r = Race::alone(t.clone(), d);
            r.autopilot = true;
            assert_eq!(r.cars.len(), 1);
            while r.cars[0].laps.len() < 3 {
                r.step(Input::default(), DT);
                assert!(r.time < 600.0 && r.cars[0].item.is_none());
            }
            assert!((r.lap_time(0) - (r.time - r.cars[0].laps.iter().sum::<f32>())).abs() < 0.01);
            best.push(r.cars[0].laps.iter().copied().fold(f32::MAX, f32::min));
        }
        println!("{}: best laps {best:?}, medal at {}", map.id, map.medal);
        // The medal is within reach of anyone who can keep up with the best computer driver, and not a gift.
        wrong |= !(map.medal > best[2] * 1.01 && map.medal < best[2] * 1.1);
    }
    assert!(!wrong);
}

#[test]
fn teleport_jumps_ahead_and_a_trap_spins_whoever_takes_it() {
    let t = Rc::new(breakfast_rush());
    let mut r = started(&t);
    let before = r.cars[0].progress;
    r.cars[0].item = Some(Item::Teleport);
    r.step(Input { item: true, ..GO }, DT);
    let gain = r.cars[0].progress - before;
    assert!(gain > 300.0 && gain <= WARP + 20.0, "{gain}");
    assert!(r.events.iter().any(|e| matches!(e, (0, Event::Warp(_)))) && t.edge_distance(r.cars[0].pos) > 80.0);

    let mut r = started(&t);
    r.cars[0].item = Some(Item::Trap);
    r.step(Input { item: true, ..GO }, DT);
    assert!(r.slicks.len() == 1 && r.slicks[0].fake);
    r.cars[1].item = None;
    r.cars[1].pos = r.slicks[0].pos;
    r.step(GO, DT);
    assert!(r.events.contains(&(1, Event::Spin)) && r.slicks.is_empty(), "{:?}", r.events);
}

#[test]
fn a_rocket_hits_the_car_in_front_and_a_shock_those_around() {
    let t = Rc::new(breakfast_rush());
    let mut r = started(&t);
    let (p, f) = (r.cars[0].pos, r.cars[0].forward());
    r.cars[1].pos = p + f * 300.0;
    r.cars[2].pos = p - f * 300.0;
    r.cars[3].pos = p + f.perp() * 120.0;
    for c in &mut r.cars { c.item = None; c.vel = Vec2::ZERO; }
    r.cars[0].item = Some(Item::Rocket);
    r.step(Input { item: true, ..Input::default() }, DT);
    assert_eq!(r.shots.len(), 1);
    for _ in 0..(0.4 / DT) as usize { r.step(Input::default(), DT); if r.cars[1].spin > 0.0 { break; } }
    assert!(r.cars[1].spin > 0.0 && r.shots.is_empty() && r.cars[2].spin == 0.0 && r.cars[3].spin == 0.0);

    let mut r = started(&t);
    let p = r.cars[0].pos;
    r.cars[1].pos = p + vec2(0.0, SHOCK_REACH - 40.0);
    r.cars[2].pos = p + vec2(0.0, -SHOCK_REACH - 80.0);
    r.cars[0].item = Some(Item::Shock);
    r.step(Input { item: true, ..Input::default() }, DT);
    assert!(r.cars[1].spin > 0.0 && r.cars[2].spin == 0.0 && r.cars[0].spin == 0.0);
}

#[test]
fn a_battle_takes_lives_and_ends_with_one_car_left() {
    for arena in &ARENAS {
        println!("{}", arena.name.0);
        let t = Rc::new((arena.build)());
        assert!(t.crates.len() >= 12 && t.crates.iter().all(|&c| t.edge_distance(c) > 60.0 && t.solids.iter().all(|s| s.shape.sdf(c) > 30.0)));
        // A hit and a fall each cost a life.
        let mut r = Race::battle(t.clone(), Some(3), Difficulty::Normal, 3);
        r.clock = COUNTDOWN;
        assert_eq!(r.lives, vec![LIVES; CARS]);
        r.cars[0].item = Some(Item::Shock);
        r.cars[1].pos = r.cars[0].pos + vec2(0.0, 80.0);
        for _ in 0..(1.5 / DT) as usize { r.step(Input::default(), DT); if r.lives[1] < LIVES { break; } }
        assert_eq!(r.lives[1], LIVES - 1, "{:?}", r.events);
        r.cars[3].pos = vec2(-500.0, -500.0);
        for _ in 0..(0.5 / DT) as usize { r.step(Input::default(), DT); }
        assert_eq!(r.lives[3], LIVES - 1);

        // Left alone, the computer drivers fight it out.
        for seed in 1..4 {
            let mut r = Race::battle(t.clone(), None, Difficulty::Normal, seed);
            r.clock = COUNTDOWN;
            while !r.over() && r.time < 600.0 { r.step(Input::default(), DT); }
            println!("seed {seed}: over after {:.0}s, lives {:?}", r.time, r.lives);
            assert!(r.over(), "still fighting: {:?}", r.lives);
            let winner = r.order()[0];
            assert!(!r.out(winner) && r.cars[winner].finished.is_some() && r.events.contains(&(winner, Event::Finish)));
        }
    }
}
