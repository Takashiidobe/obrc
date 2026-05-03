use fnv::FnvHashMap;

use crate::{Solver, StationResult, Temp, solvers::basic_hashmap::Stats};

pub(crate) const EXPECTED_STATIONS: usize = 50_000;

pub struct FnvHashMapSolver {
    stats_by_station: FnvHashMap<String, Stats>,
}

impl Default for FnvHashMapSolver {
    fn default() -> Self {
        Self {
            stats_by_station: FnvHashMap::with_capacity_and_hasher(
                EXPECTED_STATIONS,
                Default::default(),
            ),
        }
    }
}

impl Solver for FnvHashMapSolver {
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
