//! A championship: one race on every map, with points for each.
use crate::sim::race::CARS;

/// For first to last place.
pub const POINTS: [u8; CARS] = [10, 6, 3, 1];

/// Everything is counted by place on the grid, which drivers keep throughout.
#[derive(Clone, Debug, PartialEq)]
pub struct Cup {
    /// The first so many maps are raced on.
    pub races: usize,
    /// Races already counted; also the map of the next one.
    pub round: usize,
    pub points: [u8; CARS],
    /// Points from the latest race.
    pub last: [u8; CARS],
}

impl Cup {
    pub fn new(races: usize) -> Cup { Cup { races, round: 0, points: [0; CARS], last: [0; CARS] } }

    pub fn done(&self) -> bool { self.round >= self.races }

    /// What a race that ends in this order brings each driver.
    pub fn gains(order: &[usize]) -> [u8; CARS] {
        let mut g = [0; CARS];
        for (&car, p) in order.iter().zip(POINTS) { g[car] = p; }
        g
    }

    pub fn count(&mut self, order: &[usize]) {
        if self.done() { return; }
        self.last = Cup::gains(order);
        for (sum, p) in self.points.iter_mut().zip(self.last) { *sum += p; }
        self.round += 1;
    }

    /// Drivers from first to last. Of two with equal points, the better one in the latest race leads.
    pub fn standings(&self) -> Vec<usize> {
        let mut o: Vec<usize> = (0..CARS).collect();
        o.sort_by_key(|&i| std::cmp::Reverse((self.points[i], self.last[i])));
        o
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn points_add_up_over_all_maps_and_then_stop() {
        let mut c = Cup::new(4);
        for _ in 0..4 {
            assert!(!c.done());
            c.count(&[2, 0, 3, 1]);
        }
        assert!(c.done());
        let n = 4;
        assert_eq!(c.points, [6 * n, n, 10 * n, 3 * n]);
        assert_eq!(c.standings(), [2, 0, 3, 1]);
        let end = c.clone();
        c.count(&[0, 1, 2, 3]);
        assert_eq!(c, end);
    }

    #[test]
    fn a_tie_goes_to_whoever_did_better_last() {
        let mut c = Cup::new(3);
        c.count(&[0, 1, 2, 3]);
        c.count(&[1, 0, 2, 3]);
        assert_eq!(c.points[0], c.points[1]);
        assert_eq!(c.standings()[..2], [1, 0]);
    }
}
