use std::{env, io};

use obrc::{DEFAULT_MEASUREMENTS, fast};

fn main() -> io::Result<()> {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("-h" | "--help" | "help") => {
            eprintln!("Usage: fast-par [measurements] [threads] [output]");
            Ok(())
        }
        first => {
            let input = first.unwrap_or(DEFAULT_MEASUREMENTS);
            let threads = args
                .next()
                .map(|s| parse_threads(&s))
                .transpose()?
                .unwrap_or_else(default_threads);
            let output = args.next();
            fast::run_parallel_borrowed_mmap(input, output.as_deref(), threads)
        }
    }
}

fn default_threads() -> usize {
    std::thread::available_parallelism().map_or(1, usize::from)
}

fn parse_threads(value: &str) -> io::Result<usize> {
    value.parse().map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("invalid thread count {value:?}: {error}"),
        )
    })
}
