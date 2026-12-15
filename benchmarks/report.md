# VTR synthetic format comparison

Status: **complete; all checks passed**. Elapsed suite time: **81.25 s** (budget 280 s; dependency setup/build excluded).

Host: Linux-7.0.0-48-generic-x86_64-with-glibc2.43. CPU affinity: 0. Repeats: 3. Scale divisor: 1. Format-order seed: 20261018.

The full suite took 82.63 s at `9cca459` and 81.25 s with shared generator scans. All 255 measurements agreed on replay digests and file sizes where applicable. GPU dispatch utilization and both index sizes were unchanged. The native benchmark executables had identical SHA-256 hashes. The Rust activity indexer was rebuilt separately. The synthetic suite does not measure merged viewer loading.

GPU index build time went from 1066.30 to 1040.38 ms at 454.15 MiB peak RSS. The largest relative increase in VTR search p95 was 0.077 to 0.082 ms for core signals, while the many-generators search fell from 0.260 to 0.192 ms. Both queries run in the identical native executable. The differences are consistent with timing variability.

All backends share one logical CPU and synchronous producers. Binary formats use LZ4, except the gpu-trace profile, which uses Zstandard level 1. Writes include generation, capture, encoding, compression, metadata/indexing, final drain, and close. Buffered I/O is used; fsync and storage durability are not measured. Common-format reads decode every observation and checksum all values/attributes. Read/query results are checked against an independently replayed producer. Fresh processes isolate peak RSS; OS page cache is warm after writing. Every query opens a fresh reader, including metadata/index preparation and close in its latency.

Mobs/s means millions of signal changes or transactions per second; mixed workloads count both. Times and rates are medians of complete repetitions. RSS is the maximum per operation across repetitions. File size includes metadata and indexes (both files for paired formats). Logical bytes count fixed binary observation fields, not in-memory object sizes; logical/file is a defined normalization, not a claim about compression of identical input bytes. A dash indicates an unavailable measurement in an incomplete run.

Capture is the entire producer loop including synchronous tracer work and any stalls; it is not an asynchronous enqueue-only measurement. Close includes final encoding and flushing. The null producer follows the same generation and lifetime schedule with a counting sink. CPU time includes process startup; wall timings start inside the executable.

Twelve deterministic probes per operation and repetition include hits, guaranteed absent values, different sources, and bounded or whole-trace searches. Signal search returns matching transitions in an inclusive window. Transaction search returns all overlapping transactions for a generator whose address attribute equals the target. The find-signal and find-transaction operations apply the same predicates across the entire trace. Point queries return the value already in effect, including during idle windows. p95 is the nearest-rank percentile over all probes, not a confidence interval. All individual timings, counts, checksums, and build provenance are in raw.json.

## Waveform results

### core

Observations: 6,291,079. Null producer: 46.78 ms (baseline 47.49 ms).

| Metric | VTR at 9cca459 | VTR with shared scans | FST | VCD |
|---|---:|---:|---:|---:|
| Write time (ms) | 99.45 | 100.78 | 574.29 | 158.93 |
| Write throughput (Mobs/s) | 63.259 | 62.422 | 10.955 | 39.585 |
| Read time (ms) | 31.91 | 32.00 | 163.66 | 177.47 |
| Read throughput (Mobs/s) | 197.168 | 196.620 | 38.439 | 35.448 |
| File size (MiB) | 7.631 | 7.631 | 8.941 | 149.324 |
| Bytes per observation | 1.27 | 1.27 | 1.49 | 24.89 |
| Logical bytes / file bytes | 11.96 | 11.96 | 10.21 | 0.61 |
| Write peak RSS (MiB) | 13.98 | 14.05 | 141.05 | 5.52 |
| Read peak RSS (MiB) | 12.53 | 12.52 | 26.32 | 5.34 |
| Capture time (ms) | 98.22 | 99.57 | 501.11 | 158.35 |
| Capture time (ns/tick) | 204.6 | 207.4 | 1044.0 | 329.9 |
| File bytes per tick | 16.7 | 16.7 | 19.5 | 326.2 |
| Close time (ms) | 1.09 | 1.12 | 73.49 | 0.10 |
| Write CPU time (ms) | 100.10 | 101.38 | 575.08 | 159.59 |
| Write min / max (ms) | 99.33 / 100.29 | 100.61 / 101.04 | 574.13 / 576.39 | 157.48 / 159.46 |
| search-signal: probes | 36 | 36 | 36 | 36 |
| search-signal: matches | 291 | 291 | 291 | 291 |
| search-signal: p50 (ms) | 0.025 | 0.026 | 2.343 | 54.087 |
| search-signal: p95 (ms) | 0.077 | 0.082 | 6.085 | 87.128 |
| search-signal: peak RSS (MiB) | 6.36 | 6.45 | 27.05 | 6.67 |
| find-signal: probes | 36 | 36 | 36 | 36 |
| find-signal: matches | 1,068,627 | 1,068,627 | 1,068,627 | 1,068,627 |
| find-signal: p50 (ms) | 0.280 | 0.281 | 2.798 | 90.057 |
| find-signal: p95 (ms) | 2.176 | 2.204 | 8.021 | 94.025 |
| find-signal: peak RSS (MiB) | 8.94 | 9.02 | 27.00 | 6.70 |
| point: probes | 36 | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 | 36 |
| point: p50 (ms) | 0.034 | 0.036 | 0.349 | 54.770 |
| point: p95 (ms) | 0.299 | 0.296 | 1.203 | 86.146 |
| point: peak RSS (MiB) | 6.47 | 6.48 | 9.02 | 6.70 |

### soc

Observations: 20,143,793. Null producer: 137.63 ms (baseline 136.86 ms).

| Metric | VTR at 9cca459 | VTR with shared scans | FST | VCD |
|---|---:|---:|---:|---:|
| Write time (ms) | 297.64 | 298.79 | 811.14 | 488.88 |
| Write throughput (Mobs/s) | 67.678 | 67.417 | 24.834 | 41.204 |
| Read time (ms) | 102.07 | 102.45 | 574.77 | 556.98 |
| Read throughput (Mobs/s) | 197.353 | 196.614 | 35.046 | 36.166 |
| File size (MiB) | 24.278 | 24.278 | 52.345 | 485.555 |
| Bytes per observation | 1.26 | 1.26 | 2.72 | 25.28 |
| Logical bytes / file bytes | 12.04 | 12.04 | 5.58 | 0.60 |
| Write peak RSS (MiB) | 13.89 | 13.95 | 145.57 | 5.69 |
| Read peak RSS (MiB) | 29.74 | 29.76 | 22.79 | 5.27 |
| Capture time (ms) | 295.30 | 296.28 | 787.26 | 487.77 |
| Capture time (ns/tick) | 12304.2 | 12345.0 | 32802.4 | 20323.8 |
| File bytes per tick | 1060.7 | 1060.7 | 2287.0 | 21214.2 |
| Close time (ms) | 1.44 | 1.44 | 23.37 | 0.38 |
| Write CPU time (ms) | 298.47 | 299.45 | 811.59 | 489.43 |
| Write min / max (ms) | 297.30 / 322.23 | 296.99 / 298.94 | 809.76 / 812.50 | 488.48 / 508.28 |
| search-signal: probes | 36 | 36 | 36 | 36 |
| search-signal: matches | 297 | 297 | 297 | 297 |
| search-signal: p50 (ms) | 0.247 | 0.250 | 0.407 | 179.906 |
| search-signal: p95 (ms) | 0.360 | 0.372 | 6.183 | 256.723 |
| search-signal: peak RSS (MiB) | 6.52 | 6.49 | 22.77 | 6.70 |
| find-signal: probes | 36 | 36 | 36 | 36 |
| find-signal: matches | 53,517 | 53,517 | 53,517 | 53,517 |
| find-signal: p50 (ms) | 0.343 | 0.333 | 6.838 | 270.837 |
| find-signal: p95 (ms) | 0.489 | 0.447 | 7.252 | 277.433 |
| find-signal: peak RSS (MiB) | 8.81 | 8.88 | 22.33 | 6.70 |
| point: probes | 36 | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 | 36 |
| point: p50 (ms) | 0.248 | 0.243 | 0.196 | 177.677 |
| point: p95 (ms) | 0.329 | 0.343 | 0.289 | 252.844 |
| point: peak RSS (MiB) | 6.66 | 6.66 | 5.14 | 6.68 |

### idle

Observations: 2,547,072. Null producer: 17.49 ms (baseline 17.76 ms).

| Metric | VTR at 9cca459 | VTR with shared scans | FST | VCD |
|---|---:|---:|---:|---:|
| Write time (ms) | 46.15 | 44.35 | 110.49 | 63.36 |
| Write throughput (Mobs/s) | 55.186 | 57.427 | 23.052 | 40.197 |
| Read time (ms) | 16.07 | 15.16 | 72.46 | 70.60 |
| Read throughput (Mobs/s) | 158.477 | 167.964 | 35.152 | 36.075 |
| File size (MiB) | 1.596 | 1.596 | 4.165 | 61.551 |
| Bytes per observation | 0.66 | 0.66 | 1.71 | 25.34 |
| Logical bytes / file bytes | 23.16 | 23.16 | 8.88 | 0.60 |
| Write peak RSS (MiB) | 14.64 | 14.58 | 77.56 | 5.77 |
| Read peak RSS (MiB) | 7.14 | 7.25 | 14.82 | 5.39 |
| Capture time (ms) | 42.77 | 41.41 | 57.08 | 62.57 |
| Capture time (ns/tick) | 891.0 | 862.8 | 1189.2 | 1303.4 |
| File bytes per tick | 34.9 | 34.9 | 91.0 | 1344.6 |
| Close time (ms) | 2.46 | 1.98 | 52.85 | 0.15 |
| Write CPU time (ms) | 47.03 | 44.96 | 111.12 | 63.65 |
| Write min / max (ms) | 44.68 / 46.94 | 44.33 / 44.73 | 110.17 / 111.97 | 63.04 / 64.12 |
| search-signal: probes | 36 | 36 | 36 | 36 |
| search-signal: matches | 3 | 3 | 3 | 3 |
| search-signal: p50 (ms) | 0.245 | 0.236 | 0.318 | 13.391 |
| search-signal: p95 (ms) | 0.353 | 0.339 | 3.762 | 32.326 |
| search-signal: peak RSS (MiB) | 5.90 | 5.96 | 15.18 | 6.69 |
| find-signal: probes | 36 | 36 | 36 | 36 |
| find-signal: matches | 6,744 | 6,744 | 6,744 | 6,744 |
| find-signal: p50 (ms) | 0.253 | 0.250 | 0.322 | 33.549 |
| find-signal: p95 (ms) | 0.351 | 0.339 | 3.406 | 34.566 |
| find-signal: peak RSS (MiB) | 6.05 | 6.03 | 15.13 | 6.69 |
| point: probes | 36 | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 | 36 |
| point: p50 (ms) | 0.244 | 0.233 | 0.097 | 12.994 |
| point: p95 (ms) | 0.332 | 0.334 | 0.294 | 32.340 |
| point: peak RSS (MiB) | 5.93 | 5.90 | 5.51 | 6.65 |

## Transaction results

### requests

Observations: 205,728. Null producer: 7.08 ms (baseline 7.27 ms).

| Metric | VTR at 9cca459 | VTR with shared scans | FTR |
|---|---:|---:|---:|
| Write time (ms) | 25.46 | 25.43 | 37.01 |
| Write throughput (Mobs/s) | 8.081 | 8.091 | 5.558 |
| Read time (ms) | 11.97 | 11.81 | 11.02 |
| Read throughput (Mobs/s) | 17.193 | 17.417 | 18.672 |
| File size (MiB) | 0.684 | 0.684 | 4.424 |
| Bytes per observation | 3.48 | 3.48 | 22.55 |
| Logical bytes / file bytes | 19.52 | 19.52 | 3.02 |
| Write peak RSS (MiB) | 6.22 | 6.32 | 5.00 |
| Read peak RSS (MiB) | 5.96 | 6.05 | 8.78 |
| Capture time (ms) | 25.26 | 25.23 | 36.83 |
| Capture time (ns/tick) | 210.5 | 210.3 | 306.9 |
| File bytes per tick | 6.0 | 6.0 | 38.7 |
| Close time (ms) | 0.09 | 0.09 | 0.14 |
| Write CPU time (ms) | 26.33 | 26.21 | 37.59 |
| Write min / max (ms) | 25.17 / 25.48 | 24.68 / 25.99 | 36.05 / 37.33 |
| search-transaction: probes | 36 | 36 | 36 |
| search-transaction: matches | 27 | 27 | 27 |
| search-transaction: p50 (ms) | 0.048 | 0.048 | 3.319 |
| search-transaction: p95 (ms) | 0.123 | 0.110 | 4.082 |
| search-transaction: peak RSS (MiB) | 6.04 | 6.08 | 8.80 |
| find-transaction: probes | 36 | 36 | 36 |
| find-transaction: matches | 2,715 | 2,715 | 2,715 |
| find-transaction: p50 (ms) | 2.259 | 2.242 | 4.763 |
| find-transaction: p95 (ms) | 2.385 | 2.398 | 5.116 |
| find-transaction: peak RSS (MiB) | 5.98 | 6.00 | 8.84 |

### many-generators

Observations: 329,168. Null producer: 13.67 ms (baseline 14.38 ms).

| Metric | VTR at 9cca459 | VTR with shared scans | FTR |
|---|---:|---:|---:|
| Write time (ms) | 48.09 | 46.29 | 64.75 |
| Write throughput (Mobs/s) | 6.844 | 7.110 | 5.084 |
| Read time (ms) | 20.12 | 19.41 | 20.07 |
| Read throughput (Mobs/s) | 16.364 | 16.962 | 16.400 |
| File size (MiB) | 1.244 | 1.244 | 7.571 |
| Bytes per observation | 3.96 | 3.96 | 24.12 |
| Logical bytes / file bytes | 17.15 | 17.15 | 2.82 |
| Write peak RSS (MiB) | 6.51 | 6.64 | 6.16 |
| Read peak RSS (MiB) | 6.53 | 6.55 | 11.85 |
| Capture time (ms) | 47.81 | 46.06 | 64.06 |
| Capture time (ns/tick) | 1992.2 | 1919.3 | 2669.2 |
| File bytes per tick | 54.4 | 54.4 | 330.8 |
| Close time (ms) | 0.13 | 0.10 | 0.65 |
| Write CPU time (ms) | 48.95 | 46.90 | 65.39 |
| Write min / max (ms) | 47.70 / 49.04 | 46.16 / 46.76 | 64.73 / 66.10 |
| search-transaction: probes | 36 | 36 | 36 |
| search-transaction: matches | 15 | 15 | 15 |
| search-transaction: p50 (ms) | 0.114 | 0.108 | 0.607 |
| search-transaction: p95 (ms) | 0.260 | 0.192 | 1.295 |
| search-transaction: peak RSS (MiB) | 6.70 | 6.55 | 11.96 |
| find-transaction: probes | 36 | 36 | 36 |
| find-transaction: matches | 537 | 537 | 537 |
| find-transaction: p50 (ms) | 2.125 | 2.047 | 1.265 |
| find-transaction: p95 (ms) | 2.397 | 2.228 | 1.311 |
| find-transaction: peak RSS (MiB) | 6.88 | 6.89 | 11.98 |

## Mixed signal and transaction results

### mixed

Observations: 1,341,285. Null producer: 11.82 ms (baseline 12.40 ms).

| Metric | VTR at 9cca459 | VTR with shared scans | FST+FTR | VCD+FTR |
|---|---:|---:|---:|---:|
| Write time (ms) | 33.36 | 32.34 | 83.56 | 47.37 |
| Write throughput (Mobs/s) | 40.211 | 41.478 | 16.052 | 28.315 |
| Read time (ms) | 11.49 | 11.23 | 37.90 | 39.92 |
| Read throughput (Mobs/s) | 116.777 | 119.393 | 35.387 | 33.599 |
| File size (MiB) | 1.807 | 1.807 | 4.010 | 31.812 |
| Bytes per observation | 1.41 | 1.41 | 3.13 | 24.87 |
| Logical bytes / file bytes | 13.07 | 13.07 | 5.89 | 0.74 |
| Write peak RSS (MiB) | 14.41 | 14.39 | 41.18 | 6.27 |
| Read peak RSS (MiB) | 7.06 | 7.09 | 9.50 | 6.14 |
| Capture time (ms) | 30.30 | 29.64 | 44.10 | 46.65 |
| Capture time (ns/tick) | 1262.6 | 1235.0 | 1837.6 | 1943.6 |
| File bytes per tick | 78.9 | 78.9 | 175.2 | 1389.9 |
| Close time (ms) | 2.82 | 2.53 | 38.61 | 0.24 |
| Write CPU time (ms) | 34.31 | 32.93 | 84.14 | 48.04 |
| Write min / max (ms) | 32.95 / 33.47 | 31.86 / 33.40 | 82.42 / 83.63 | 47.36 / 47.51 |
| search-signal: probes | 36 | 36 | 36 | 36 |
| search-signal: matches | 294 | 294 | 294 | 294 |
| search-signal: p50 (ms) | 0.044 | 0.041 | 0.206 | 11.443 |
| search-signal: p95 (ms) | 0.126 | 0.103 | 1.716 | 16.323 |
| search-signal: peak RSS (MiB) | 6.32 | 6.31 | 9.91 | 6.71 |
| find-signal: probes | 36 | 36 | 36 | 36 |
| find-signal: matches | 53,496 | 53,496 | 53,496 | 53,496 |
| find-signal: p50 (ms) | 0.057 | 0.053 | 0.203 | 17.302 |
| find-signal: p95 (ms) | 0.164 | 0.152 | 1.613 | 18.137 |
| find-signal: peak RSS (MiB) | 6.29 | 6.34 | 9.89 | 6.68 |
| point: probes | 36 | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 | 36 |
| point: p50 (ms) | 0.049 | 0.049 | 0.035 | 11.661 |
| point: p95 (ms) | 0.122 | 0.118 | 0.134 | 16.091 |
| point: peak RSS (MiB) | 6.37 | 6.39 | 5.30 | 6.69 |
| search-transaction: probes | 36 | 36 | 36 | 36 |
| search-transaction: matches | 24 | 24 | 24 | 24 |
| search-transaction: p50 (ms) | 0.049 | 0.049 | 0.423 | 0.439 |
| search-transaction: p95 (ms) | 0.124 | 0.108 | 1.091 | 1.077 |
| search-transaction: peak RSS (MiB) | 5.86 | 5.93 | 6.13 | 6.16 |
| find-transaction: probes | 36 | 36 | 36 | 36 |
| find-transaction: matches | 543 | 543 | 543 | 543 |
| find-transaction: p50 (ms) | 0.777 | 0.752 | 1.064 | 1.053 |
| find-transaction: p95 (ms) | 0.904 | 0.821 | 1.114 | 1.114 |
| find-transaction: peak RSS (MiB) | 5.91 | 5.78 | 6.09 | 6.17 |

## GPU trace

Each of the 8 compute units has 4 SIMDs with 8 resident wave slots per SIMD and 42,500 instructions per slot at full scale. Each SIMD dispatches its oldest ready wave each clock. Lower-numbered slots are older. Younger waves can issue while an older wave awaits a load result or a free load/store port. Dispatch utilization counts grants across all 32 arbiters from clock zero through the last grant. Arithmetic and branch instructions span five stages. Loads and stores span eight. Zstandard capture, Rust activity index build and selective track loading run in separate processes. The reader retains eight wave slots, twelve located stage tracks and three of four statistics signals. The indexer runs with one worker and a 4 GiB budget. Build RSS is sampled before decoding. Decoded index size counts the retained table allocations.

| Metric | VTR at 9cca459 | VTR with shared scans |
|---|---:|---:|
| Generator time (ms) | 6084.63 | 5987.22 |
| Generator peak RSS (MiB) | 9.43 | 9.29 |
| Trace size (MiB) | 410.28 | 410.28 |
| Dispatch utilization (%) | 99.17 | 99.17 |
| Index build time (ms) | 1066.30 | 1040.38 |
| Index build peak RSS (MiB) | 454.15 | 454.15 |
| Index size on disk (MiB) | 0.071 | 0.071 |
| Decoded index in memory (MiB) | 7.295 | 7.295 |
| Selected-track load time (ms) | 3073.86 | 2973.14 |
| Selected-track load peak RSS (MiB) | 1922.18 | 1922.06 |

### GPU arithmetic means

Each column averages three full-scale runs. Generator, indexer and reader run in separate processes.

| Metric | VTR at 9cca459 | VTR with shared scans |
|---|---:|---:|
| Generator time (ms) | 6,080.978 | 6,022.975 |
| Generator peak RSS (MiB) | 9.280 | 9.257 |
| Trace size (bytes) | 430,210,621 | 430,210,621 |
| Dispatch utilization (%) | 99.172 | 99.172 |
| Index build time (ms) | 1,067.985 | 1,051.333 |
| Index build peak RSS (MiB) | 454.092 | 454.128 |
| Index size on disk (bytes) | 74,367 | 74,367 |
| Decoded index in memory (bytes) | 7,648,856 | 7,648,856 |
| Selected-track load time (ms) | 3,080.651 | 2,995.252 |
| Selected-track load peak RSS (MiB) | 1,922.133 | 1,922.007 |

## Rust counter capture and sparse activity indexing

A Rust inline writer declared 256 signals and updated one on each of 2,097,152 ticks, with 32,768 updates per block and default LZ4 compression. The counter advanced by one modulo 65,536. Both readers verified every counter sample in the final trace. The indexing workload used an alternating one-bit clock on the same schedule. Each timed invocation opened the trace, built a fresh sidecar with a 128 MiB budget, and loaded the index. Index times are process wall-clock medians over 30 builds per configuration on logical CPUs 4–11.

| Metric | VTR 3.5 | VTR 4.0 before fixes | VTR 4.0 at `4e56c5d` |
|---|---:|---:|---:|
| Counter trace size (bytes) | 52,346 | 4,211,868 | 16,860 |
| Clock index, one worker (ms) | 7.34 | 7.41 | 6.98 |
| Clock index, eight workers (ms) | 2.50 | 8.70 | 2.62 |

On the same clock trace, 30 interleaved builds per configuration measured 6.94 ms before the reader changes and 6.92 ms after them with one worker. With eight workers the medians were 2.49 ms and 2.43 ms, respectively.

## Interpretation

VTR uses the native C++20 reader and writer in vtr-cpp. FST uses upstream libfst. FTR uses LWTR4SC's standalone upstream writer, bypassing SystemC. VCD uses the included buffered C++ writer and streaming subset reader. FTR reads use the included CBOR/LZ4 subset reader, with stream/time chunk pruning. These read timings compare the named implementations, not inherent format limits. Timed VTR reads and queries explicitly disable whole-section checksum verification; replay validation still checks every decoded observation against the producer. VTR and FST use native signal/time selection; VCD scans from the beginning. FTR and VTR filter attribute values after selecting candidate transactions; no secondary value index is built. The FTR header scan/index is charged on every open. No result asserts asynchronous scaling, four-state/wide-vector performance, recovery, or rich owner/stage/relation navigation in the common-format workloads.
