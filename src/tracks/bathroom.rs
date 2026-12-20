use crate::sim::shape::Shape;
use crate::sim::track::{Builder, Goo, Kind::*, Ramp, Roller, Theme, Track, GAP_RAMP_HEIGHT};
use macroquad::math::{vec2, Vec2};
use std::f32::consts::{FRAC_PI_2 as ACROSS, PI};

/// Washstand, washing machine and two cabinets. Sponges throw cars over toothpaste tubes, hair dryers blow them aside.
pub fn morning_rush() -> Track {
    let mut b = Builder::new(Theme::Bathroom, 150.0, 0.9, &[
        (1500.0, 520.0), (2600.0, 480.0), (3700.0, 600.0), (4500.0, 700.0), (5310.0, 700.0), // 0-4, start, jump at 4
        (5950.0, 700.0), (6450.0, 1000.0), (6150.0, 1650.0), (5850.0, 2200.0), (6350.0, 2640.0), // 5-9, washing machine
        (6880.0, 2200.0), (6850.0, 1400.0), (7050.0, 700.0), (7600.0, 520.0), (7880.0, 1100.0), // 10-14
        (7780.0, 1900.0), (7760.0, 3010.0), (7760.0, 3800.0), (7800.0, 4700.0), (7350.0, 5450.0), // 15-19, jump at 16
        (6600.0, 5600.0), (6300.0, 4950.0), (6600.0, 4200.0), (6100.0, 3600.0), (5400.0, 3750.0), // 20-24, right cabinet
        (5350.0, 4500.0), (5500.0, 5250.0), (4900.0, 5700.0), (4200.0, 5350.0), (4300.0, 4700.0), // 25-29
        (4120.0, 4080.0), (3510.0, 3900.0), (2850.0, 3850.0), (2500.0, 4500.0), (2900.0, 5200.0), // 30-34, bridge at 31
        (2350.0, 5650.0), (1600.0, 5500.0), (1650.0, 4700.0), (1750.0, 3950.0), (1300.0, 3480.0), // 35-39, left cabinet
        (1000.0, 4200.0), (1000.0, 5000.0), (680.0, 5500.0), (380.0, 5000.0), (400.0, 4000.0), // 40-44
        (400.0, 2910.0), (400.0, 2150.0), (900.0, 1700.0), (1700.0, 1900.0), (2500.0, 2250.0), // 45-49, jump at 45
        (3400.0, 2250.0), (4300.0, 2150.0), (4750.0, 1750.0), (4250.0, 1330.0), (3000.0, 1400.0), // 50-54, washstand
        (2000.0, 1150.0), (1050.0, 1080.0), (480.0, 800.0), (800.0, 500.0), // 55-58
    ]);
    b.tables = vec![
        (vec2(0.0, 0.0), vec2(5200.0, 2800.0)),
        (vec2(5420.0, 0.0), vec2(8200.0, 2900.0)),
        (vec2(3620.0, 3120.0), vec2(8200.0, 6000.0)),
        (vec2(0.0, 3020.0), vec2(3400.0, 6000.0)),
    ];
    let (c, ang) = b.at(31.0, 0.0);
    b.decks = vec![Shape::Box { c, half: vec2(240.0, 95.0), ang }];
    for (x, y, ang) in [(5122.0, 702.0, 0.0), (7760.0, 2822.0, ACROSS), (400.0, 3098.0, -ACROSS)] {
        b.ramps.push(Ramp { pos: vec2(x, y), ang, half: vec2(80.0, 130.0), height: GAP_RAMP_HEIGHT });
    }
    b.boost(3.2, 0.0);
    b.boost(15.2, 0.0);
    b.boost(44.2, 0.0);

    // Sponges: the only way past the tubes is over them.
    b.sponge(17.6);
    b.sponge(49.5);
    b.sponge(25.4);

    // A shampoo bottle to jump, or to squeeze past.
    b.ramp(1.75, -45.0, vec2(75.0, 70.0), 56.0);
    b.on_track(Bottle, 1.88, -60.0, ACROSS, 125.0, 27.0);

    for (kind, u, tilt) in [
        (Toothbrush, 7.5, 0.1), (Comb, 11.5, 0.0), (Toothbrush, 22.5, 0.0), (Comb, 29.3, 0.1), (Toothbrush, 33.3, -0.1), (Toothbrush, 37.6, 0.0),
        (Comb, 40.5, 0.0), (Toothbrush, 53.5, 0.1),
    ] { b.on_track(kind, u, 0.0, ACROSS + tilt, 165.0, 12.0); }

    b.puddle(Goo::Foam, 9.3, 15.0, 85.0);
    b.puddle(Goo::Water, 13.6, -25.0, 85.0);
    b.puddle(Goo::Toothpaste, 20.5, 75.0, 56.0);
    b.puddle(Goo::Foam, 27.4, 20.0, 85.0);
    b.puddle(Goo::Toothpaste, 34.6, -75.0, 56.0);
    b.puddle(Goo::Water, 42.0, 30.0, 80.0);
    b.puddle(Goo::Water, 47.2, -20.0, 85.0);
    b.puddle(Goo::Foam, 52.0, 25.0, 80.0);
    b.puddle(Goo::Toothpaste, 57.1, 78.0, 54.0);

    b.boost(23.7, 60.0);
    b.boost(36.6, -55.0);
    b.boost(55.6, 60.0);

    for (u, s) in [(18.6, -72.0), (19.2, 72.0), (54.3, -72.0), (54.7, 72.0), (38.5, 72.0)] { b.on_track(Soap, u, s, 0.4, 40.0, 26.0); }
    for (u, s) in [(6.5, 78.0), (28.4, -75.0), (32.5, 78.0), (48.3, 78.0)] { b.on_track(CottonPad, u, s, 0.0, 40.0, 40.0); }

    // Ducks on patrol.
    for (u, period) in [(10.5, 5.0), (35.5, 5.6), (56.0, 5.2)] {
        let (m, d) = b.at(u, 0.0);
        let side = Vec2::from_angle(d).perp();
        b.rollers.push(Roller { a: m - side * 185.0, b: m + side * 185.0, r: 42.0, period });
    }

    b.fan(Dryer, 3380.0, 985.0, -ACROSS, 560.0, 160.0, 950.0);
    b.fan(Dryer, 5870.0, 5180.0, PI, 560.0, 150.0, 800.0);

    // Washstand.
    b.prop(Sink, 2520.0, 1780.0, 0.0, 190.0, 190.0);
    b.prop(Cup, 3560.0, 1830.0, 0.5, 90.0, 90.0);
    b.prop(Jar, 3900.0, 1760.0, -0.2, 85.0, 85.0);
    b.prop(Candle, 1200.0, 2350.0, 0.0, 90.0, 90.0);
    b.prop(Towel, 1850.0, 2450.0, 0.06, 330.0, 200.0);
    b.prop(Perfume, 4920.0, 2420.0, 0.3, 100.0, 70.0);
    b.prop(Mirror, 2450.0, 800.0, 0.5, 100.0, 100.0);
    b.prop(Duck, 4280.0, 1020.0, 0.6, 75.0, 75.0);
    // Washing machine.
    b.prop(PaperRoll, 5720.0, 1270.0, 0.0, 115.0, 115.0);
    b.prop(Bottle, 7330.0, 1500.0, 1.5, 190.0, 60.0);
    b.prop(Towel, 7150.0, 2610.0, -0.1, 240.0, 130.0);
    b.prop(Jar, 7320.0, 2120.0, 0.2, 80.0, 80.0);
    b.prop(Candle, 6080.0, 170.0, 0.0, 70.0, 70.0);
    // Right cabinet.
    b.prop(Towel, 7130.0, 4500.0, 0.12, 270.0, 330.0);
    b.prop(Duck, 7150.0, 4650.0, 2.4, 130.0, 130.0);
    b.prop(Perfume, 7150.0, 4170.0, -0.2, 110.0, 75.0);
    b.prop(PaperRoll, 5880.0, 4200.0, 0.0, 115.0, 115.0);
    b.prop(Sink, 4840.0, 4680.0, 0.0, 200.0, 200.0);
    b.prop(Cup, 4750.0, 3560.0, 2.0, 95.0, 95.0);
    b.prop(Mirror, 5850.0, 5650.0, 2.5, 100.0, 100.0);
    b.prop(Candle, 7950.0, 5770.0, 0.0, 85.0, 85.0);
    // Left cabinet.
    b.prop(Jar, 2090.0, 4350.0, 0.1, 100.0, 100.0);
    b.prop(Perfume, 2060.0, 5080.0, 1.2, 110.0, 75.0);
    b.prop(PaperRoll, 2260.0, 3400.0, 0.0, 110.0, 110.0);
    b.prop(PaperRoll, 3180.0, 4500.0, 0.0, 110.0, 110.0);
    b.prop(Duck, 1290.0, 5780.0, -0.5, 80.0, 80.0);
    b.prop(Cup, 1330.0, 4600.0, -1.0, 80.0, 80.0);
    b.build()
}
