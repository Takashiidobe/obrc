use std::{
    env,
    fs::File,
    io::{self, BufRead, BufReader, BufWriter, Write},
    path::Path,
};

const DEFAULT_ROWS: usize = 1_000_000;
const DEFAULT_STATIONS: &str = "weather_stations.csv";
const DEFAULT_MEASUREMENTS: &str = "measurements.txt";

#[derive(Clone)]
struct Station {
    name: String,
    mean_temp: f64,
}

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / ((1_u64 << 53) as f64)
    }
}

fn main() -> io::Result<()> {
    let mut args = env::args().skip(1);

    match args.next().as_deref() {
        Some("-h" | "--help" | "help") => {
            print_usage();
            Ok(())
        }
        first => {
            let rows = first.map(parse_rows).transpose()?.unwrap_or(DEFAULT_ROWS);
            let output = args
                .next()
                .unwrap_or_else(|| DEFAULT_MEASUREMENTS.to_string());

            generate_measurements(rows, DEFAULT_STATIONS, &output)
        }
    }
}

fn print_usage() {
    eprintln!("Usage:");
    eprintln!("  cargo run --release --bin generate -- [rows] [output]");
}

fn parse_rows(value: &str) -> io::Result<usize> {
    value.parse().map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("invalid row count {value:?}: {error}"),
        )
    })
}

fn generate_measurements(rows: usize, station_path: &str, output_path: &str) -> io::Result<()> {
    let stations = read_stations(station_path)?;
    if stations.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("no stations found in {station_path}"),
        ));
    }

    let file = File::create(output_path)?;
    let mut writer = BufWriter::with_capacity(8 * 1024 * 1024, file);
    let mut rng = Rng::new(0x1b1c_2024);

    for _ in 0..rows {
        let station = &stations[(rng.next_u64() as usize) % stations.len()];
        let temp = sample_temperature_tenths(station.mean_temp, &mut rng);
        writeln!(
            writer,
            "{};{}",
            station.name,
            format_temperature_tenths(temp)
        )?;
    }

    writer.flush()?;
    eprintln!("wrote {rows} rows to {output_path}");
    Ok(())
}

fn read_stations(path: impl AsRef<Path>) -> io::Result<Vec<Station>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut stations = Vec::new();

    for line in reader.lines() {
        let line = line?;
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let Some((name, latitude)) = line.split_once(';') else {
            continue;
        };
        let latitude: f64 = latitude.parse().map_err(|error| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("invalid latitude for {name:?}: {error}"),
            )
        })?;

        stations.push(Station {
            name: name.to_string(),
            mean_temp: estimate_mean_temp(name, latitude),
        });
    }

    Ok(stations)
}

fn estimate_mean_temp(name: &str, latitude: f64) -> f64 {
    let hash_offset = (stable_hash(name) % 80) as f64 / 10.0 - 4.0;
    (30.0 - latitude.abs() * 0.45 + hash_offset).clamp(-15.0, 32.0)
}

fn stable_hash(value: &str) -> u64 {
    value
        .bytes()
        .fold(14_695_981_039_346_656_037, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(1_099_511_628_211)
        })
}

fn sample_temperature_tenths(mean_temp: f64, rng: &mut Rng) -> i32 {
    let mut noise = 0.0;
    for _ in 0..6 {
        noise += rng.next_f64();
    }

    ((mean_temp + (noise - 3.0) * 8.0).clamp(-99.9, 99.9) * 10.0).round() as i32
}

fn format_temperature_tenths(temp: i32) -> String {
    format!("{:.1}", temp as f64 / 10.0)
}
