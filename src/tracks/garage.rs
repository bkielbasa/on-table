use crate::sim::shape::Shape;
use crate::sim::track::{Builder, Goo, Kind::*, Ramp, Roller, Theme, Track, GAP_RAMP_HEIGHT};
use macroquad::math::{vec2, Vec2};
use std::f32::consts::FRAC_PI_2 as ACROSS;

/// Workbench, steel cabinet, tool chest and cutting mat. Magnets tug at the cars, saw blades cross the road,
/// and on the workbench the road crosses itself.
pub fn late_shift() -> Track {
    let mut b = Builder::new(Theme::Garage, 150.0, 0.9, &[
        // Jumps at 4, 15 and 45, a bridge at 25, the crossing at 49.5 and 57.2.
        (1400.0, 500.0), (2500.0, 480.0), (3600.0, 540.0), (4600.0, 650.0), (5710.0, 650.0), (6500.0, 650.0), // 0-5
        (7400.0, 520.0), (8050.0, 950.0), (7900.0, 1650.0), (7100.0, 1800.0), (6350.0, 2100.0), (6300.0, 2800.0), // 6-11
        (6900.0, 3200.0), (7550.0, 2850.0), (7950.0, 3250.0), (7960.0, 4010.0), (7950.0, 4850.0), (7850.0, 5700.0), // 12-17
        (7200.0, 6200.0), (6600.0, 5700.0), (6750.0, 4950.0), (6250.0, 4480.0), (5750.0, 4950.0), (5850.0, 5600.0), // 18-23
        (5600.0, 6050.0), (5090.0, 6150.0), (4450.0, 6130.0), (3850.0, 5750.0), (3950.0, 5100.0), (4500.0, 4650.0), // 24-29
        (4450.0, 3950.0), (3750.0, 3650.0), (3100.0, 4100.0), (3200.0, 4900.0), (3000.0, 5700.0), (2350.0, 6150.0), // 30-35
        (1750.0, 5750.0), (1900.0, 5000.0), (2350.0, 4350.0), (1900.0, 3700.0), (1200.0, 4000.0), (1180.0, 5000.0), // 36-41
        (860.0, 6060.0), (470.0, 5750.0), (420.0, 4700.0), (420.0, 3110.0), (430.0, 2250.0), (950.0, 1900.0), // 42-47
        (1600.0, 2350.0), (2150.0, 2150.0), (2700.0, 1580.0), (3400.0, 1250.0), (4300.0, 1200.0), (5100.0, 1550.0), // 48-53
        (5000.0, 2250.0), (4200.0, 2620.0), (3300.0, 2500.0), (2620.0, 2000.0), (1950.0, 1420.0), (1250.0, 1250.0), // 54-59
        (500.0, 1180.0), (400.0, 680.0), (800.0, 440.0), // 60-62
    ]);
    b.tables = vec![
        (vec2(0.0, 0.0), vec2(5600.0, 3000.0)),
        (vec2(5820.0, 0.0), vec2(8400.0, 3900.0)),
        (vec2(5200.0, 4120.0), vec2(8400.0, 6600.0)),
        (vec2(0.0, 3220.0), vec2(4980.0, 6600.0)),
    ];
    let (c, ang) = b.at(25.0, 0.0);
    b.decks = vec![Shape::Box { c, half: vec2(240.0, 95.0), ang }];
    for (x, y, ang) in [(5522.0, 650.0, 0.0), (7960.0, 3822.0, ACROSS), (420.0, 3298.0, -ACROSS)] {
        b.ramps.push(Ramp { pos: vec2(x, y), ang, half: vec2(80.0, 130.0), height: GAP_RAMP_HEIGHT });
    }
    b.boost(3.2, 0.0);
    b.boost(14.2, 0.0);
    b.boost(44.3, 0.0);

    // Spray cans to jump, or to squeeze past.
    for (u, side) in [(1.6, 45.0), (51.5, -45.0)] {
        b.ramp(u, side, vec2(75.0, 70.0), 56.0);
        b.on_track(SprayCan, u + 0.14, side * 1.3, ACROSS, 125.0, 27.0);
    }

    for (kind, u, tilt) in [
        (Wrench, 6.5, 0.1), (Screwdriver, 9.5, 0.0), (Wrench, 17.5, -0.1), (Screwdriver, 22.0, 0.0), (Wrench, 28.5, 0.0),
        (Screwdriver, 33.4, 0.1), (Wrench, 37.5, 0.0), (Screwdriver, 47.5, 0.0), (Wrench, 54.5, 0.1), (Screwdriver, 58.6, 0.0),
    ] { b.on_track(kind, u, 0.0, ACROSS + tilt, 165.0, 14.0); }

    b.puddle(Goo::Oil, 8.0, -20.0, 85.0);
    b.puddle(Goo::Grease, 11.5, 75.0, 56.0);
    b.puddle(Goo::Paint, 18.6, -75.0, 56.0);
    b.puddle(Goo::Oil, 21.2, 20.0, 80.0);
    b.puddle(Goo::Oil, 30.5, -25.0, 85.0);
    b.puddle(Goo::Paint, 35.4, 75.0, 56.0);
    b.puddle(Goo::Grease, 40.3, -75.0, 56.0);
    // Right in the middle of the crossing.
    b.puddle(Goo::Oil, 49.5, 0.0, 70.0);
    b.puddle(Goo::Oil, 53.5, 25.0, 85.0);

    b.boost(12.6, -55.0);
    b.boost(26.5, 0.0);
    b.boost(36.5, 60.0);
    b.boost(55.7, 60.0);

    for (u, s) in [(7.3, 72.0), (19.4, 72.0), (27.5, -74.0), (34.2, -74.0), (46.6, 74.0), (60.5, -74.0)] { b.on_track(Nut, u, s, 0.3, 36.0, 36.0); }
    for (u, s) in [(13.3, 74.0), (39.4, 74.0)] { b.on_track(Gear, u, s, 0.0, 42.0, 42.0); }
    for (u, s) in [(10.5, -74.0), (23.4, 72.0), (31.5, 74.0), (56.1, -74.0)] { b.on_track(SparkPlug, u, s, 0.5, 46.0, 19.0); }

    // Saw blades going to and fro in their slots.
    for (u, period) in [(5.5, 4.6), (16.3, 5.0), (29.5, 5.4), (38.5, 5.0), (52.6, 4.6)] {
        let (m, d) = b.at(u, 0.0);
        let side = Vec2::from_angle(d).perp();
        b.rollers.push(Roller { a: m - side * 190.0, b: m + side * 190.0, r: 48.0, period });
    }

    b.magnet(3800.0, 900.0, -ACROSS);
    b.magnet(7550.0, 5200.0, 0.0);
    b.magnet(770.0, 4650.0, ACROSS * 2.0);

    // Workbench.
    b.prop(Tyre, 420.0, 1700.0, 0.2, 170.0, 170.0);
    b.prop(PaintCan, 1000.0, 2500.0, 0.2, 115.0, 115.0);
    b.prop(PaintCan, 1270.0, 2720.0, -0.4, 100.0, 100.0);
    b.prop(Toolbox, 1450.0, 1700.0, 0.12, 200.0, 115.0);
    b.prop(Battery, 2200.0, 900.0, -0.15, 150.0, 100.0);
    b.prop(Hammer, 2350.0, 2700.0, 0.25, 190.0, 62.0);
    b.prop(Jerrycan, 3150.0, 1920.0, 0.2, 170.0, 125.0);
    b.prop(Blueprint, 3900.0, 1920.0, -0.12, 360.0, 230.0);
    b.prop(Mug, 3680.0, 1800.0, 2.6, 88.0, 88.0);
    b.prop(TapeMeasure, 4150.0, 2060.0, 0.5, 75.0, 70.0);
    b.prop(Gear, 4600.0, 1750.0, 0.0, 105.0, 105.0);
    b.prop(PaintCan, 5300.0, 1080.0, 0.5, 105.0, 105.0);
    b.prop(Rag, 5250.0, 2720.0, 0.4, 190.0, 140.0);
    // Steel cabinet.
    b.prop(Tyre, 6650.0, 1220.0, 0.0, 215.0, 215.0);
    b.prop(PaintCan, 6080.0, 1250.0, -0.2, 110.0, 110.0);
    b.prop(Donut, 8190.0, 230.0, 0.0, 70.0, 70.0);
    b.prop(Rag, 7350.0, 1150.0, 0.2, 230.0, 160.0);
    b.prop(TapeMeasure, 7380.0, 1130.0, -0.4, 85.0, 78.0);
    b.prop(Toolbox, 6850.0, 2480.0, -0.2, 210.0, 120.0);
    b.prop(Battery, 7600.0, 2280.0, 0.15, 150.0, 100.0);
    b.prop(Jerrycan, 6130.0, 3450.0, 1.3, 175.0, 125.0);
    b.prop(Blueprint, 7080.0, 3620.0, 0.08, 300.0, 190.0);
    b.prop(Hammer, 7100.0, 3640.0, -0.5, 170.0, 56.0);
    // Tool chest.
    b.prop(Gear, 5420.0, 4330.0, 0.0, 90.0, 90.0);
    b.prop(Tyre, 6230.0, 5230.0, 0.0, 200.0, 200.0);
    b.prop(PaintCan, 6120.0, 6320.0, 0.3, 110.0, 110.0);
    b.prop(Rag, 7150.0, 5650.0, 0.9, 170.0, 130.0);
    b.prop(Battery, 7350.0, 4420.0, 0.1, 160.0, 105.0);
    b.prop(PaintCan, 6950.0, 4370.0, -0.5, 100.0, 100.0);
    b.prop(Mug, 8100.0, 6330.0, 0.8, 90.0, 90.0);
    // Cutting mat.
    b.prop(TapeMeasure, 900.0, 3500.0, 0.3, 90.0, 82.0);
    b.prop(PaintCan, 1620.0, 4350.0, 0.1, 105.0, 105.0);
    b.prop(Hammer, 1520.0, 6380.0, 0.1, 180.0, 60.0);
    b.prop(Toolbox, 2430.0, 5350.0, 1.35, 200.0, 115.0);
    b.prop(Jerrycan, 2780.0, 4800.0, 1.7, 160.0, 115.0);
    b.prop(Blueprint, 2850.0, 3550.0, -0.06, 290.0, 190.0);
    b.prop(Gear, 2700.0, 3560.0, 0.0, 85.0, 85.0);
    b.prop(Tyre, 3560.0, 4620.0, 0.0, 215.0, 215.0);
    b.prop(Battery, 4400.0, 5400.0, 0.5, 150.0, 100.0);
    b.prop(PaintCan, 3450.0, 6250.0, 0.2, 110.0, 110.0);
    b.build()
}
