//! What the player has achieved, and what that has unlocked.
use crate::sim::car::PLAIN;
use crate::tracks::{self, MAPS};
use std::collections::BTreeSet;

/// Wins on the hardest level, or medals against the clock, that a car costs.
pub const CAR_GOAL: usize = 3;
pub const RACER: usize = PLAIN;
pub const TRUCK: usize = PLAIN + 1;
pub const CHAMPION: usize = PLAIN + 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reward { Map(usize), Car(usize), Mirror }

/// A set of notes: "kitchen" for a race won there, "hard:kitchen" for one won at the hardest level, "medal:kitchen" for
/// beating the target time, "cup" and "cup:hard" for championships.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Progress { notes: BTreeSet<String> }

impl Progress {
    pub fn parse(lines: &[String]) -> Progress { Progress { notes: lines.iter().cloned().collect() } }
    pub fn text(&self) -> String { self.notes.iter().map(|n| n.as_str()).collect::<Vec<_>>().join("\n") }

    fn has(&self, note: &str) -> bool { self.notes.contains(note) }
    pub fn won(&self, map: usize) -> bool { self.has(MAPS[map].id) }
    pub fn won_hard(&self, map: usize) -> bool { self.has(&format!("hard:{}", MAPS[map].id)) }
    pub fn medal(&self, map: usize) -> bool { self.has(&format!("medal:{}", MAPS[map].id)) }
    pub fn wins(&self) -> Vec<bool> { (0..MAPS.len()).map(|m| self.won(m)).collect() }
    pub fn hard_wins(&self) -> usize { (0..MAPS.len()).filter(|&m| self.won_hard(m)).count() }
    pub fn medals(&self) -> usize { (0..MAPS.len()).filter(|&m| self.medal(m)).count() }

    /// Number of maps, counted from the first, that can be chosen.
    pub fn open(&self) -> usize { tracks::open(&self.wins()) }
    pub fn mirror(&self) -> bool { self.has("cup") }
    pub fn car(&self, paint: usize) -> bool {
        match paint {
            RACER => self.hard_wins() >= CAR_GOAL,
            TRUCK => self.medals() >= CAR_GOAL,
            CHAMPION => self.has("cup:hard"),
            _ => true,
        }
    }

    fn rewards(&self) -> Vec<Reward> {
        let maps = (0..self.open()).filter(|&m| MAPS[m].locked).map(Reward::Map);
        let cars = [RACER, TRUCK, CHAMPION].into_iter().filter(|&c| self.car(c)).map(Reward::Car);
        maps.chain(cars).chain(self.mirror().then_some(Reward::Mirror)).collect()
    }

    /// Writes a note down. Returns what it unlocked.
    fn add(&mut self, notes: &[String]) -> Vec<Reward> {
        let before = self.rewards();
        self.notes.extend(notes.iter().cloned());
        self.rewards().into_iter().filter(|r| !before.contains(r)).collect()
    }

    pub fn race_won(&mut self, map: usize, hard: bool) -> Vec<Reward> {
        let id = MAPS[map].id;
        self.add(&[Some(id.to_string()), hard.then(|| format!("hard:{id}"))].into_iter().flatten().collect::<Vec<_>>())
    }
    pub fn cup_won(&mut self, hard: bool) -> Vec<Reward> {
        self.add(&[Some("cup".to_string()), hard.then(|| "cup:hard".to_string())].into_iter().flatten().collect::<Vec<_>>())
    }
    pub fn medal_won(&mut self, map: usize) -> Vec<Reward> { self.add(&[format!("medal:{}", MAPS[map].id)]) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewards_come_once_and_for_the_right_things() {
        let mut p = Progress::default();
        let locked = MAPS.iter().position(|m| m.locked).unwrap();
        assert!(!p.mirror() && !p.car(RACER) && !p.car(TRUCK) && !p.car(CHAMPION) && p.car(0) && p.open() == locked);
        for m in 0..locked {
            let got = p.race_won(m, false);
            assert_eq!(got, if m + 1 == locked { vec![Reward::Map(locked)] } else { vec![] });
        }
        assert_eq!(p.race_won(0, false), vec![]);
        assert_eq!(p.race_won(0, true), vec![]);
        assert_eq!(p.race_won(1, true), vec![]);
        assert_eq!(p.race_won(2, true), vec![Reward::Car(RACER)]);
        assert_eq!(p.medal_won(0), vec![]);
        assert_eq!(p.medal_won(0), vec![]);
        assert_eq!(p.medal_won(3), vec![]);
        assert_eq!(p.medal_won(4), vec![Reward::Car(TRUCK)]);
        assert_eq!(p.cup_won(false), vec![Reward::Mirror]);
        assert_eq!(p.cup_won(true), vec![Reward::Car(CHAMPION)]);
        assert_eq!(p.cup_won(true), vec![]);
    }

    #[test]
    fn notes_survive_saving_and_old_files_still_count() {
        let mut p = Progress::default();
        p.race_won(1, true);
        p.cup_won(false);
        let lines: Vec<String> = p.text().lines().map(String::from).collect();
        assert_eq!(Progress::parse(&lines), p);
        // The file as the first version of the game wrote it.
        let old = Progress::parse(&["kitchen".into(), "desk".into()]);
        assert!(old.won(0) && old.won(1) && !old.won(2) && !old.won_hard(0));
    }
}
