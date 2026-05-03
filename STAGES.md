# One Billion Row Challenge — Iteration Notes

All benchmarks on 1M rows (`measurements.txt`). Run with:

```
cargo run --release --bin <name> -- measurements.txt
```

---

## Shared types

Every solver shares these types. Temperatures are stored as integer tenths (e.g. `12.3°C → 123`) to avoid floating-point throughout the hot path.

```rust
pub type Temp = i16;
pub type TempSum = i64;
pub type Count = u32;

pub struct StationResult {
    pub station: String,
    pub min: Temp,
    pub mean: Temp,
    pub max: Temp,
}

// Shared accumulator reused across all HashMap-based solvers
#[derive(Default, Clone, Copy)]
pub struct Stats {
    pub sum: TempSum,
    pub count: Count,
    pub min: Temp,
    pub max: Temp,
}

impl Stats {
    pub fn add(&mut self, temp: Temp) {
        if self.count == 0 {
            self.min = temp;
            self.max = temp;
        } else {
            self.min = self.min.min(temp);
            self.max = self.max.max(temp);
        }
        self.sum += TempSum::from(temp);
        self.count += 1;
    }
}
```

---

## Shared input layer

All non-`fast` solvers go through one of two input functions.

**Buffered (line-based)** — used by `btreemap`, `hashmap`, `fnv-hashmap`, `fnv-bytes`, `fnv-intern`:

```rust
pub fn process_measurements<R: BufRead, S: Solver>(reader: R, solver: &mut S) -> io::Result<()> {
    for line in reader.lines() {
        let line = line?;
        let Some((station, temp)) = line.split_once(';') else { continue };
        solver.process(station, parse_temperature_tenths(temp)?);
    }
    Ok(())
}
```

**Memory-mapped (byte-slice)** — used by the `-mmap` variants:

```rust
pub fn process_measurements_bytes<S: Solver>(bytes: &[u8], solver: &mut S) -> io::Result<()> {
    let mut line_start = 0;
    while line_start < bytes.len() {
        let line_end = memchr(b'\n', &bytes[line_start..])
            .map_or(bytes.len(), |offset| line_start + offset);
        let line = trim_trailing_carriage_return(&bytes[line_start..line_end]);
        if !line.is_empty() {
            let Some(separator) = memchr(b';', line) else {
                line_start = line_end + 1;
                continue;
            };
            let temp = parse_temperature_tenths_bytes(&line[separator + 1..])?;
            solver.process_bytes(&line[..separator], temp)?;
        }
        line_start = line_end + 1;
    }
    Ok(())
}
```

---

## 1. `btreemap` — `218.5 ms`

**Binary:** `cargo run --release --bin btreemap -- measurements.txt`  
**Code:** `src/solvers/basic_btreemap.rs`

The baseline. A `BTreeMap` keeps keys sorted as insertions happen, so `finish` is free — but every insert and lookup walks a tree.

```rust
pub struct BasicBTreeMapSolver {
    stats_by_station: BTreeMap<String, Stats>,
}

impl Solver for BasicBTreeMapSolver {
    fn process(&mut self, station: &str, temp: Temp) {
        self.stats_by_station
            .entry(station.to_string())   // always allocates a String
            .or_default()
            .add(temp);
    }

    fn finish(self) -> Vec<StationResult> {
        self.stats_by_station
            .into_iter()
            .map(|(station, stats)| stats.into_result(station))
            .collect()
    }
}
```

**Notes:**

---

## 2. `hashmap` — `110.1 ms`

**Binary:** `cargo run --release --bin hashmap -- measurements.txt`  
**Code:** `src/solvers/basic_hashmap.rs`

Switch to `HashMap`. Two things: O(1) average lookup instead of O(log n), and `get_mut` avoids a `String` allocation on every hit (only allocates on first insert per station).

```rust
pub struct BasicHashMapSolver {
    stats_by_station: HashMap<String, Stats>,
}

impl Solver for BasicHashMapSolver {
    fn process(&mut self, station: &str, temp: Temp) {
        if let Some(stats) = self.stats_by_station.get_mut(station) {
            stats.add(temp);                          // hit: no allocation
        } else {
            let mut stats = Stats::default();
            stats.add(temp);
            self.stats_by_station.insert(station.to_string(), stats); // miss: one alloc
        }
    }

    fn finish(self) -> Vec<StationResult> {
        let mut results: Vec<_> = self.stats_by_station
            .into_iter()
            .map(|(station, stats)| stats.into_result(station))
            .collect();
        results.sort_unstable_by(|l, r| l.station.cmp(&r.station));
        results
    }
}
```

**Notes:**

---

## 3. `hashmap-mmap` — `79.4 ms`

**Binary:** `cargo run --release --bin hashmap-mmap -- measurements.txt`  
**Code:** same solver as above; runner in `src/runner.rs`

Same `BasicHashMapSolver`, but the file is memory-mapped instead of read through a `BufReader`. The OS maps the file into the process address space; we hand a `&[u8]` slice to the solver instead of going through buffered line iteration.

```rust
// src/runner.rs
pub fn run_solver_mmap<S: Solver>(input_path: &str, output_path: Option<&str>) -> io::Result<()> {
    let file = File::open(input_path)?;
    let mmap = unsafe { MmapOptions::new().map(&file)? };
    let mut solver = S::default();
    input::process_measurements_bytes(&mmap, &mut solver)?;
    output::write_results_to_path(output_path, &solver.finish())
}
```

**Notes:**

---

## 4. `fnv-hashmap` / `fnv-hashmap-mmap` — `97.5 ms` / `72.0 ms`

**Binaries:**
```
cargo run --release --bin fnv-hashmap -- measurements.txt
cargo run --release --bin fnv-hashmap-mmap -- measurements.txt
```
**Code:** `src/solvers/fnv_hashmap.rs`

Replace the standard SipHash hasher with FNV (Fowler–Noll–Vo). FNV is faster for short keys because it has no seed-mixing overhead. Also pre-allocate for the expected number of distinct stations to avoid rehashing.

```rust
pub struct FnvHashMapSolver {
    stats_by_station: FnvHashMap<String, Stats>,
}

impl Default for FnvHashMapSolver {
    fn default() -> Self {
        Self {
            stats_by_station: FnvHashMap::with_capacity_and_hasher(
                50_000,           // expected distinct stations
                Default::default(),
            ),
        }
    }
}

impl Solver for FnvHashMapSolver {
    fn process(&mut self, station: &str, temp: Temp) {
        if let Some(stats) = self.stats_by_station.get_mut(station) {
            stats.add(temp);
        } else {
            let mut stats = Stats::default();
            stats.add(temp);
            self.stats_by_station.insert(station.to_string(), stats);
        }
    }

    fn finish(self) -> Vec<StationResult> {
        let mut results: Vec<_> = self.stats_by_station
            .into_iter()
            .map(|(station, stats)| stats.into_result(station))
            .collect();
        results.sort_unstable_by(|l, r| l.station.cmp(&r.station));
        results
    }
}
```

**Notes:**

---

## 5. `fnv-bytes` / `fnv-bytes-mmap` — `101.4 ms` / `71.1 ms`

**Binaries:**
```
cargo run --release --bin fnv-bytes -- measurements.txt
cargo run --release --bin fnv-bytes-mmap -- measurements.txt
```
**Code:** `src/solvers/fnv_bytes.rs`

Use `Vec<u8>` as the map key instead of `String`. When the input is already bytes (from mmap or a buffered read), this avoids a UTF-8 validation pass on every lookup. The insert-miss still allocates a `Vec<u8>`, but the hot path (lookup hit) is cheaper.

```rust
pub struct FnvBytesSolver {
    stats_by_station: FnvHashMap<Vec<u8>, Stats>,
}

impl Solver for FnvBytesSolver {
    fn process_bytes(&mut self, station: &[u8], temp: Temp) -> io::Result<()> {
        if let Some(stats) = self.stats_by_station.get_mut(station) {
            stats.add(temp);
        } else {
            let mut stats = Stats::default();
            stats.add(temp);
            self.stats_by_station.insert(station.to_vec(), stats);
        }
        Ok(())
    }

    fn finish(self) -> Vec<StationResult> {
        let mut results = Vec::with_capacity(self.stats_by_station.len());
        for (station, stats) in self.stats_by_station {
            let station = String::from_utf8(station).expect("valid UTF-8");
            results.push(stats.into_result(station));
        }
        results.sort_unstable_by(|l, r| l.station.cmp(&r.station));
        results
    }
}
```

**Notes:**

---

## 6. `fnv-intern` / `fnv-intern-mmap` — `104.9 ms` / `67.5 ms`

**Binaries:**
```
cargo run --release --bin fnv-intern -- measurements.txt
cargo run --release --bin fnv-intern-mmap -- measurements.txt
```
**Code:** `src/solvers/fnv_intern.rs`

String interning: the map stores a `usize` id instead of the full station name. Stats live in a flat `Vec` indexed by that id. Once a station is seen for the first time its bytes are cloned once; every subsequent hit is just an integer index into the vec — no key comparison, no allocation.

```rust
pub struct FnvInternSolver {
    station_ids: FnvHashMap<Vec<u8>, usize>,
    stations: Vec<Vec<u8>>,
    stats: Vec<Stats>,
}

impl Solver for FnvInternSolver {
    fn process_bytes(&mut self, station: &[u8], temp: Temp) -> io::Result<()> {
        let id = match self.station_ids.get(station) {
            Some(&id) => id,
            None => {
                let id = self.stations.len();
                let owned = station.to_vec();
                self.station_ids.insert(owned.clone(), id);
                self.stations.push(owned);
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
            let station = String::from_utf8(station).expect("valid UTF-8");
            results.push(stats.into_result(station));
        }
        results.sort_unstable_by(|l, r| l.station.cmp(&r.station));
        results
    }
}
```

**Notes:**

---

## 7. `fast` — `48.3 ms` (FnvHashMap) / `35.0 ms` (ahash)

**Binary:** `cargo run --release --bin fast -- measurements.txt`  
**Code:** `src/fast.rs`

Three simultaneous changes: drop the `Solver` trait abstraction, use a custom open-addressing hash table with `&[u8]` keys borrowed directly from the mmap slice (zero copies on hit), and inline the temperature parser to avoid a validation loop.

**Custom table:**

```rust
const TABLE_SIZE: usize = 1 << 17; // ~38% load at 50K stations

struct Slot<'a> {
    fingerprint: u64,
    key: &'a [u8],    // points directly into the mmap — no allocation ever
    stats: Stats,
}

struct FlatTable<'a> {
    slots: Box<[Slot<'a>]>,
}

impl<'a> FlatTable<'a> {
    fn update(&mut self, key: &'a [u8], temp: Temp) {
        let fp = fingerprint(key);
        let mut idx = table_index(fp, key.len());
        loop {
            let slot = &mut self.slots[idx];
            if slot.key.is_empty() {               // empty slot → insert
                slot.fingerprint = fp;
                slot.key = key;
                slot.stats = Stats::default();
                slot.stats.add(temp);
                return;
            }
            if slot.fingerprint == fp && slot.key == key {  // hit
                slot.stats.add(temp);
                return;
            }
            idx = (idx + 1) & TABLE_MASK;          // linear probe
        }
    }
}
```

**Fingerprint and slot index** (spreads keys with common prefixes):

```rust
fn fingerprint(key: &[u8]) -> u64 {
    let mut buf = [0u8; 8];
    let n = key.len().min(8);
    buf[..n].copy_from_slice(&key[..n]);
    u64::from_le_bytes(buf)
}

fn table_index(fp: u64, key_len: usize) -> usize {
    let h = fp ^ (key_len as u64).wrapping_shl(17);
    let h = h ^ (h >> 30);
    let h = h.wrapping_mul(0xbf58476d1ce4e5b9);
    let h = h ^ (h >> 27);
    let h = h.wrapping_mul(0x94d049bb133111eb);
    let h = h ^ (h >> 31);
    (h as usize) & TABLE_MASK
}
```

**Inline temperature parser** (branch-on-length, no validation loop):

```rust
fn parse_temp(bytes: &[u8]) -> Temp {
    let bytes = bytes.strip_suffix(b"\r").unwrap_or(bytes);
    match bytes.len() {
        3 => Temp::from(bytes[0] - b'0') * 10 + Temp::from(bytes[2] - b'0'),
        4 if bytes[0] == b'-' => {
            -(Temp::from(bytes[1] - b'0') * 10 + Temp::from(bytes[3] - b'0'))
        }
        4 => {
            Temp::from(bytes[0] - b'0') * 100
                + Temp::from(bytes[1] - b'0') * 10
                + Temp::from(bytes[3] - b'0')
        }
        5 => {
            -(Temp::from(bytes[1] - b'0') * 100
                + Temp::from(bytes[2] - b'0') * 10
                + Temp::from(bytes[4] - b'0'))
        }
        _ => unreachable!(),
    }
}
```

**Notes:**

---

## 8. `fast-par` — `26.6 ms` (4t) / `23.6 ms` (4t, ahash)

**Binary:** `cargo run --release --bin fast-par -- measurements.txt [threads]`  
**Code:** `src/fast.rs`

Split the mmap slice into `n` chunks (aligned to newline boundaries so no row is split), process each chunk on its own thread with a private `FlatTable`, then merge the per-thread tables into one.

**Chunking:**

```rust
fn chunks_for_threads(bytes: &[u8], threads: usize) -> Vec<(usize, usize)> {
    let len = bytes.len();
    let threads = threads.min(len);
    let mut chunks = Vec::with_capacity(threads);
    let mut start = 0;
    for index in 0..threads {
        if start >= len { break; }
        let end = if index + 1 == threads {
            len
        } else {
            align_end_to_line(bytes, len * (index + 1) / threads)
        };
        if start < end { chunks.push((start, end)); }
        start = end;
    }
    chunks
}

fn align_end_to_line(bytes: &[u8], pos: usize) -> usize {
    memchr(b'\n', &bytes[pos..]).map_or(bytes.len(), |offset| pos + offset + 1)
}
```

**Parallel dispatch and merge:**

```rust
pub fn run_parallel_borrowed_mmap(input_path: &str, output_path: Option<&str>, threads: usize) -> io::Result<()> {
    let file = File::open(input_path)?;
    let mmap = unsafe { MmapOptions::new().map(&file)? };
    let chunks = chunks_for_threads(&mmap, threads.max(1));

    let local_tables = thread::scope(|scope| {
        let handles: Vec<_> = chunks.iter().map(|&(start, end)| {
            let bytes = &mmap[start..end];
            scope.spawn(move || {
                let mut table = FlatTable::new();
                process_bytes(bytes, &mut table);
                table
            })
        }).collect();

        handles.into_iter()
            .map(|h| h.join().expect("worker thread panicked"))
            .collect::<Vec<_>>()
    });

    let mut table = FlatTable::new();
    for local in local_tables {
        table.merge_from(&local);
    }
    // ... sort and write results
}
```

**Table merge** (combine per-thread stats for the same station):

```rust
fn merge_from(&mut self, other: &FlatTable<'a>) {
    for &slot in other.slots.iter() {
        if slot.key.is_empty() { continue; }
        let mut idx = table_index(slot.fingerprint, slot.key.len());
        loop {
            let target = &mut self.slots[idx];
            if target.key.is_empty() {
                *target = slot;
                break;
            }
            if target.fingerprint == slot.fingerprint && target.key == slot.key {
                target.stats.sum += slot.stats.sum;
                target.stats.count += slot.stats.count;
                target.stats.min = target.stats.min.min(slot.stats.min);
                target.stats.max = target.stats.max.max(slot.stats.max);
                break;
            }
            idx = (idx + 1) & TABLE_MASK;
        }
    }
}
```

**Notes:**
