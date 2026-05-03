use std::{
    fs::File,
    io::{self, BufReader},
};

use memmap2::MmapOptions;

use crate::{Solver, input, not_found_error, output};

pub fn run_solver<S>(input_path: &str, output_path: Option<&str>) -> io::Result<()>
where
    S: Solver,
{
    let file = File::open(input_path).map_err(|error| not_found_error(input_path, error))?;
    let reader = BufReader::with_capacity(8 * 1024 * 1024, file);
    let mut solver = S::default();

    input::process_measurements(reader, &mut solver)?;
    output::write_results_to_path(output_path, &solver.finish())
}

pub fn run_solver_mmap<S>(input_path: &str, output_path: Option<&str>) -> io::Result<()>
where
    S: Solver,
{
    let file = File::open(input_path).map_err(|error| not_found_error(input_path, error))?;
    let mmap = unsafe { MmapOptions::new().map(&file)? };
    let mut solver = S::default();

    input::process_measurements_bytes(&mmap, &mut solver)?;
    output::write_results_to_path(output_path, &solver.finish())
}
