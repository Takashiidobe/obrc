use std::collections::HashMap;

use crate::{Count, Solver, StationResult, Temp, TempSum, round_mean_tenths};

#[derive(Default)]
pub struct BasicHashMapSolver {
    stats_by_station: HashMap<String, Stats>,
}

#[derive(Default, Clone, Copy)]
pub(crate) struct Stats {
    pub(crate) sum: TempSum,
    pub(crate) count: Count,
    pub(crate) min: Temp,
    pub(crate) max: Temp,
}

impl Stats {
    pub(crate) fn add(&mut self, temp: Temp) {
        if self.count == 0 {
            self.min = temp;
            self.max = temp;
        } else {
            self.min = self.min.min(temp);
            self.max = self.max.max(temp);
        }

        self.sum += TempSum::from(temp);
        self.count += 1;
    }

    pub(crate) fn into_result(self, station: String) -> StationResult {
        StationResult {
            station,
            min: self.min,
            mean: round_mean_tenths(self.sum, self.count),
            max: self.max,
        }
    }
}

impl Solver for BasicHashMapSolver {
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
