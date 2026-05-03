# One Billion Row Challenge in Rust

This project includes a small deterministic data generator for local practice.
It uses `weather_stations.csv` as the station list and writes data in the
1BRC format:

```text
Station Name;12.3
```

Generate the default 1,000,000-row example:

```sh
cargo run --release --bin generate
```

Generate a different row count or output file:

```sh
cargo run --release --bin generate -- 100000 measurements-small.txt
```

Calculate the min, mean, and max temperatures per station:

```sh
cargo run --release --bin obrc -- hashmap measurements.txt
```

Try the incremental sorting `BTreeMap` solver:

```sh
cargo run --release --bin obrc -- btreemap measurements.txt
```

Try mmap-backed input parsing with the HashMap solver:

```sh
cargo run --release --bin obrc -- hashmap-mmap measurements.txt
```

Try the preallocated FNV HashMap solver:

```sh
cargo run --release --bin obrc -- fnv-hashmap measurements.txt
cargo run --release --bin obrc -- fnv-hashmap-mmap measurements.txt
```

Try the byte-key FNV HashMap solver:

```sh
cargo run --release --bin obrc -- fnv-bytes measurements.txt
cargo run --release --bin obrc -- fnv-bytes-mmap measurements.txt
```

Try the station-interning FNV solver:

```sh
cargo run --release --bin obrc -- fnv-intern measurements.txt
cargo run --release --bin obrc -- fnv-intern-mmap measurements.txt
```

Try the direct borrowed-key mmap solver:

```sh
cargo run --release --bin obrc -- fast measurements.txt
cargo run --release --bin obrc -- fast-par measurements.txt 4
```

Write the result to a file:

```sh
cargo run --release --bin obrc -- hashmap measurements.txt actual.txt
```

With no input path, the calculator reads `measurements.txt`:

```sh
cargo run --release
```

Run the simple HashMap verifier:

```sh
cargo run --release --bin verify -- measurements.txt
```

Compare the main solution against the verifier:

```sh
scripts/compare.sh measurements.txt
scripts/compare.sh measurements.txt hashmap-mmap
scripts/compare.sh measurements.txt fnv-hashmap
scripts/compare.sh measurements.txt fnv-hashmap-mmap
scripts/compare.sh measurements.txt fnv-bytes
scripts/compare.sh measurements.txt fnv-bytes-mmap
scripts/compare.sh measurements.txt fnv-intern
scripts/compare.sh measurements.txt fnv-intern-mmap
scripts/compare.sh measurements.txt fast
scripts/compare.sh measurements.txt fast-par
scripts/compare.sh measurements.txt btreemap
```

Or run the comparison manually:

```sh
cargo run --release --quiet --bin verify -- measurements.txt > expected.txt
cargo run --release --quiet --bin obrc -- hashmap measurements.txt > actual.txt
diff -u expected.txt actual.txt
```

Benchmark the current solution:

```sh
scripts/bench.sh measurements.txt
scripts/bench.sh measurements.txt hashmap-mmap
scripts/bench.sh measurements.txt fnv-hashmap
scripts/bench.sh measurements.txt fnv-hashmap-mmap
scripts/bench.sh measurements.txt fnv-bytes
scripts/bench.sh measurements.txt fnv-bytes-mmap
scripts/bench.sh measurements.txt fnv-intern
scripts/bench.sh measurements.txt fnv-intern-mmap
scripts/bench.sh measurements.txt fast
scripts/bench.sh measurements.txt fast-par
scripts/bench.sh measurements.txt btreemap
```

Benchmark reports are written under `target/bench/`, and notable runs are
tracked in `BENCHMARKS.md`.

Profile a solver with a less aggressively inlined build:

```sh
cargo flamegraph --profile profiling --bin obrc -- fast measurements-50m.txt /tmp/obrc.out
```

Use the wrapper script to force frame pointers, disable inline expansion in the
rendered graph, and print a textual summary from `perf report`:

```sh
scripts/flamegraph.sh
scripts/flamegraph.sh measurements-50m.txt fast target/flamegraph-fast.svg
```

If the default flamegraph still collapses into a single wide frame, inspect the
hottest function directly:

```sh
cargo build --profile profiling --bin obrc
perf record -F 999 -g -- target/profiling/obrc fast measurements-50m.txt >/tmp/obrc.out
perf report --stdio
perf annotate --stdio obrc::fast::process_bytes
```

## Solver Layout

The input and output plumbing lives in shared modules:

- `src/input.rs` parses `Station;12.3` rows.
- `src/output.rs` writes sorted `{Station=min/mean/max, ...}` output.
- `src/runner.rs` connects input, solver, and output.

The swappable core logic lives under `src/solvers/`. The current main solver is
`src/solvers/basic_hashmap.rs`, which uses `HashMap<String, Stats>`, sorts the
final vector by station name, and returns `Vec<StationResult>`.
