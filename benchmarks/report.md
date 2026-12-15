# VTR synthetic format comparison

Status: **complete; all checks passed**. Elapsed suite time: **82.63 s** (budget 280 s; dependency setup/build excluded).

Host: Linux-7.0.0-48-generic-x86_64-with-glibc2.43. CPU affinity: 0. Repeats: 3. Scale divisor: 1. Format-order seed: 20261018.

The full suite took 81.16 s at `d1592e6` and 82.63 s with Rust generator block scans. All 255 measurements matched on replay digests and file sizes where applicable. GPU dispatch utilization and both index sizes matched. The native benchmark executables had identical SHA-256 hashes. The Rust activity indexer was rebuilt separately. The panel load path and parallel block scans are outside this single-CPU suite.

The largest query change was the many-generators search p95, from 0.209 to 0.260 ms. Five full-scale interleaved pairs on CPU 0 measured 0.188 and 0.190 ms. Mixed transaction find p95 measured 0.805 and 0.851 ms in the pairs. These queries ran identical native code. Paired median read and write times changed by at most 2.4%. GPU index build took 1050.82 and 1044.61 ms with 454.16 MiB peak RSS for both. No significant regression was identified.

All backends share one logical CPU and synchronous producers. Binary formats use LZ4, except the gpu-trace profile, which uses Zstandard level 1. Writes include generation, capture, encoding, compression, metadata/indexing, final drain, and close. Buffered I/O is used; fsync and storage durability are not measured. Common-format reads decode every observation and checksum all values/attributes. Read/query results are checked against an independently replayed producer. Fresh processes isolate peak RSS; OS page cache is warm after writing. Every query opens a fresh reader, including metadata/index preparation and close in its latency.

Mobs/s means millions of signal changes or transactions per second; mixed workloads count both. Times and rates are medians of complete repetitions. RSS is the maximum per operation across repetitions. File size includes metadata and indexes (both files for paired formats). Logical bytes count fixed binary observation fields, not in-memory object sizes; logical/file is a defined normalization, not a claim about compression of identical input bytes. A dash indicates an unavailable measurement in an incomplete run.

Capture is the entire producer loop including synchronous tracer work and any stalls; it is not an asynchronous enqueue-only measurement. Close includes final encoding and flushing. The null producer follows the same generation and lifetime schedule with a counting sink. CPU time includes process startup; wall timings start inside the executable.

Twelve deterministic probes per operation and repetition include hits, guaranteed absent values, different sources, and bounded or whole-trace searches. Signal search returns matching transitions in an inclusive window. Transaction search returns all overlapping transactions for a generator whose address attribute equals the target. The find-signal and find-transaction operations apply the same predicates across the entire trace. Point queries return the value already in effect, including during idle windows. p95 is the nearest-rank percentile over all probes, not a confidence interval. All individual timings, counts, checksums, and build provenance are in raw.json.

## Waveform results

### core

Observations: 6,291,079. Null producer: 47.49 ms (baseline 48.28 ms).

| Metric | VTR at d1592e6 | VTR with block scans | FST | VCD |
|---|---:|---:|---:|---:|
| Write time (ms) | 99.51 | 99.45 | 573.55 | 158.32 |
| Write throughput (Mobs/s) | 63.223 | 63.259 | 10.969 | 39.736 |
| Read time (ms) | 31.89 | 31.91 | 163.73 | 177.61 |
| Read throughput (Mobs/s) | 197.258 | 197.168 | 38.423 | 35.420 |
| File size (MiB) | 7.631 | 7.631 | 8.941 | 149.324 |
| Bytes per observation | 1.27 | 1.27 | 1.49 | 24.89 |
| Logical bytes / file bytes | 11.96 | 11.96 | 10.21 | 0.61 |
| Write peak RSS (MiB) | 13.95 | 13.98 | 141.07 | 5.51 |
| Read peak RSS (MiB) | 12.36 | 12.53 | 26.25 | 5.32 |
| Capture time (ms) | 98.32 | 98.22 | 500.67 | 157.78 |
| Capture time (ns/tick) | 204.8 | 204.6 | 1043.1 | 328.7 |
| File bytes per tick | 16.7 | 16.7 | 19.5 | 326.2 |
| Close time (ms) | 1.08 | 1.09 | 70.30 | 0.09 |
| Write CPU time (ms) | 99.99 | 100.10 | 574.34 | 158.03 |
| Write min / max (ms) | 99.00 / 100.11 | 99.33 / 100.29 | 563.84 / 574.40 | 157.51 / 166.14 |
| search-signal: probes | 36 | 36 | 36 | 36 |
| search-signal: matches | 291 | 291 | 291 | 291 |
| search-signal: p50 (ms) | 0.026 | 0.025 | 2.351 | 54.320 |
| search-signal: p95 (ms) | 0.076 | 0.077 | 6.260 | 86.686 |
| search-signal: peak RSS (MiB) | 6.38 | 6.36 | 26.98 | 6.69 |
| find-signal: probes | 36 | 36 | 36 | 36 |
| find-signal: matches | 1,068,627 | 1,068,627 | 1,068,627 | 1,068,627 |
| find-signal: p50 (ms) | 0.276 | 0.280 | 2.727 | 90.447 |
| find-signal: p95 (ms) | 2.197 | 2.176 | 8.015 | 93.896 |
| find-signal: peak RSS (MiB) | 8.90 | 8.94 | 27.04 | 6.69 |
| point: probes | 36 | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 | 36 |
| point: p50 (ms) | 0.035 | 0.034 | 0.355 | 56.569 |
| point: p95 (ms) | 0.302 | 0.299 | 1.147 | 137.893 |
| point: peak RSS (MiB) | 6.37 | 6.47 | 8.99 | 6.65 |

### soc

Observations: 20,143,793. Null producer: 136.86 ms (baseline 136.59 ms).

| Metric | VTR at d1592e6 | VTR with block scans | FST | VCD |
|---|---:|---:|---:|---:|
| Write time (ms) | 300.20 | 297.64 | 816.41 | 487.10 |
| Write throughput (Mobs/s) | 67.102 | 67.678 | 24.674 | 41.354 |
| Read time (ms) | 102.27 | 102.07 | 578.90 | 553.95 |
| Read throughput (Mobs/s) | 196.976 | 197.353 | 34.797 | 36.364 |
| File size (MiB) | 24.278 | 24.278 | 52.345 | 485.555 |
| Bytes per observation | 1.26 | 1.26 | 2.72 | 25.28 |
| Logical bytes / file bytes | 12.04 | 12.04 | 5.58 | 0.60 |
| Write peak RSS (MiB) | 13.86 | 13.89 | 145.59 | 5.56 |
| Read peak RSS (MiB) | 29.61 | 29.74 | 22.71 | 5.34 |
| Capture time (ms) | 297.82 | 295.30 | 793.01 | 486.24 |
| Capture time (ns/tick) | 12409.3 | 12304.2 | 33042.0 | 20260.0 |
| File bytes per tick | 1060.7 | 1060.7 | 2287.0 | 21214.2 |
| Close time (ms) | 1.45 | 1.44 | 23.19 | 0.14 |
| Write CPU time (ms) | 300.98 | 298.47 | 808.48 | 487.81 |
| Write min / max (ms) | 300.09 / 312.47 | 297.30 / 322.23 | 807.83 / 839.74 | 486.48 / 492.45 |
| search-signal: probes | 36 | 36 | 36 | 36 |
| search-signal: matches | 297 | 297 | 297 | 297 |
| search-signal: p50 (ms) | 0.246 | 0.247 | 0.433 | 178.344 |
| search-signal: p95 (ms) | 0.363 | 0.360 | 6.416 | 251.576 |
| search-signal: peak RSS (MiB) | 6.46 | 6.52 | 22.80 | 6.70 |
| find-signal: probes | 36 | 36 | 36 | 36 |
| find-signal: matches | 53,517 | 53,517 | 53,517 | 53,517 |
| find-signal: p50 (ms) | 0.331 | 0.343 | 6.978 | 270.535 |
| find-signal: p95 (ms) | 0.445 | 0.489 | 7.455 | 285.100 |
| find-signal: peak RSS (MiB) | 8.68 | 8.81 | 22.44 | 6.68 |
| point: probes | 36 | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 | 36 |
| point: p50 (ms) | 0.251 | 0.248 | 0.197 | 181.208 |
| point: p95 (ms) | 0.354 | 0.329 | 0.296 | 253.696 |
| point: peak RSS (MiB) | 6.59 | 6.66 | 5.11 | 6.67 |

### idle

Observations: 2,547,072. Null producer: 17.76 ms (baseline 17.49 ms).

| Metric | VTR at d1592e6 | VTR with block scans | FST | VCD |
|---|---:|---:|---:|---:|
| Write time (ms) | 44.53 | 46.15 | 113.55 | 65.72 |
| Write throughput (Mobs/s) | 57.200 | 55.186 | 22.430 | 38.755 |
| Read time (ms) | 15.33 | 16.07 | 74.25 | 71.95 |
| Read throughput (Mobs/s) | 166.108 | 158.477 | 34.304 | 35.401 |
| File size (MiB) | 1.596 | 1.596 | 4.165 | 61.551 |
| Bytes per observation | 0.66 | 0.66 | 1.71 | 25.34 |
| Logical bytes / file bytes | 23.16 | 23.16 | 8.88 | 0.60 |
| Write peak RSS (MiB) | 14.60 | 14.64 | 77.65 | 5.58 |
| Read peak RSS (MiB) | 6.99 | 7.14 | 14.82 | 5.34 |
| Capture time (ms) | 41.63 | 42.77 | 58.26 | 64.88 |
| Capture time (ns/tick) | 867.4 | 891.0 | 1213.8 | 1351.7 |
| File bytes per tick | 34.9 | 34.9 | 91.0 | 1344.6 |
| Close time (ms) | 1.98 | 2.46 | 54.86 | 0.14 |
| Write CPU time (ms) | 45.08 | 47.03 | 114.29 | 66.43 |
| Write min / max (ms) | 43.62 / 45.90 | 44.68 / 46.94 | 112.33 / 116.56 | 64.12 / 140.44 |
| search-signal: probes | 36 | 36 | 36 | 36 |
| search-signal: matches | 3 | 3 | 3 | 3 |
| search-signal: p50 (ms) | 0.235 | 0.245 | 0.330 | 13.693 |
| search-signal: p95 (ms) | 0.339 | 0.353 | 4.017 | 33.126 |
| search-signal: peak RSS (MiB) | 5.84 | 5.90 | 15.08 | 6.67 |
| find-signal: probes | 36 | 36 | 36 | 36 |
| find-signal: matches | 6,744 | 6,744 | 6,744 | 6,744 |
| find-signal: p50 (ms) | 0.248 | 0.253 | 0.333 | 34.818 |
| find-signal: p95 (ms) | 0.335 | 0.351 | 3.710 | 35.897 |
| find-signal: peak RSS (MiB) | 5.95 | 6.05 | 15.16 | 6.69 |
| point: probes | 36 | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 | 36 |
| point: p50 (ms) | 0.246 | 0.244 | 0.096 | 13.387 |
| point: p95 (ms) | 0.331 | 0.332 | 0.304 | 33.807 |
| point: peak RSS (MiB) | 5.75 | 5.93 | 5.50 | 6.69 |

## Transaction results

### requests

Observations: 205,728. Null producer: 7.27 ms (baseline 7.19 ms).

| Metric | VTR at d1592e6 | VTR with block scans | FTR |
|---|---:|---:|---:|
| Write time (ms) | 25.74 | 25.46 | 37.05 |
| Write throughput (Mobs/s) | 7.991 | 8.081 | 5.553 |
| Read time (ms) | 11.97 | 11.97 | 11.23 |
| Read throughput (Mobs/s) | 17.184 | 17.193 | 18.315 |
| File size (MiB) | 0.684 | 0.684 | 4.424 |
| Bytes per observation | 3.48 | 3.48 | 22.55 |
| Logical bytes / file bytes | 19.52 | 19.52 | 3.02 |
| Write peak RSS (MiB) | 6.14 | 6.22 | 5.03 |
| Read peak RSS (MiB) | 5.88 | 5.96 | 8.73 |
| Capture time (ms) | 25.53 | 25.26 | 36.84 |
| Capture time (ns/tick) | 212.8 | 210.5 | 307.0 |
| File bytes per tick | 6.0 | 6.0 | 38.7 |
| Close time (ms) | 0.10 | 0.09 | 0.16 |
| Write CPU time (ms) | 26.65 | 26.33 | 37.66 |
| Write min / max (ms) | 25.44 / 25.79 | 25.17 / 25.48 | 36.26 / 37.48 |
| search-transaction: probes | 36 | 36 | 36 |
| search-transaction: matches | 27 | 27 | 27 |
| search-transaction: p50 (ms) | 0.049 | 0.048 | 3.332 |
| search-transaction: p95 (ms) | 0.127 | 0.123 | 4.282 |
| search-transaction: peak RSS (MiB) | 5.93 | 6.04 | 8.79 |
| find-transaction: probes | 36 | 36 | 36 |
| find-transaction: matches | 2,715 | 2,715 | 2,715 |
| find-transaction: p50 (ms) | 2.310 | 2.259 | 4.781 |
| find-transaction: p95 (ms) | 2.437 | 2.385 | 5.043 |
| find-transaction: peak RSS (MiB) | 5.87 | 5.98 | 8.83 |

### many-generators

Observations: 329,168. Null producer: 14.38 ms (baseline 13.96 ms).

| Metric | VTR at d1592e6 | VTR with block scans | FTR |
|---|---:|---:|---:|
| Write time (ms) | 47.18 | 48.09 | 66.87 |
| Write throughput (Mobs/s) | 6.977 | 6.844 | 4.922 |
| Read time (ms) | 19.57 | 20.12 | 20.90 |
| Read throughput (Mobs/s) | 16.817 | 16.364 | 15.750 |
| File size (MiB) | 1.244 | 1.244 | 7.571 |
| Bytes per observation | 3.96 | 3.96 | 24.12 |
| Logical bytes / file bytes | 17.15 | 17.15 | 2.82 |
| Write peak RSS (MiB) | 6.40 | 6.51 | 6.14 |
| Read peak RSS (MiB) | 6.50 | 6.53 | 11.95 |
| Capture time (ms) | 46.93 | 47.81 | 66.14 |
| Capture time (ns/tick) | 1955.6 | 1992.2 | 2755.8 |
| File bytes per tick | 54.4 | 54.4 | 330.8 |
| Close time (ms) | 0.11 | 0.13 | 0.67 |
| Write CPU time (ms) | 47.84 | 48.95 | 67.70 |
| Write min / max (ms) | 46.94 / 47.91 | 47.70 / 49.04 | 66.28 / 67.91 |
| search-transaction: probes | 36 | 36 | 36 |
| search-transaction: matches | 15 | 15 | 15 |
| search-transaction: p50 (ms) | 0.109 | 0.114 | 0.619 |
| search-transaction: p95 (ms) | 0.209 | 0.260 | 1.363 |
| search-transaction: peak RSS (MiB) | 6.50 | 6.70 | 11.97 |
| find-transaction: probes | 36 | 36 | 36 |
| find-transaction: matches | 537 | 537 | 537 |
| find-transaction: p50 (ms) | 2.060 | 2.125 | 1.329 |
| find-transaction: p95 (ms) | 2.293 | 2.397 | 1.458 |
| find-transaction: peak RSS (MiB) | 6.80 | 6.88 | 12.00 |

## Mixed signal and transaction results

### mixed

Observations: 1,341,285. Null producer: 12.40 ms (baseline 11.66 ms).

| Metric | VTR at d1592e6 | VTR with block scans | FST+FTR | VCD+FTR |
|---|---:|---:|---:|---:|
| Write time (ms) | 31.73 | 33.36 | 90.22 | 49.68 |
| Write throughput (Mobs/s) | 42.273 | 40.211 | 14.866 | 26.999 |
| Read time (ms) | 10.97 | 11.49 | 38.97 | 41.21 |
| Read throughput (Mobs/s) | 122.226 | 116.777 | 34.418 | 32.549 |
| File size (MiB) | 1.807 | 1.807 | 4.010 | 31.812 |
| Bytes per observation | 1.41 | 1.41 | 3.13 | 24.87 |
| Logical bytes / file bytes | 13.07 | 13.07 | 5.89 | 0.74 |
| Write peak RSS (MiB) | 14.23 | 14.41 | 41.16 | 6.20 |
| Read peak RSS (MiB) | 7.01 | 7.06 | 9.46 | 6.21 |
| Capture time (ms) | 29.11 | 30.30 | 45.37 | 48.92 |
| Capture time (ns/tick) | 1213.0 | 1262.6 | 1890.5 | 2038.3 |
| File bytes per tick | 78.9 | 78.9 | 175.2 | 1389.9 |
| Close time (ms) | 2.49 | 2.82 | 44.13 | 0.24 |
| Write CPU time (ms) | 32.28 | 34.31 | 91.03 | 50.47 |
| Write min / max (ms) | 31.64 / 32.17 | 32.95 / 33.47 | 89.10 / 99.67 | 48.91 / 50.11 |
| search-signal: probes | 36 | 36 | 36 | 36 |
| search-signal: matches | 294 | 294 | 294 | 294 |
| search-signal: p50 (ms) | 0.042 | 0.044 | 0.234 | 12.087 |
| search-signal: p95 (ms) | 0.109 | 0.126 | 1.961 | 16.935 |
| search-signal: peak RSS (MiB) | 6.26 | 6.32 | 9.95 | 6.68 |
| find-signal: probes | 36 | 36 | 36 | 36 |
| find-signal: matches | 53,496 | 53,496 | 53,496 | 53,496 |
| find-signal: p50 (ms) | 0.053 | 0.057 | 0.218 | 18.029 |
| find-signal: p95 (ms) | 0.153 | 0.164 | 1.861 | 18.627 |
| find-signal: peak RSS (MiB) | 6.21 | 6.29 | 9.92 | 6.63 |
| point: probes | 36 | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 | 36 |
| point: p50 (ms) | 0.047 | 0.049 | 0.037 | 12.053 |
| point: p95 (ms) | 0.110 | 0.122 | 0.157 | 16.758 |
| point: peak RSS (MiB) | 6.16 | 6.37 | 5.23 | 6.68 |
| search-transaction: probes | 36 | 36 | 36 | 36 |
| search-transaction: matches | 24 | 24 | 24 | 24 |
| search-transaction: p50 (ms) | 0.048 | 0.049 | 0.446 | 0.437 |
| search-transaction: p95 (ms) | 0.111 | 0.124 | 1.097 | 1.114 |
| search-transaction: peak RSS (MiB) | 5.75 | 5.86 | 6.12 | 6.15 |
| find-transaction: probes | 36 | 36 | 36 | 36 |
| find-transaction: matches | 543 | 543 | 543 | 543 |
| find-transaction: p50 (ms) | 0.760 | 0.777 | 1.094 | 1.096 |
| find-transaction: p95 (ms) | 0.825 | 0.904 | 1.217 | 1.176 |
| find-transaction: peak RSS (MiB) | 5.82 | 5.91 | 6.15 | 6.15 |

## GPU trace

Each of the 8 compute units has 4 SIMDs with 8 resident wave slots per SIMD and 42,500 instructions per slot at full scale. Each SIMD dispatches its oldest ready wave each clock. Lower-numbered slots are older. Younger waves can issue while an older wave awaits a load result or a free load/store port. Dispatch utilization counts grants across all 32 arbiters from clock zero through the last grant. Arithmetic and branch instructions span five stages. Loads and stores span eight. Zstandard capture, Rust activity index build and selective track loading run in separate processes. The reader retains eight wave slots, twelve located stage tracks and three of four statistics signals. The indexer runs with one worker and a 4 GiB budget. Build RSS is sampled before decoding. Decoded index size counts the retained table allocations.

| Metric | VTR at d1592e6 | VTR with block scans |
|---|---:|---:|
| Generator time (ms) | 6009.10 | 6084.63 |
| Generator peak RSS (MiB) | 9.24 | 9.43 |
| Trace size (MiB) | 410.28 | 410.28 |
| Dispatch utilization (%) | 99.17 | 99.17 |
| Index build time (ms) | 1037.63 | 1066.30 |
| Index build peak RSS (MiB) | 454.16 | 454.15 |
| Index size on disk (MiB) | 0.071 | 0.071 |
| Decoded index in memory (MiB) | 7.295 | 7.295 |
| Selected-track load time (ms) | 2951.85 | 3073.86 |
| Selected-track load peak RSS (MiB) | 1922.09 | 1922.18 |

### GPU arithmetic means

Each column averages three full-scale runs. Generator, indexer and reader run in separate processes.

| Metric | VTR at d1592e6 | VTR with block scans |
|---|---:|---:|
| Generator time (ms) | 6,018.655 | 6,080.978 |
| Generator peak RSS (MiB) | 9.195 | 9.280 |
| Trace size (bytes) | 430,210,621 | 430,210,621 |
| Dispatch utilization (%) | 99.172 | 99.172 |
| Index build time (ms) | 1,043.194 | 1,067.985 |
| Index build peak RSS (MiB) | 454.117 | 454.092 |
| Index size on disk (bytes) | 74,367 | 74,367 |
| Decoded index in memory (bytes) | 7,648,856 | 7,648,856 |
| Selected-track load time (ms) | 2,938.984 | 3,080.651 |
| Selected-track load peak RSS (MiB) | 1,922.064 | 1,922.133 |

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
