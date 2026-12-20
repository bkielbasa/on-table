//! One file per map. To add a room, describe it with a `Builder` and list it here.
pub mod arena;
pub mod bathroom;
pub mod desk;
pub mod garage;
pub mod garden;
pub mod kitchen;
pub mod lounge;
pub mod playroom;

use crate::sim::Track;

pub struct Map {
    /// Name for files; never change it.
    pub id: &'static str,
    /// Name in English and in Polish.
    pub name: (&'static str, &'static str),
    /// Must be earned by winning a race on every map before it.
    pub locked: bool,
    /// Lap time to beat against the clock for a medal, in seconds.
    pub medal: f32,
    pub build: fn() -> Track,
}

pub const MAPS: [Map; 7] = [
    Map { id: "kitchen", name: ("KITCHEN - BREAKFAST RUSH", "KUCHNIA - ŚNIADANIOWY WYŚCIG"), locked: false, medal: 108.5, build: kitchen::breakfast_rush },
    Map { id: "desk", name: ("DESK - OVERTIME", "BIURKO - NADGODZINY"), locked: false, medal: 68.5, build: desk::overtime },
    Map { id: "bathroom", name: ("BATHROOM - MORNING RUSH", "ŁAZIENKA - PORANNA TOALETA"), locked: false, medal: 91.0, build: bathroom::morning_rush },
    Map { id: "garage", name: ("GARAGE - LATE SHIFT", "GARAŻ - NOCNA ZMIANA"), locked: false, medal: 100.5, build: garage::late_shift },
    Map { id: "garden", name: ("GARDEN - GARDEN PARTY", "OGRÓD - PIKNIK"), locked: true, medal: 84.0, build: garden::garden_party },
    Map { id: "lounge", name: ("LIVING ROOM - MOVIE NIGHT", "SALON - WIECZÓR FILMOWY"), locked: true, medal: 90.5, build: lounge::movie_night },
    Map { id: "playroom", name: ("PLAYROOM - PLAYTIME", "POKÓJ DZIECIĘCY - CZAS ZABAWY"), locked: true, medal: 100.5, build: playroom::playtime },
];

/// A small table for a battle.
pub struct Arena {
    pub name: (&'static str, &'static str),
    pub build: fn() -> Track,
}

pub const ARENAS: [Arena; 2] = [
    Arena { name: ("BATTLE - CUTTING BOARD", "BITWA - DESKA DO KROJENIA"), build: arena::cutting_board },
    Arena { name: ("BATTLE - WORKBENCH", "BITWA - STÓŁ WARSZTATOWY"), build: arena::workbench },
];

/// How many maps, counted from the first, can be chosen, given the maps a race has been won on.
pub fn open(wins: &[bool]) -> usize {
    (0..MAPS.len()).find(|&k| MAPS[k].locked && !wins[..k].iter().all(|&w| w)).unwrap_or(MAPS.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_locked_map_opens_after_winning_on_all_before_it() {
        let first = MAPS.iter().position(|m| m.locked).expect("a locked map");
        let mut wins = vec![false; MAPS.len()];
        for k in 0..first {
            assert_eq!(open(&wins), first);
            wins[k] = true;
        }
        assert!(open(&wins) > first);
        // Winning on a locked map itself, somebody else's choice, opens nothing.
        let mut wins = vec![false; MAPS.len()];
        wins[first] = true;
        assert_eq!(open(&wins), first);
    }
}
