use std::{env, io};

use obrc::{
    DEFAULT_MEASUREMENTS, fast, runner,
    solvers::{
        basic_btreemap::BasicBTreeMapSolver, basic_hashmap::BasicHashMapSolver,
        fnv_bytes::FnvBytesSolver, fnv_hashmap::FnvHashMapSolver, fnv_intern::FnvInternSolver,
    },
};

const DEFAULT_SOLVER: &str = "hashmap";

fn main() -> io::Result<()> {
    let mut args = env::args().skip(1);

    match args.next().as_deref() {
        Some("-h" | "--help" | "help") => {
            print_usage();
            Ok(())
        }
        first => {
            let (solver, input) = match first {
                Some(
                    "hashmap" | "hashmap-mmap" | "fnv-hashmap" | "fnv-hashmap-mmap" | "fnv-bytes"
                    | "fnv-bytes-mmap" | "fnv-intern" | "fnv-intern-mmap" | "fast" | "fast-par"
                    | "btreemap",
                ) => (first.unwrap(), args.next()),
                Some(input) => (DEFAULT_SOLVER, Some(input.to_string())),
                None => (DEFAULT_SOLVER, None),
            };
            let input = input.as_deref().unwrap_or(DEFAULT_MEASUREMENTS);
            let next = args.next();

            match solver {
                "hashmap" => runner::run_solver::<BasicHashMapSolver>(input, next.as_deref()),
                "hashmap-mmap" => {
                    runner::run_solver_mmap::<BasicHashMapSolver>(input, next.as_deref())
                }
                "fnv-hashmap" => runner::run_solver::<FnvHashMapSolver>(input, next.as_deref()),
                "fnv-hashmap-mmap" => {
                    runner::run_solver_mmap::<FnvHashMapSolver>(input, next.as_deref())
                }
                "fnv-bytes" => runner::run_solver::<FnvBytesSolver>(input, next.as_deref()),
                "fnv-bytes-mmap" => {
                    runner::run_solver_mmap::<FnvBytesSolver>(input, next.as_deref())
                }
                "fnv-intern" => runner::run_solver::<FnvInternSolver>(input, next.as_deref()),
                "fnv-intern-mmap" => {
                    runner::run_solver_mmap::<FnvInternSolver>(input, next.as_deref())
                }
                "fast" => fast::run_borrowed_mmap(input, next.as_deref()),
                "fast-par" => {
                    let threads = next
                        .as_deref()
                        .map(parse_threads)
                        .transpose()?
                        .unwrap_or_else(default_threads);
                    let output = args.next();
                    fast::run_parallel_borrowed_mmap(input, output.as_deref(), threads)
                }
                "btreemap" => runner::run_solver::<BasicBTreeMapSolver>(input, next.as_deref()),
                _ => unreachable!(),
            }
        }
    }
}

fn print_usage() {
    eprintln!("Usage:");
    eprintln!(
        "  cargo run --release --bin obrc -- [hashmap|hashmap-mmap|fnv-hashmap|fnv-hashmap-mmap|fnv-bytes|fnv-bytes-mmap|fnv-intern|fnv-intern-mmap|fast|fast-par|btreemap] [measurements] [output]"
    );
    eprintln!("  cargo run --release --bin obrc -- fast-par [measurements] [threads] [output]");
    eprintln!("  cargo run --release --bin generate -- [rows] [output]");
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
