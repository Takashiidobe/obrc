use std::io;

pub mod fast;
pub mod input;
pub mod output;
pub mod runner;
pub mod solvers;

pub const DEFAULT_MEASUREMENTS: &str = "measurements.txt";

pub type Temp = i16;
pub type TempSum = i64;
pub type Count = u32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StationResult {
    pub station: String,
    pub min: Temp,
    pub mean: Temp,
    pub max: Temp,
}

pub trait Solver: Default {
    fn process(&mut self, station: &str, temp: Temp);
    fn process_bytes(&mut self, station: &[u8], temp: Temp) -> io::Result<()> {
        let station = std::str::from_utf8(station).map_err(|error| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("invalid station name UTF-8: {error}"),
            )
        })?;
        self.process(station, temp);
        Ok(())
    }

    fn finish(self) -> Vec<StationResult>;
}

pub fn not_found_error(path: &str, error: io::Error) -> io::Error {
    if error.kind() == io::ErrorKind::NotFound {
        io::Error::new(
            error.kind(),
            format!("{path} not found; run `cargo run --release --bin generate` first"),
        )
    } else {
        error
    }
}

pub fn round_mean_tenths(sum: TempSum, count: Count) -> Temp {
    (sum as f64 / f64::from(count)).round() as Temp
}

pub fn format_temperature_tenths(temp: Temp) -> String {
    let neg = temp < 0;
    let abs = temp.unsigned_abs();
    if neg {
        format!("-{}.{}", abs / 10, abs % 10)
    } else {
        format!("{}.{}", abs / 10, abs % 10)
    }
}
