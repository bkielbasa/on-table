use crate::sim::shape::Shape;
use crate::sim::track::{Builder, Goo, Kind::{self, *}, Ramp, Roller, Theme, Track, GAP_RAMP_HEIGHT};
use macroquad::math::{vec2, Vec2};
use std::f32::consts::FRAC_PI_2 as ACROSS;

/// A ramp in front of the gap that the road crosses at `u`.
fn gap(b: &mut Builder, u: f32) {
    let mid = b.at(u, 0.0).0;
    let mut v = u;
    while b.at(v, 0.0).0.distance(mid) < 188.0 { v -= 0.002; }
    let (pos, ang) = b.at(v, 0.0);
    b.ramps.push(Ramp { pos, ang, half: vec2(80.0, 130.0), height: GAP_RAMP_HEIGHT });
}

/// Patio, garden table, picnic blanket and deck, with a stepping stone on the way. Four jumps, mushrooms to bounce
/// over the garden hose, mud, and ladybirds that take their time crossing.
pub fn garden_party() -> Track {
    let mut b = Builder::new(Theme::Garden, 150.0, 0.6, &[
        // Jumps at 13, 26, 40 and 53, a bridge at 28.
        (3900.0, 480.0), (2900.0, 540.0), (1900.0, 480.0), (1000.0, 540.0), (470.0, 1050.0), (780.0, 1720.0), // 0-5
        (1550.0, 1700.0), (2200.0, 1180.0), (2950.0, 1450.0), (2850.0, 2200.0), (2050.0, 2500.0), (1200.0, 2250.0), // 6-11
        (560.0, 2600.0), (440.0, 3310.0), (430.0, 4000.0), (460.0, 4850.0), (900.0, 5500.0), (1600.0, 5300.0), // 12-17
        (1700.0, 4550.0), (2150.0, 3920.0), (2900.0, 3930.0), (3250.0, 4600.0), (2800.0, 5300.0), (2450.0, 5950.0), // 18-23
        (3050.0, 6380.0), (3700.0, 6120.0), (4510.0, 6050.0), (5120.0, 6050.0), (5730.0, 6050.0), (6500.0, 6060.0), // 24-29
        (7400.0, 6300.0), (8250.0, 6050.0), (8400.0, 5300.0), (7700.0, 4900.0), (6900.0, 5200.0), (6270.0, 4750.0), // 30-35
        (6500.0, 4130.0), (7200.0, 4050.0), (7900.0, 4280.0), (8370.0, 3950.0), (8400.0, 3410.0), (8390.0, 2800.0), // 36-41
        (8420.0, 1900.0), (8400.0, 1050.0), (7850.0, 560.0), (7250.0, 950.0), (7350.0, 1700.0), (6950.0, 2450.0), // 42-47
        (6200.0, 2650.0), (5720.0, 2050.0), (6100.0, 1350.0), (6450.0, 780.0), (5950.0, 480.0), (5110.0, 470.0), // 48-53
        (4500.0, 470.0), // 54-54
    ]);
    b.tables = vec![
        (vec2(0.0, 0.0), vec2(5000.0, 3200.0)),
        (vec2(5220.0, 0.0), vec2(8900.0, 3300.0)),
        (vec2(5840.0, 3520.0), vec2(8900.0, 6800.0)),
        (vec2(0.0, 3420.0), vec2(4400.0, 6800.0)),
        (vec2(4620.0, 5600.0), vec2(5620.0, 6500.0)),
    ];
    let (c, ang) = b.at(28.0, 0.0);
    b.decks = vec![Shape::Box { c, half: vec2(240.0, 95.0), ang }];
    for u in [13.0, 26.0, 40.0, 53.0] {
        gap(&mut b, u);
        b.boost(u - 0.8, 0.0);
    }

    for u in [2.5, 20.5, 37.5] { b.spring(u, Hose); }

    // Carrots to jump, or to squeeze past.
    for (u, side) in [(9.5, -45.0), (30.5, 45.0)] {
        b.ramp(u, side, vec2(75.0, 70.0), 56.0);
        b.on_track(Carrot, u + 0.16, side * 1.3, ACROSS, 125.0, 27.0);
    }

    for (u, tilt) in [(5.5, 0.1), (8.4, 0.0), (11.4, -0.1), (15.5, 0.0), (18.5, 0.1), (22.5, 0.0), (31.5, 0.0), (34.5, -0.1), (42.5, 0.0), (47.5, 0.1), (50.5, 0.0)] {
        b.on_track(Twig, u, 0.0, ACROSS + tilt, 165.0, 14.0);
    }

    for (kind, u, side, r) in [
        (Goo::Mud, 4.5, 70.0, 56.0), (Goo::Water, 7.5, -20.0, 85.0), (Goo::Mud, 10.5, -75.0, 56.0), (Goo::Water, 16.5, 20.0, 85.0),
        (Goo::Mud, 19.3, 75.0, 56.0), (Goo::Water, 23.5, -20.0, 85.0), (Goo::Mud, 33.5, 75.0, 56.0), (Goo::Water, 36.4, 20.0, 80.0),
        (Goo::Mud, 43.5, -75.0, 56.0), (Goo::Water, 46.5, 25.0, 85.0), (Goo::Mud, 49.4, 70.0, 56.0),
    ] { b.puddle(kind, u, side, r); }

    b.boost(17.5, 55.0);
    b.boost(45.5, 60.0);

    let small: [(Kind, f32, f32); 10] = [
        (Acorn, 1.4, 74.0), (Pebble, 14.6, -72.0), (Pebble, 21.6, 72.0), (Acorn, 24.3, -74.0), (Pebble, 29.4, -74.0),
        (Pebble, 35.5, 72.0), (Acorn, 41.4, 74.0), (Pebble, 48.5, -72.0), (Acorn, 54.3, -70.0), (Pebble, 3.4, -72.0),
    ];
    for (kind, u, side) in small { b.on_track(kind, u, side, 0.4, 36.0, 36.0); }

    // Ladybirds out for a walk.
    for (u, period) in [(6.4, 6.0), (32.5, 6.6), (44.5, 6.2)] {
        let (m, d) = b.at(u, 0.0);
        let side = Vec2::from_angle(d).perp();
        b.rollers.push(Roller { a: m - side * 185.0, b: m + side * 185.0, r: 40.0, period });
    }

    // Patio.
    b.prop(FlowerPot, 310.0, 310.0, 0.0, 120.0, 120.0);
    b.prop(Gnome, 910.0, 1110.0, 2.4, 100.0, 100.0);
    b.prop(SeedPacket, 310.0, 1860.0, 0.3, 120.0, 85.0);
    b.prop(Leaf, 1460.0, 2810.0, 0.8, 120.0, 70.0);
    b.prop(Trowel, 1910.0, 2010.0, -0.4, 160.0, 48.0);
    b.prop(Leaf, 2310.0, 1610.0, -0.9, 120.0, 70.0);
    b.prop(SeedPacket, 2810.0, 2760.0, -0.2, 130.0, 90.0);
    b.prop(Leaf, 3110.0, 1010.0, 2.0, 110.0, 64.0);
    b.prop(Leaf, 3260.0, 2360.0, 0.3, 120.0, 70.0);
    b.prop(FlowerPot, 3410.0, 1460.0, 0.0, 130.0, 130.0);
    b.prop(Gnome, 3660.0, 1960.0, -0.6, 110.0, 110.0);
    b.prop(FlowerPot, 3810.0, 2510.0, 0.0, 120.0, 120.0);
    b.prop(FlowerPot, 4210.0, 1910.0, 0.0, 105.0, 105.0);
    b.prop(WateringCan, 4230.0, 2870.0, 0.2, 170.0, 110.0);
    b.prop(Apple, 4510.0, 1360.0, 0.0, 80.0, 80.0);
    // Garden table.
    b.prop(Leaf, 5530.0, 910.0, 0.5, 120.0, 70.0);
    b.prop(FlowerPot, 5530.0, 2660.0, 0.0, 120.0, 120.0);
    b.prop(FlowerPot, 6180.0, 2010.0, 0.0, 100.0, 100.0);
    b.prop(Gnome, 6480.0, 1560.0, 1.0, 100.0, 100.0);
    b.prop(Leaf, 6830.0, 3010.0, -0.4, 120.0, 70.0);
    b.prop(SeedPacket, 7180.0, 310.0, 0.15, 120.0, 85.0);
    b.prop(WateringCan, 7630.0, 2210.0, 0.4, 170.0, 110.0);
    b.prop(FlowerPot, 7680.0, 1110.0, 0.0, 130.0, 130.0);
    b.prop(Leaf, 7780.0, 3010.0, 1.2, 110.0, 64.0);
    b.prop(Trowel, 7830.0, 1660.0, 1.2, 160.0, 48.0);
    b.prop(FlowerPot, 8330.0, 310.0, 0.0, 110.0, 110.0);
    // Picnic blanket, then the deck.
    b.prop(Plate, 6150.0, 3830.0, -1.00, 150.0, 150.0);
    b.prop(Glass, 6150.0, 5280.0, 0.69, 70.0, 70.0);
    b.prop(Napkin, 6150.0, 6480.0, 0.38, 150.0, 110.0);
    b.prop(Apple, 6600.0, 5580.0, 0.08, 75.0, 75.0);
    b.prop(Bowl, 6700.0, 4580.0, -0.23, 130.0, 130.0);
    b.prop(Donut, 7100.0, 5780.0, -0.54, 70.0, 70.0);
    b.prop(Mug, 7250.0, 4530.0, -0.85, 85.0, 85.0);
    b.prop(Cookie, 7550.0, 5430.0, 0.85, 60.0, 60.0);
    b.prop(Leaf, 7850.0, 3830.0, 0.54, 120.0, 70.0);
    b.prop(FlowerPot, 310.0, 5530.0, -1.00, 115.0, 115.0);
    b.prop(Gnome, 310.0, 6080.0, 0.69, 100.0, 100.0);
    b.prop(Leaf, 710.0, 6480.0, 0.38, 120.0, 70.0);
    b.prop(WateringCan, 860.0, 3730.0, 0.08, 170.0, 110.0);
    b.prop(SeedPacket, 860.0, 4280.0, -0.23, 120.0, 85.0);
    b.prop(Trowel, 860.0, 5930.0, -0.54, 160.0, 48.0);
    b.prop(FlowerPot, 910.0, 4830.0, -0.85, 125.0, 125.0);
    b.prop(Leaf, 1260.0, 6330.0, 0.85, 120.0, 70.0);
    b.prop(Gnome, 1360.0, 3930.0, 0.54, 90.0, 90.0);
    b.build()
}
