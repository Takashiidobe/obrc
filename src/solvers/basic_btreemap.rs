use std::collections::BTreeMap;

use crate::{Solver, StationResult, Temp, solvers::basic_hashmap::Stats};

#[derive(Default)]
pub struct BasicBTreeMapSolver {
    stats_by_station: BTreeMap<String, Stats>,
}

impl Solver for BasicBTreeMapSolver {
    fn process(&mut self, station: &str, temp: Temp) {
        self.stats_by_station
            .entry(station.to_string())
            .or_default()
            .add(temp);
    }

    fn finish(self) -> Vec<StationResult> {
        self.stats_by_station
            .into_iter()
            .map(|(station, stats)| stats.into_result(station))
            .collect()
    }
}
