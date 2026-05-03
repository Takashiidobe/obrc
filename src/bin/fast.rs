use std::{env, io};

use obrc::{DEFAULT_MEASUREMENTS, fast};

fn main() -> io::Result<()> {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("-h" | "--help" | "help") => {
            eprintln!("Usage: fast [measurements] [output]");
            Ok(())
        }
        first => {
            let input = first.unwrap_or(DEFAULT_MEASUREMENTS);
            let output = args.next();
            fast::run_borrowed_mmap(input, output.as_deref())
        }
    }
}
