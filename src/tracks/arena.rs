//! Small tables for battles: a ring of road for the computer drivers, and room to go anywhere.
use crate::sim::shape::Shape;
use crate::sim::track::{Builder, Goo, Kind::*, Track};
use macroquad::math::vec2;

/// One big board with a plate in the middle.
pub fn cutting_board() -> Track {
    let mut b = Builder::new(crate::sim::track::Theme::Kitchen, 150.0, 0.5, &[
        (1200.0, 520.0), (2200.0, 520.0), (3200.0, 520.0), (3880.0, 1000.0), (3880.0, 1600.0), (3880.0, 2200.0),
        (3200.0, 2680.0), (2200.0, 2680.0), (1200.0, 2680.0), (520.0, 2200.0), (520.0, 1600.0), (520.0, 1000.0),
    ]);
    b.tables = vec![(vec2(0.0, 0.0), vec2(4400.0, 3200.0))];
    b.puddle(Goo::Milk, 4.0, 0.0, 85.0);
    b.puddle(Goo::Honey, 10.0, 0.0, 60.0);
    b.puddle(Goo::Jam, 7.0, 70.0, 56.0);
    b.prop(Plate, 2200.0, 1600.0, 0.0, 300.0, 300.0);
    b.prop(Mug, 1450.0, 1250.0, 0.6, 100.0, 100.0);
    b.prop(Mug, 2950.0, 1950.0, -2.2, 100.0, 100.0);
    b.prop(Glass, 1500.0, 2050.0, 0.0, 70.0, 70.0);
    b.prop(Salt, 2900.0, 1150.0, 0.0, 60.0, 60.0);
    b.prop(Cookie, 2200.0, 1080.0, 0.3, 60.0, 60.0);
    b.prop(Donut, 2200.0, 2120.0, 0.0, 70.0, 70.0);
    b.prop(Napkin, 1050.0, 1650.0, 0.3, 150.0, 110.0);
    let mut t = b.build();
    t.crates.extend([(1150.0, 1150.0), (1700.0, 1650.0), (2700.0, 1550.0), (3250.0, 2050.0), (3300.0, 1100.0), (1150.0, 2150.0)].map(|(x, y)| vec2(x, y)));
    t
}

/// Two halves of a workbench joined by two rulers. The gap between them is not forgiving.
pub fn workbench() -> Track {
    let mut b = Builder::new(crate::sim::track::Theme::Garage, 150.0, 0.5, &[
        (900.0, 520.0), (1700.0, 520.0), (2410.0, 520.0), (3120.0, 520.0), (3920.0, 520.0), (4320.0, 1000.0), (4320.0, 2000.0),
        (3920.0, 2480.0), (3120.0, 2480.0), (2410.0, 2480.0), (1700.0, 2480.0), (900.0, 2480.0), (500.0, 2000.0), (500.0, 1000.0),
    ]);
    b.tables = vec![(vec2(0.0, 0.0), vec2(2300.0, 3000.0)), (vec2(2520.0, 0.0), vec2(4820.0, 3000.0))];
    b.decks = [2.0, 9.0].map(|u| { let (c, ang) = b.at(u, 0.0); Shape::Box { c, half: vec2(240.0, 100.0), ang } }).to_vec();
    b.puddle(Goo::Oil, 5.5, 0.0, 85.0);
    b.puddle(Goo::Grease, 12.5, 0.0, 60.0);
    b.prop(Tyre, 1150.0, 1500.0, 0.0, 220.0, 220.0);
    b.prop(Toolbox, 3670.0, 1500.0, 0.1, 260.0, 160.0);
    b.prop(PaintCan, 1750.0, 1050.0, 0.0, 90.0, 90.0);
    b.prop(Nut, 1750.0, 1950.0, 0.4, 40.0, 40.0);
    b.prop(Gear, 3050.0, 1050.0, 0.0, 60.0, 60.0);
    b.prop(Battery, 3080.0, 1980.0, -0.2, 110.0, 70.0);
    b.prop(Rag, 1150.0, 900.0, 0.5, 150.0, 110.0);
    let mut t = b.build();
    t.crates.extend([(1150.0, 1050.0), (1150.0, 1950.0), (3670.0, 1050.0), (3670.0, 1950.0), (1850.0, 1500.0), (2970.0, 1500.0)].map(|(x, y)| vec2(x, y)));
    t
}
