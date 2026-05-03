use fnv::FnvHashMap;

use crate::{
    Solver, StationResult, Temp,
    solvers::{basic_hashmap::Stats, fnv_hashmap::EXPECTED_STATIONS},
};

pub struct FnvBytesSolver {
    stats_by_station: FnvHashMap<Vec<u8>, Stats>,
}

impl Default for FnvBytesSolver {
    fn default() -> Self {
        Self {
            stats_by_station: FnvHashMap::with_capacity_and_hasher(
                EXPECTED_STATIONS,
                Default::default(),
            ),
        }
    }
}

impl Solver for FnvBytesSolver {
    fn process(&mut self, station: &str, temp: Temp) {
        self.process_bytes(station.as_bytes(), temp)
            .expect("station names from &str are valid bytes");
    }

    fn process_bytes(&mut self, station: &[u8], temp: Temp) -> std::io::Result<()> {
        if let Some(stats) = self.stats_by_station.get_mut(station) {
            stats.add(temp);
        } else {
            let mut stats = Stats::default();
            stats.add(temp);
            self.stats_by_station.insert(station.to_vec(), stats);
        }

        Ok(())
    }

    fn finish(self) -> Vec<StationResult> {
        let mut results = Vec::with_capacity(self.stats_by_station.len());
        for (station, stats) in self.stats_by_station {
            let station = String::from_utf8(station).expect("station names are valid UTF-8");
            results.push(stats.into_result(station));
        }

        results.sort_unstable_by(|left, right| left.station.cmp(&right.station));
        results
    }
}
