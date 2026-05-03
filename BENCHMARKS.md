# Benchmarks

All runs use `hyperfine` on release builds. Use `scripts/bench.sh` to reproduce.

## 1M rows / 15 MB (`measurements.txt`)

| Time                | Size  | Approach                                          |
|---------------------|-------|---------------------------------------------------|
| `213.2 ms ± 4.3 ms` | 1M    | btreemap                                          |
| `102.1 ms ± 1.7 ms` | 1M    | FnvHashMap + interning, buffered                  |
| `96.9 ms ± 0.9 ms`  | 1M    | basic hashmap                                     |
| `96.9 ms ± 0.8 ms`  | 1M    | byte-key FnvHashMap, buffered                     |
| `90.3 ms ± 0.5 ms`  | 1M    | FnvHashMap, buffered                              |
| `66.5 ms ± 0.8 ms`  | 1M    | basic hashmap + mmap                              |
| `57.6 ms ± 0.4 ms`  | 1M    | FnvHashMap + mmap + memchr                        |
| `55.7 ms ± 1.0 ms`  | 1M    | FnvHashMap + interning + mmap                     |
| `54.1 ms ± 1.1 ms`  | 1M    | byte-key FnvHashMap + mmap                        |
| `35.3 ms ± 0.6 ms`  | 1M    | fast: borrowed `&[u8]` keys, FnvHashMap + mmap    |
| `33.2 ms ± 0.9 ms`  | 1M    | fast-par (default threads), FnvHashMap            |
| `29.0 ms ± 0.7 ms`  | 1M    | fast-par 8t, FnvHashMap                           |
| `26.2 ms ± 0.6 ms`  | 1M    | fast-par 2t, FnvHashMap                           |
| `23.3 ms ± 1.0 ms`  | 1M    | fast-par 4t, FnvHashMap                           |

## 50M rows / 724 MB (`measurements-50m.txt`)

| Time                 | Size  | Approach                           |
|----------------------|-------|------------------------------------|
| `1.599 s ± 0.021 s`  | 50M   | fast, FnvHashMap                   |
| `832.2 ms ± 2.2 ms`  | 50M   | fast-par 2t, FnvHashMap            |
| `450.5 ms ± 2.3 ms`  | 50M   | fast-par 4t, FnvHashMap            |
| `450.1 ms ± 4.2 ms`  | 50M   | fast-par 12t, FnvHashMap           |
| `391.9 ms ± 4.2 ms`  | 50M   | fast-par 8t, FnvHashMap            |
