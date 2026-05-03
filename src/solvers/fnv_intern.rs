use fnv::FnvHashMap;

use crate::{
    Solver, StationResult, Temp,
    solvers::{basic_hashmap::Stats, fnv_hashmap::EXPECTED_STATIONS},
};

pub struct FnvInternSolver {
    station_ids: FnvHashMap<Vec<u8>, usize>,
    stations: Vec<Vec<u8>>,
    stats: Vec<Stats>,
}

impl Default for FnvInternSolver {
    fn default() -> Self {
        Self {
            station_ids: FnvHashMap::with_capacity_and_hasher(
                EXPECTED_STATIONS,
                Default::default(),
            ),
            stations: Vec::with_capacity(EXPECTED_STATIONS),
            stats: Vec::with_capacity(EXPECTED_STATIONS),
        }
    }
}

impl Solver for FnvInternSolver {
    fn process(&mut self, station: &str, temp: Temp) {
        self.process_bytes(station.as_bytes(), temp)
            .expect("station names from &str are valid bytes");
    }

    fn process_bytes(&mut self, station: &[u8], temp: Temp) -> std::io::Result<()> {
        let id = match self.station_ids.get(station) {
            Some(&id) => id,
            None => {
                let id = self.stations.len();
                let station = station.to_vec();

                self.station_ids.insert(station.clone(), id);
                self.stations.push(station);
                self.stats.push(Stats::default());
                id
            }
        };

        self.stats[id].add(temp);
        Ok(())
    }

    fn finish(self) -> Vec<StationResult> {
        let mut results = Vec::with_capacity(self.stations.len());
        for (station, stats) in self.stations.into_iter().zip(self.stats) {
            let station = String::from_utf8(station).expect("station names are valid UTF-8");
            results.push(stats.into_result(station));
        }

        results.sort_unstable_by(|left, right| left.station.cmp(&right.station));
        results
    }
}
