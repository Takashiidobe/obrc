use std::{env, io};

use obrc::{DEFAULT_MEASUREMENTS, runner, solvers::basic_hashmap::BasicHashMapSolver};

fn main() -> io::Result<()> {
    let mut args = env::args().skip(1);

    match args.next().as_deref() {
        Some("-h" | "--help" | "help") => {
            print_usage();
            Ok(())
        }
        first => {
            let input = first.unwrap_or(DEFAULT_MEASUREMENTS);
            let output = args.next();

            runner::run_solver::<BasicHashMapSolver>(input, output.as_deref())
        }
    }
}

fn print_usage() {
    eprintln!("Usage:");
    eprintln!("  cargo run --release --bin verify -- [measurements] [output]");
}
