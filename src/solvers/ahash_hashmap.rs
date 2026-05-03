use ahash::AHashMap;

use crate::{Solver, StationResult, Temp, solvers::basic_hashmap::Stats};

#[derive(Default)]
pub struct AHashMapSolver {
    stats_by_station: AHashMap<String, Stats>,
}

impl Solver for AHashMapSolver {
    fn process(&mut self, station: &str, temp: Temp) {
        if let Some(stats) = self.stats_by_station.get_mut(station) {
            stats.add(temp);
        } else {
            let mut stats = Stats::default();
            stats.add(temp);
            self.stats_by_station.insert(station.to_string(), stats);
        }
    }

    fn finish(self) -> Vec<StationResult> {
        let mut results: Vec<_> = self
            .stats_by_station
            .into_iter()
            .map(|(station, stats)| stats.into_result(station))
            .collect();

        results.sort_unstable_by(|left, right| left.station.cmp(&right.station));
        results
    }
}
