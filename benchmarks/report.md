# VTR synthetic format comparison

Status: **complete; all checks passed**. Elapsed suite time: **81.79 s** (budget 280 s; dependency setup/build excluded).

Host: Linux-7.0.0-43-generic-x86_64-with-glibc2.43. CPU affinity: 0. Repeats: 3. Scale divisor: 1. Format-order seed: 20261018.

VTR 3.5 was measured at revision `9705113`. VTR 4.0 and the comparison formats were measured in a second full suite with the same host, CPU affinity, workload and format order. Each VTR column summarizes its own three repetitions.

All 255 operation and repetition combinations reproduced the prior replay results, including every applicable checksum and query count. Against VTR 3.5, 195 of 196 reported VTR metrics matched or improved at the displayed precision. The many-generator workload closed in 0.14 ms, compared with 0.12 ms on 3.5.

Five interleaved pairs against the previous 4.0 revision (`4e56c5d`) measured 0.13 ms for many-generator close on both builds. Median GPU index build time moved from 1,058 to 1,046 ms, and selected-track load time moved from 2,970 to 3,005 ms. Trace and index sizes matched. In 40 additional pairs of mixed transaction searches, p95 moved from 0.102 to 0.110 ms while the median of each run’s median stayed at 0.049 ms.

All backends share one logical CPU and synchronous producers. Binary formats use LZ4, except the gpu-trace profile, which uses Zstandard level 1. Writes include generation, capture, encoding, compression, metadata/indexing, final drain, and close. Buffered I/O is used; fsync and storage durability are not measured. Common-format reads decode every observation and checksum all values/attributes. Read/query results are checked against an independently replayed producer. Fresh processes isolate peak RSS; OS page cache is warm after writing. Every query opens a fresh reader, including metadata/index preparation and close in its latency.

Mobs/s means millions of signal changes or transactions per second; mixed workloads count both. Times and rates are medians of complete repetitions. RSS is the maximum per operation across repetitions. File size includes metadata and indexes (both files for paired formats). Logical bytes count fixed binary observation fields, not in-memory object sizes; logical/file is a defined normalization, not a claim about compression of identical input bytes. A dash indicates an unavailable measurement in an incomplete run.

Capture is the entire producer loop including synchronous tracer work and any stalls; it is not an asynchronous enqueue-only measurement. Close includes final encoding and flushing. The null producer follows the same generation and lifetime schedule with a counting sink. CPU time includes process startup; wall timings start inside the executable.

Twelve deterministic probes per operation and repetition include hits, guaranteed absent values, different sources, and bounded or whole-trace searches. Signal search returns matching transitions in an inclusive window. Transaction search returns all overlapping transactions for a generator whose address attribute equals the target. The find-signal and find-transaction operations apply the same predicates across the entire trace. Point queries return the value already in effect, including during idle windows. p95 is the nearest-rank percentile over all probes, not a confidence interval. All individual timings, counts, checksums, and build provenance are in raw.json.

## Waveform results

### core

The producer emitted 6,291,079 observations. Its null-sink medians were 47.40 ms in the baseline suite and 47.31 ms in the candidate suite.

| Metric | VTR 3.5 | VTR 4.0 | FST | VCD |
|---|---:|---:|---:|---:|
| Write time (ms) | 108.76 | 99.75 | 600.31 | 180.35 |
| Write throughput (Mobs/s) | 57.842 | 63.070 | 10.480 | 34.883 |
| Read time (ms) | 38.34 | 32.92 | 164.80 | 183.28 |
| Read throughput (Mobs/s) | 164.096 | 191.082 | 38.174 | 34.324 |
| File size (MiB) | 7.695 | 7.631 | 8.941 | 149.324 |
| Bytes per observation | 1.28 | 1.27 | 1.49 | 24.89 |
| Logical bytes / file bytes | 11.86 | 11.96 | 10.21 | 0.61 |
| Write peak RSS (MiB) | 19.16 | 13.86 | 141.06 | 5.58 |
| Read peak RSS (MiB) | 14.12 | 12.46 | 26.29 | 5.23 |
| Capture time (ms) | 107.35 | 98.44 | 527.28 | 179.67 |
| Capture time (ns/tick) | 223.6 | 205.1 | 1098.5 | 374.3 |
| File bytes per tick | 16.8 | 16.7 | 19.5 | 326.2 |
| Close time (ms) | 1.29 | 1.20 | 74.41 | 0.13 |
| Write CPU time (ms) | 109.20 | 100.60 | 601.18 | 181.09 |
| Write min / max (ms) | 105.95 / 111.08 | 99.05 / 103.58 | 582.74 / 627.17 | 169.87 / 209.36 |
| search-signal: probes | 36 | 36 | 36 | 36 |
| search-signal: matches | 291 | 291 | 291 | 291 |
| search-signal: p50 (ms) | 0.112 | 0.026 | 2.383 | 56.247 |
| search-signal: p95 (ms) | 0.383 | 0.082 | 6.090 | 90.297 |
| search-signal: peak RSS (MiB) | 7.69 | 6.33 | 27.05 | 6.66 |
| find-signal: probes | 36 | 36 | 36 | 36 |
| find-signal: matches | 1,068,627 | 1,068,627 | 1,068,627 | 1,068,627 |
| find-signal: p50 (ms) | 0.625 | 0.287 | 2.917 | 93.601 |
| find-signal: p95 (ms) | 2.737 | 2.211 | 8.406 | 96.468 |
| find-signal: peak RSS (MiB) | 10.21 | 8.76 | 27.06 | 6.69 |
| point: probes | 36 | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 | 36 |
| point: p50 (ms) | 0.117 | 0.036 | 0.353 | 55.312 |
| point: p95 (ms) | 0.420 | 0.299 | 1.311 | 88.433 |
| point: peak RSS (MiB) | 7.71 | 6.41 | 8.98 | 6.68 |

### soc

The producer emitted 20,143,793 observations. Its null-sink medians were 137.78 ms in the baseline suite and 139.03 ms in the candidate suite.

| Metric | VTR 3.5 | VTR 4.0 | FST | VCD |
|---|---:|---:|---:|---:|
| Write time (ms) | 389.11 | 306.67 | 805.18 | 630.80 |
| Write throughput (Mobs/s) | 51.769 | 65.685 | 25.018 | 31.934 |
| Read time (ms) | 117.16 | 102.01 | 579.33 | 566.65 |
| Read throughput (Mobs/s) | 171.934 | 197.476 | 34.771 | 35.549 |
| File size (MiB) | 24.579 | 24.278 | 52.345 | 485.555 |
| Bytes per observation | 1.28 | 1.26 | 2.72 | 25.28 |
| Logical bytes / file bytes | 11.89 | 12.04 | 5.58 | 0.60 |
| Write peak RSS (MiB) | 16.31 | 13.99 | 145.58 | 5.75 |
| Read peak RSS (MiB) | 30.64 | 29.73 | 22.73 | 5.36 |
| Capture time (ms) | 382.12 | 304.05 | 780.66 | 629.88 |
| Capture time (ns/tick) | 15921.7 | 12669.0 | 32527.3 | 26245.1 |
| File bytes per tick | 1073.9 | 1060.7 | 2287.0 | 21214.2 |
| Close time (ms) | 5.85 | 1.56 | 23.99 | 0.18 |
| Write CPU time (ms) | 390.01 | 307.38 | 805.56 | 630.10 |
| Write min / max (ms) | 388.03 / 402.19 | 293.02 / 309.91 | 802.10 / 815.17 | 599.12 / 719.06 |
| search-signal: probes | 36 | 36 | 36 | 36 |
| search-signal: matches | 297 | 297 | 297 | 297 |
| search-signal: p50 (ms) | 0.420 | 0.247 | 0.403 | 178.290 |
| search-signal: p95 (ms) | 0.615 | 0.370 | 6.390 | 257.236 |
| search-signal: peak RSS (MiB) | 7.04 | 6.64 | 22.75 | 6.68 |
| find-signal: probes | 36 | 36 | 36 | 36 |
| find-signal: matches | 53,517 | 53,517 | 53,517 | 53,517 |
| find-signal: p50 (ms) | 0.557 | 0.327 | 6.987 | 272.066 |
| find-signal: p95 (ms) | 0.723 | 0.457 | 7.398 | 277.201 |
| find-signal: peak RSS (MiB) | 9.45 | 9.00 | 22.40 | 6.65 |
| point: probes | 36 | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 | 36 |
| point: p50 (ms) | 0.409 | 0.246 | 0.194 | 178.447 |
| point: p95 (ms) | 0.572 | 0.350 | 0.305 | 248.182 |
| point: peak RSS (MiB) | 7.03 | 6.64 | 5.09 | 6.69 |

### idle

The producer emitted 2,547,072 observations. Its null-sink medians were 17.28 ms in the baseline suite and 18.18 ms in the candidate suite.

| Metric | VTR 3.5 | VTR 4.0 | FST | VCD |
|---|---:|---:|---:|---:|
| Write time (ms) | 54.48 | 44.82 | 115.96 | 86.52 |
| Write throughput (Mobs/s) | 46.754 | 56.826 | 21.966 | 29.440 |
| Read time (ms) | 16.30 | 15.75 | 74.44 | 73.65 |
| Read throughput (Mobs/s) | 156.221 | 161.731 | 34.215 | 34.583 |
| File size (MiB) | 1.732 | 1.596 | 4.165 | 61.551 |
| Bytes per observation | 0.71 | 0.66 | 1.71 | 25.34 |
| Logical bytes / file bytes | 21.34 | 23.16 | 8.88 | 0.60 |
| Write peak RSS (MiB) | 15.44 | 14.70 | 77.68 | 5.73 |
| Read peak RSS (MiB) | 7.86 | 7.21 | 14.74 | 5.38 |
| Capture time (ms) | 46.37 | 41.32 | 59.92 | 85.59 |
| Capture time (ns/tick) | 966.1 | 860.8 | 1248.3 | 1783.0 |
| File bytes per tick | 37.8 | 34.9 | 91.0 | 1344.6 |
| Close time (ms) | 6.93 | 2.55 | 55.45 | 0.18 |
| Write CPU time (ms) | 55.11 | 45.77 | 116.66 | 87.23 |
| Write min / max (ms) | 53.90 / 55.70 | 44.23 / 45.46 | 111.53 / 117.36 | 68.91 / 97.90 |
| search-signal: probes | 36 | 36 | 36 | 36 |
| search-signal: matches | 3 | 3 | 3 | 3 |
| search-signal: p50 (ms) | 0.383 | 0.243 | 0.336 | 13.572 |
| search-signal: p95 (ms) | 0.617 | 0.378 | 4.157 | 34.049 |
| search-signal: peak RSS (MiB) | 6.72 | 5.92 | 15.09 | 6.66 |
| find-signal: probes | 36 | 36 | 36 | 36 |
| find-signal: matches | 6,744 | 6,744 | 6,744 | 6,744 |
| find-signal: p50 (ms) | 0.408 | 0.245 | 0.330 | 35.221 |
| find-signal: p95 (ms) | 0.636 | 0.355 | 3.969 | 36.160 |
| find-signal: peak RSS (MiB) | 6.79 | 6.05 | 15.17 | 6.69 |
| point: probes | 36 | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 | 36 |
| point: p50 (ms) | 0.419 | 0.243 | 0.098 | 13.743 |
| point: p95 (ms) | 0.579 | 0.348 | 0.298 | 34.701 |
| point: peak RSS (MiB) | 6.80 | 5.91 | 5.48 | 6.68 |

## Transaction results

### requests

The producer emitted 205,728 observations. Its null-sink medians were 7.06 ms in the baseline suite and 7.37 ms in the candidate suite.

| Metric | VTR 3.5 | VTR 4.0 | FTR |
|---|---:|---:|---:|
| Write time (ms) | 27.54 | 25.35 | 38.12 |
| Write throughput (Mobs/s) | 7.469 | 8.116 | 5.396 |
| Read time (ms) | 14.16 | 11.69 | 11.51 |
| Read throughput (Mobs/s) | 14.533 | 17.593 | 17.870 |
| File size (MiB) | 1.046 | 0.684 | 4.424 |
| Bytes per observation | 5.33 | 3.48 | 22.55 |
| Logical bytes / file bytes | 12.75 | 19.52 | 3.02 |
| Write peak RSS (MiB) | 6.45 | 6.27 | 4.92 |
| Read peak RSS (MiB) | 6.33 | 5.98 | 8.82 |
| Capture time (ms) | 27.27 | 25.11 | 37.90 |
| Capture time (ns/tick) | 227.3 | 209.3 | 315.8 |
| File bytes per tick | 9.1 | 6.0 | 38.7 |
| Close time (ms) | 0.11 | 0.10 | 0.17 |
| Write CPU time (ms) | 28.32 | 26.24 | 38.92 |
| Write min / max (ms) | 27.42 / 28.34 | 25.10 / 25.96 | 36.44 / 38.56 |
| search-transaction: probes | 36 | 36 | 36 |
| search-transaction: matches | 27 | 27 | 27 |
| search-transaction: p50 (ms) | 0.069 | 0.049 | 3.337 |
| search-transaction: p95 (ms) | 0.132 | 0.131 | 4.103 |
| search-transaction: peak RSS (MiB) | 6.34 | 6.04 | 8.89 |
| find-transaction: probes | 36 | 36 | 36 |
| find-transaction: matches | 2,715 | 2,715 | 2,715 |
| find-transaction: p50 (ms) | 3.459 | 2.231 | 4.800 |
| find-transaction: p95 (ms) | 3.709 | 2.316 | 5.058 |
| find-transaction: peak RSS (MiB) | 6.31 | 6.04 | 8.79 |

### many-generators

The producer emitted 329,168 observations. Its null-sink medians were 13.58 ms in the baseline suite and 13.85 ms in the candidate suite.

| Metric | VTR 3.5 | VTR 4.0 | FTR |
|---|---:|---:|---:|
| Write time (ms) | 50.55 | 47.97 | 66.85 |
| Write throughput (Mobs/s) | 6.511 | 6.861 | 4.924 |
| Read time (ms) | 23.23 | 19.90 | 20.40 |
| Read throughput (Mobs/s) | 14.168 | 16.538 | 16.139 |
| File size (MiB) | 1.662 | 1.244 | 7.571 |
| Bytes per observation | 5.29 | 3.96 | 24.12 |
| Logical bytes / file bytes | 12.84 | 17.15 | 2.82 |
| Write peak RSS (MiB) | 6.62 | 6.38 | 6.18 |
| Read peak RSS (MiB) | 7.18 | 6.62 | 11.82 |
| Capture time (ms) | 50.26 | 47.69 | 66.06 |
| Capture time (ns/tick) | 2094.0 | 1987.1 | 2752.6 |
| File bytes per tick | 72.6 | 54.4 | 330.8 |
| Close time (ms) | 0.12 | 0.14 | 0.70 |
| Write CPU time (ms) | 51.16 | 48.81 | 67.59 |
| Write min / max (ms) | 50.22 / 50.98 | 46.69 / 48.42 | 65.79 / 67.42 |
| search-transaction: probes | 36 | 36 | 36 |
| search-transaction: matches | 15 | 15 | 15 |
| search-transaction: p50 (ms) | 0.146 | 0.111 | 0.605 |
| search-transaction: p95 (ms) | 0.239 | 0.234 | 1.351 |
| search-transaction: peak RSS (MiB) | 7.11 | 6.54 | 11.99 |
| find-transaction: probes | 36 | 36 | 36 |
| find-transaction: matches | 537 | 537 | 537 |
| find-transaction: p50 (ms) | 3.553 | 2.100 | 1.312 |
| find-transaction: p95 (ms) | 3.852 | 2.382 | 1.373 |
| find-transaction: peak RSS (MiB) | 7.36 | 6.88 | 11.98 |

## Mixed signal and transaction results

### mixed

The producer emitted 1,341,285 observations. Its null-sink medians were 11.80 ms in the baseline suite and 12.06 ms in the candidate suite.

| Metric | VTR 3.5 | VTR 4.0 | FST+FTR | VCD+FTR |
|---|---:|---:|---:|---:|
| Write time (ms) | 35.64 | 32.82 | 84.89 | 48.56 |
| Write throughput (Mobs/s) | 37.630 | 40.864 | 15.801 | 27.623 |
| Read time (ms) | 13.23 | 11.44 | 38.02 | 40.81 |
| Read throughput (Mobs/s) | 101.365 | 117.219 | 35.283 | 32.868 |
| File size (MiB) | 1.970 | 1.807 | 4.010 | 31.812 |
| Bytes per observation | 1.54 | 1.41 | 3.13 | 24.87 |
| Logical bytes / file bytes | 11.98 | 13.07 | 5.89 | 0.74 |
| Write peak RSS (MiB) | 15.77 | 14.07 | 41.16 | 6.11 |
| Read peak RSS (MiB) | 7.54 | 7.05 | 9.50 | 6.13 |
| Capture time (ms) | 31.65 | 29.77 | 45.50 | 47.78 |
| Capture time (ns/tick) | 1318.6 | 1240.2 | 1895.9 | 1991.0 |
| File bytes per tick | 86.1 | 78.9 | 175.2 | 1389.9 |
| Close time (ms) | 3.78 | 2.84 | 38.40 | 0.26 |
| Write CPU time (ms) | 36.20 | 33.86 | 85.70 | 49.24 |
| Write min / max (ms) | 35.63 / 35.77 | 32.58 / 33.33 | 83.18 / 85.21 | 48.47 / 51.97 |
| search-signal: probes | 36 | 36 | 36 | 36 |
| search-signal: matches | 294 | 294 | 294 | 294 |
| search-signal: p50 (ms) | 0.080 | 0.043 | 0.219 | 11.690 |
| search-signal: p95 (ms) | 0.220 | 0.118 | 1.972 | 16.522 |
| search-signal: peak RSS (MiB) | 6.79 | 6.31 | 9.95 | 6.77 |
| find-signal: probes | 36 | 36 | 36 | 36 |
| find-signal: matches | 53,496 | 53,496 | 53,496 | 53,496 |
| find-signal: p50 (ms) | 0.092 | 0.054 | 0.213 | 17.372 |
| find-signal: p95 (ms) | 0.234 | 0.158 | 1.747 | 18.130 |
| find-signal: peak RSS (MiB) | 6.74 | 6.32 | 9.96 | 6.66 |
| point: probes | 36 | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 | 36 |
| point: p50 (ms) | 0.085 | 0.048 | 0.037 | 11.522 |
| point: p95 (ms) | 0.211 | 0.121 | 0.139 | 16.539 |
| point: peak RSS (MiB) | 6.77 | 6.38 | 5.24 | 6.66 |
| search-transaction: probes | 36 | 36 | 36 | 36 |
| search-transaction: matches | 24 | 24 | 24 | 24 |
| search-transaction: p50 (ms) | 0.075 | 0.050 | 0.435 | 0.431 |
| search-transaction: p95 (ms) | 0.145 | 0.122 | 1.090 | 1.096 |
| search-transaction: peak RSS (MiB) | 5.96 | 5.89 | 6.16 | 6.07 |
| find-transaction: probes | 36 | 36 | 36 | 36 |
| find-transaction: matches | 543 | 543 | 543 | 543 |
| find-transaction: p50 (ms) | 1.276 | 0.777 | 1.060 | 1.092 |
| find-transaction: p95 (ms) | 1.414 | 0.873 | 1.135 | 1.151 |
| find-transaction: peak RSS (MiB) | 5.96 | 5.89 | 6.09 | 6.08 |

## GPU trace

Each of the 8 compute units has 4 SIMDs with 8 resident wave slots per SIMD and 42,500 instructions per slot at full scale. Each SIMD dispatches its oldest ready wave each clock. Lower-numbered slots are older. Younger waves can issue while an older wave awaits a load result or a free load/store port. Dispatch utilization counts grants across all 32 arbiters from clock zero through the last grant. Arithmetic and branch instructions span five stages. Loads and stores span eight. Zstandard capture, Rust activity index build and selective track loading run in separate processes. The reader retains eight wave slots, twelve located stage tracks and three of four statistics signals. The indexer runs with one worker and a 4 GiB budget. Build RSS is sampled before decoding. Decoded index size counts the retained table allocations.

| Metric | VTR 3.5 | VTR 4.0 |
|---|---:|---:|
| Generator time (ms) | 7480.27 | 5919.88 |
| Generator peak RSS (MiB) | 13.16 | 9.34 |
| Trace size (MiB) | 428.38 | 410.28 |
| Dispatch utilization (%) | 99.17 | 99.17 |
| Index build time (ms) | 1867.10 | 1034.08 |
| Index build peak RSS (MiB) | 472.17 | 454.09 |
| Index size on disk (MiB) | 0.071 | 0.071 |
| Decoded index in memory (MiB) | 9.869 | 7.295 |
| Selected-track load time (ms) | 4152.98 | 2928.87 |
| Selected-track load peak RSS (MiB) | 1990.64 | 1922.23 |

### GPU arithmetic means

Each value averages three full-scale repetitions. Memory peaks come from separate generator, indexer and reader processes. Index allocation and file sizes are shown in bytes to preserve differences below one MiB.

| Metric | VTR 3.5 | VTR 4.0 |
|---|---:|---:|
| Generator time (ms) | 7,495.360 | 5,921.097 |
| Generator peak RSS (MiB) | 13.105 | 9.270 |
| Trace size (bytes) | 449,189,534 | 430,210,621 |
| Dispatch utilization (%) | 99.172 | 99.172 |
| Index build time (ms) | 1,870.420 | 1,032.325 |
| Index build peak RSS (MiB) | 472.142 | 454.053 |
| Index size on disk (bytes) | 74,367 | 74,367 |
| Decoded index in memory (bytes) | 10,348,208 | 7,648,856 |
| Selected-track load time (ms) | 4,157.164 | 2,941.363 |
| Selected-track load peak RSS (MiB) | 1,990.626 | 1,922.161 |

## Rust counter capture and sparse activity indexing

A Rust inline writer declared 256 signals and updated one on each of 2,097,152 ticks, with 32,768 updates per block and default LZ4 compression. The counter advanced by one modulo 65,536. Both readers verified every counter sample in the final trace. The indexing workload used an alternating one-bit clock on the same schedule. Each timed invocation opened the trace, built a fresh sidecar with a 128 MiB budget, and loaded the index. Index times are process wall-clock medians over 30 builds per configuration on logical CPUs 4–11.

| Metric | VTR 3.5 | VTR 4.0 before fixes | VTR 4.0 at `4e56c5d` |
|---|---:|---:|---:|
| Counter trace size (bytes) | 52,346 | 4,211,868 | 16,860 |
| Clock index, one worker (ms) | 7.34 | 7.41 | 6.98 |
| Clock index, eight workers (ms) | 2.50 | 8.70 | 2.62 |

On the same clock trace, 30 interleaved builds per configuration measured 6.94 ms before the reader changes and 6.92 ms after them with one worker. With eight workers the medians were 2.49 ms and 2.43 ms, respectively.

## Format and profiling

Consecutive clock ticks and regularly sampled counters have direct encodings. Scalar transaction pages store ID and time differences and pack low-range payload fields. The page layout draws on columnar byte splitting and integer delta coding. [Parquet encoding specification](https://parquet.apache.org/docs/file-format/data-pages/encodings/)

CPU sampling during development attributed 23% of a many-generator search to identifying which generators appeared on a page. The reader now stops that scan once it has seen every generator in the block. A separate close-only profile showed about one third of CPU samples in allocator free and consolidation routines. The inline writer caps its list of reusable payload buffers.

Both suites ran on an Intel Core Ultra 7 265K. Reproduce the measurements at the corresponding revision with `python3 benchmarks/build.py` followed by `python3 benchmarks/run.py`. The latter runs three full-scale repetitions by default.

## Interpretation

VTR uses the native C++20 reader and writer in vtr-cpp. FST uses upstream libfst. FTR uses LWTR4SC's standalone upstream writer, bypassing SystemC. VCD uses the included buffered C++ writer and streaming subset reader. FTR reads use the included CBOR/LZ4 subset reader, with stream/time chunk pruning. These read timings compare the named implementations, not inherent format limits. Timed VTR reads and queries explicitly disable whole-section checksum verification; replay validation still checks every decoded observation against the producer. VTR and FST use native signal/time selection; VCD scans from the beginning. FTR and VTR filter attribute values after selecting candidate transactions; no secondary value index is built. The FTR header scan/index is charged on every open. No result asserts asynchronous scaling, four-state/wide-vector performance, recovery, or rich owner/stage/relation navigation in the common-format workloads.
