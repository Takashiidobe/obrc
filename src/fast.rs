use std::{
    fs::File,
    io::{self, BufWriter, Write},
    thread,
};

use memchr::memchr;
use memmap2::MmapOptions;

use crate::{
    Temp, not_found_error,
    solvers::basic_hashmap::Stats,
};

pub fn run_borrowed_mmap(input_path: &str, output_path: Option<&str>) -> io::Result<()> {
    let file = File::open(input_path).map_err(|error| not_found_error(input_path, error))?;
    let mmap = unsafe { MmapOptions::new().map(&file)? };
    let mut table = FlatTable::new();

    process_bytes(&mmap, &mut table);

    let mut results: Vec<_> = table.into_entries().collect();
    results.sort_unstable_by(|left, right| left.0.cmp(right.0));

    match output_path {
        Some(path) => {
            let file = File::create(path)?;
            write_results(BufWriter::new(file), &results)
        }
        None => {
            let stdout = io::stdout();
            write_results(stdout.lock(), &results)
        }
    }
}

pub fn run_parallel_borrowed_mmap(
    input_path: &str,
    output_path: Option<&str>,
    threads: usize,
) -> io::Result<()> {
    let file = File::open(input_path).map_err(|error| not_found_error(input_path, error))?;
    let mmap = unsafe { MmapOptions::new().map(&file)? };
    let chunks = chunks_for_threads(&mmap, threads.max(1));

    let local_tables = thread::scope(|scope| {
        let mut handles = Vec::with_capacity(chunks.len());
        for &(start, end) in &chunks {
            let bytes = &mmap[start..end];
            handles.push(scope.spawn(move || {
                let mut table = FlatTable::new();
                process_bytes(bytes, &mut table);
                table
            }));
        }

        handles
            .into_iter()
            .map(|handle| handle.join().expect("worker thread panicked"))
            .collect::<Vec<_>>()
    });

    let mut table = FlatTable::new();
    for local in local_tables {
        table.merge_from(&local);
    }

    let mut results: Vec<_> = table.into_entries().collect();
    results.sort_unstable_by(|left, right| left.0.cmp(right.0));

    match output_path {
        Some(path) => {
            let file = File::create(path)?;
            write_results(BufWriter::new(file), &results)
        }
        None => {
            let stdout = io::stdout();
            write_results(stdout.lock(), &results)
        }
    }
}

fn process_bytes<'a>(bytes: &'a [u8], table: &mut FlatTable<'a>) {
    let mut pos = 0;

    while pos < bytes.len() {
        let Some(separator_offset) = memchr(b';', &bytes[pos..]) else {
            break;
        };
        let separator = pos + separator_offset;
        let temp_start = separator + 1;
        let line_end =
            memchr(b'\n', &bytes[temp_start..]).map_or(bytes.len(), |offset| temp_start + offset);

        let station = &bytes[pos..separator];
        let temp_end = if line_end > temp_start && bytes[line_end - 1] == b'\r' {
            line_end - 1
        } else {
            line_end
        };
        let temp = parse_temp(&bytes[temp_start..temp_end]);

        table.update(station, temp);

        pos = line_end + 1;
    }
}

const TABLE_SIZE: usize = 1 << 17; // 131072, ~38% load at 50K stations
const TABLE_MASK: usize = TABLE_SIZE - 1;

#[derive(Clone, Copy)]
struct Slot<'a> {
    fingerprint: u64,
    key: &'a [u8],
    stats: Stats,
}

impl Slot<'static> {
    const EMPTY: Self = Self {
        fingerprint: 0,
        key: b"",
        stats: Stats { sum: 0, count: 0, min: 0, max: 0 },
    };
}

struct FlatTable<'a> {
    slots: Box<[Slot<'a>]>,
    occupied: Vec<u32>,
}

impl<'a> FlatTable<'a> {
    fn new() -> Self {
        Self {
            slots: vec![Slot::EMPTY; TABLE_SIZE].into_boxed_slice(),
            occupied: Vec::with_capacity(512),
        }
    }

    fn update(&mut self, key: &'a [u8], temp: Temp) {
        let fp = fingerprint(key);
        let mut idx = table_index(fp, key.len());
        loop {
            let slot = &mut self.slots[idx];
            if slot.key.is_empty() {
                slot.fingerprint = fp;
                slot.key = key;
                slot.stats = Stats::default();
                slot.stats.add(temp);
                self.occupied.push(idx as u32);
                return;
            }
            if slot.fingerprint == fp && slot.key == key {
                slot.stats.add(temp);
                return;
            }
            idx = (idx + 1) & TABLE_MASK;
        }
    }

    fn merge_from(&mut self, other: &FlatTable<'a>) {
        for &i in &other.occupied {
            let slot = other.slots[i as usize];
            let mut idx = table_index(slot.fingerprint, slot.key.len());
            loop {
                let target = &mut self.slots[idx];
                if target.key.is_empty() {
                    *target = slot;
                    self.occupied.push(idx as u32);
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

    fn into_entries(self) -> impl Iterator<Item = (&'a [u8], Stats)> {
        self.occupied
            .into_iter()
            .map(move |i| {
                let s = self.slots[i as usize];
                (s.key, s.stats)
            })
    }
}

fn fingerprint(key: &[u8]) -> u64 {
    let mut buf = [0u8; 8];
    let n = key.len().min(8);
    buf[..n].copy_from_slice(&key[..n]);
    u64::from_le_bytes(buf)
}

// Separate from fingerprint: mixes bits so keys with common prefixes spread across the table.
fn table_index(fp: u64, key_len: usize) -> usize {
    let h = fp ^ (key_len as u64).wrapping_shl(17);
    let h = h ^ (h >> 30);
    let h = h.wrapping_mul(0xbf58476d1ce4e5b9);
    let h = h ^ (h >> 27);
    let h = h.wrapping_mul(0x94d049bb133111eb);
    let h = h ^ (h >> 31);
    (h as usize) & TABLE_MASK
}

fn chunks_for_threads(bytes: &[u8], threads: usize) -> Vec<(usize, usize)> {
    if bytes.is_empty() {
        return Vec::new();
    }

    let len = bytes.len();
    let threads = threads.min(len);
    let mut chunks = Vec::with_capacity(threads);
    let mut start = 0;

    for index in 0..threads {
        if start >= len {
            break;
        }

        let mut end = if index + 1 == threads {
            len
        } else {
            let nominal = len * (index + 1) / threads;
            align_end_to_line(bytes, nominal)
        };

        if end <= start {
            end = align_end_to_line(bytes, start + 1);
        }
        if start < end {
            chunks.push((start, end));
        }
        start = end;
    }

    chunks
}

fn align_end_to_line(bytes: &[u8], pos: usize) -> usize {
    if pos >= bytes.len() {
        return bytes.len();
    }

    memchr(b'\n', &bytes[pos..]).map_or(bytes.len(), |offset| pos + offset + 1)
}

fn parse_temp(bytes: &[u8]) -> Temp {
    let neg = (bytes[0] == b'-') as usize;
    let frac = (bytes[bytes.len() - 1] - b'0') as Temp;
    let ones = (bytes[bytes.len() - 3] - b'0') as Temp;
    let has_tens = (bytes.len() - neg > 3) as Temp;
    let tens = has_tens * (bytes[neg] - b'0') as Temp;
    let sign = 1 - 2 * neg as Temp;
    sign * (tens * 100 + ones * 10 + frac)
}

fn write_results<W>(mut writer: W, results: &[(&[u8], Stats)]) -> io::Result<()>
where
    W: Write,
{
    writer.write_all(b"{")?;
    for (index, (station, stats)) in results.iter().enumerate() {
        if index > 0 {
            writer.write_all(b", ")?;
        }

        writer.write_all(station)?;
        writer.write_all(b"=")?;
        write_temp(&mut writer, stats.min)?;
        writer.write_all(b"/")?;
        write_temp(
            &mut writer,
            crate::round_mean_tenths(stats.sum, stats.count),
        )?;
        writer.write_all(b"/")?;
        write_temp(&mut writer, stats.max)?;
    }
    writer.write_all(b"}\n")
}

fn write_temp<W>(writer: &mut W, temp: Temp) -> io::Result<()>
where
    W: Write,
{
    let mut buf = [0u8; 6];
    let mut len = 0;

    let neg = temp < 0;
    let abs = temp.unsigned_abs();

    if neg {
        buf[len] = b'-';
        len += 1;
    }
    let whole = abs / 10;
    if whole >= 10 {
        buf[len] = b'0' + (whole / 10) as u8;
        len += 1;
    }
    buf[len] = b'0' + (whole % 10) as u8;
    len += 1;
    buf[len] = b'.';
    len += 1;
    buf[len] = b'0' + (abs % 10) as u8;
    len += 1;

    writer.write_all(&buf[..len])
}
