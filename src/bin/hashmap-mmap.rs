use std::{env, io};

use obrc::{DEFAULT_MEASUREMENTS, runner, solvers::basic_hashmap::BasicHashMapSolver};

fn main() -> io::Result<()> {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("-h" | "--help" | "help") => {
            eprintln!("Usage: hashmap-mmap [measurements] [output]");
            Ok(())
        }
        first => {
            let input = first.unwrap_or(DEFAULT_MEASUREMENTS);
            let output = args.next();
            runner::run_solver_mmap::<BasicHashMapSolver>(input, output.as_deref())
        }
    }
}
