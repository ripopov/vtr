# VTR synthetic format comparison

Status: **complete; all checks passed**. Elapsed suite time: **82.08 s** (budget 280 s; dependency setup/build excluded).

Host: Linux-7.0.0-43-generic-x86_64-with-glibc2.43. CPU affinity: 0. Repeats: 3. Scale divisor: 1. Format-order seed: 20261018.

VTR 3.5 was measured at revision `9705113`. VTR 4.0 and the comparison formats were measured in a second full suite with the same host, CPU affinity, workload and format order. Each VTR column summarizes its own three repetitions.

All 255 operation and repetition combinations matched the baseline replay checksums and query counts where applicable. Of the 196 VTR metrics, 195 matched or improved on the same-host VTR 3.5 baseline. Median core close time was 1.298 ms on 4.0 and 1.294 ms on 3.5. In 24 alternating pairs, median core close time was 1.40 ms on 4.0 and 1.60 ms on 3.5. All 196 metrics matched or improved on the previously committed report.

All backends share one logical CPU and synchronous producers. Binary formats use LZ4, except the gpu-trace profile, which uses Zstandard level 1. Writes include generation, capture, encoding, compression, metadata/indexing, final drain, and close. Buffered I/O is used; fsync and storage durability are not measured. Common-format reads decode every observation and checksum all values/attributes. Read/query results are checked against an independently replayed producer. Fresh processes isolate peak RSS; OS page cache is warm after writing. Every query opens a fresh reader, including metadata/index preparation and close in its latency.

Mobs/s means millions of signal changes or transactions per second; mixed workloads count both. Times and rates are medians of complete repetitions. RSS is the maximum per operation across repetitions. File size includes metadata and indexes (both files for paired formats). Logical bytes count fixed binary observation fields, not in-memory object sizes; logical/file is a defined normalization, not a claim about compression of identical input bytes. A dash indicates an unavailable measurement in an incomplete run.

Capture is the entire producer loop including synchronous tracer work and any stalls; it is not an asynchronous enqueue-only measurement. Close includes final encoding and flushing. The null producer follows the same generation and lifetime schedule with a counting sink. CPU time includes process startup; wall timings start inside the executable.

Twelve deterministic probes per operation and repetition include hits, guaranteed absent values, different sources, and bounded or whole-trace searches. Signal search returns matching transitions in an inclusive window. Transaction search returns all overlapping transactions for a generator whose address attribute equals the target. The find-signal and find-transaction operations apply the same predicates across the entire trace. Point queries return the value already in effect, including during idle windows. p95 is the nearest-rank percentile over all probes, not a confidence interval. All individual timings, counts, checksums, and build provenance are in raw.json.

## Waveform results

### core

The producer emitted 6,291,079 observations. Its null-sink medians were 47.40 ms in the baseline suite and 47.61 ms in the candidate suite.

| Metric | VTR 3.5 | VTR 4.0 | FST | VCD |
|---|---:|---:|---:|---:|
| Write time (ms) | 108.76 | 102.20 | 614.81 | 208.14 |
| Write throughput (Mobs/s) | 57.842 | 61.556 | 10.233 | 30.225 |
| Read time (ms) | 38.34 | 33.11 | 168.80 | 182.77 |
| Read throughput (Mobs/s) | 164.096 | 189.996 | 37.270 | 34.421 |
| File size (MiB) | 7.695 | 7.631 | 8.941 | 149.324 |
| Bytes per observation | 1.28 | 1.27 | 1.49 | 24.89 |
| Logical bytes / file bytes | 11.86 | 11.96 | 10.21 | 0.61 |
| Write peak RSS (MiB) | 19.16 | 14.15 | 140.93 | 5.53 |
| Read peak RSS (MiB) | 14.12 | 12.47 | 26.44 | 5.27 |
| Capture time (ms) | 107.35 | 100.78 | 543.72 | 207.44 |
| Capture time (ns/tick) | 223.6 | 210.0 | 1132.7 | 432.2 |
| File bytes per tick | 16.8 | 16.7 | 19.5 | 326.2 |
| Close time (ms) | 1.29 | 1.30 | 70.95 | 0.14 |
| Write CPU time (ms) | 109.20 | 102.99 | 612.69 | 200.29 |
| Write min / max (ms) | 105.95 / 111.08 | 99.77 / 107.81 | 548.52 / 667.52 | 199.84 / 343.35 |
| search-signal: probes | 36 | 36 | 36 | 36 |
| search-signal: matches | 291 | 291 | 291 | 291 |
| search-signal: p50 (ms) | 0.112 | 0.027 | 2.470 | 55.666 |
| search-signal: p95 (ms) | 0.383 | 0.090 | 6.354 | 88.270 |
| search-signal: peak RSS (MiB) | 7.69 | 6.46 | 27.05 | 6.69 |
| find-signal: probes | 36 | 36 | 36 | 36 |
| find-signal: matches | 1,068,627 | 1,068,627 | 1,068,627 | 1,068,627 |
| find-signal: p50 (ms) | 0.625 | 0.279 | 2.988 | 92.294 |
| find-signal: p95 (ms) | 2.737 | 2.196 | 8.434 | 95.256 |
| find-signal: peak RSS (MiB) | 10.21 | 8.95 | 27.09 | 6.66 |
| point: probes | 36 | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 | 36 |
| point: p50 (ms) | 0.117 | 0.037 | 0.358 | 55.649 |
| point: p95 (ms) | 0.420 | 0.302 | 1.256 | 88.877 |
| point: peak RSS (MiB) | 7.71 | 6.39 | 9.05 | 6.72 |

### soc

The producer emitted 20,143,793 observations. Its null-sink medians were 137.78 ms in the baseline suite and 137.83 ms in the candidate suite.

| Metric | VTR 3.5 | VTR 4.0 | FST | VCD |
|---|---:|---:|---:|---:|
| Write time (ms) | 389.11 | 301.23 | 828.06 | 544.96 |
| Write throughput (Mobs/s) | 51.769 | 66.871 | 24.327 | 36.964 |
| Read time (ms) | 117.16 | 104.82 | 586.30 | 564.54 |
| Read throughput (Mobs/s) | 171.934 | 192.183 | 34.357 | 35.682 |
| File size (MiB) | 24.579 | 24.278 | 52.345 | 485.555 |
| Bytes per observation | 1.28 | 1.26 | 2.72 | 25.28 |
| Logical bytes / file bytes | 11.89 | 12.04 | 5.58 | 0.60 |
| Write peak RSS (MiB) | 16.31 | 13.84 | 145.47 | 5.70 |
| Read peak RSS (MiB) | 30.64 | 29.73 | 22.69 | 5.27 |
| Capture time (ms) | 382.12 | 298.82 | 804.19 | 544.02 |
| Capture time (ns/tick) | 15921.7 | 12451.0 | 33507.8 | 22667.7 |
| File bytes per tick | 1073.9 | 1060.7 | 2287.0 | 21214.2 |
| Close time (ms) | 5.85 | 1.44 | 23.37 | 0.18 |
| Write CPU time (ms) | 390.01 | 302.10 | 828.51 | 545.69 |
| Write min / max (ms) | 388.03 / 402.19 | 300.51 / 304.39 | 823.53 / 830.85 | 526.52 / 571.00 |
| search-signal: probes | 36 | 36 | 36 | 36 |
| search-signal: matches | 297 | 297 | 297 | 297 |
| search-signal: p50 (ms) | 0.420 | 0.252 | 0.409 | 180.642 |
| search-signal: p95 (ms) | 0.615 | 0.374 | 6.200 | 249.957 |
| search-signal: peak RSS (MiB) | 7.04 | 6.54 | 22.74 | 6.73 |
| find-signal: probes | 36 | 36 | 36 | 36 |
| find-signal: matches | 53,517 | 53,517 | 53,517 | 53,517 |
| find-signal: p50 (ms) | 0.557 | 0.336 | 6.854 | 267.783 |
| find-signal: p95 (ms) | 0.723 | 0.455 | 7.261 | 274.271 |
| find-signal: peak RSS (MiB) | 9.45 | 8.84 | 22.44 | 6.70 |
| point: probes | 36 | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 | 36 |
| point: p50 (ms) | 0.409 | 0.247 | 0.196 | 178.203 |
| point: p95 (ms) | 0.572 | 0.342 | 0.288 | 246.457 |
| point: peak RSS (MiB) | 7.03 | 6.71 | 5.16 | 6.68 |

### idle

The producer emitted 2,547,072 observations. Its null-sink medians were 17.28 ms in the baseline suite and 17.45 ms in the candidate suite.

| Metric | VTR 3.5 | VTR 4.0 | FST | VCD |
|---|---:|---:|---:|---:|
| Write time (ms) | 54.48 | 43.71 | 116.12 | 69.75 |
| Write throughput (Mobs/s) | 46.754 | 58.269 | 21.934 | 36.519 |
| Read time (ms) | 16.30 | 15.59 | 73.88 | 72.80 |
| Read throughput (Mobs/s) | 156.221 | 163.419 | 34.475 | 34.989 |
| File size (MiB) | 1.732 | 1.596 | 4.165 | 61.551 |
| Bytes per observation | 0.71 | 0.66 | 1.71 | 25.34 |
| Logical bytes / file bytes | 21.34 | 23.16 | 8.88 | 0.60 |
| Write peak RSS (MiB) | 15.44 | 14.62 | 77.65 | 5.70 |
| Read peak RSS (MiB) | 7.86 | 7.19 | 14.67 | 5.34 |
| Capture time (ms) | 46.37 | 40.70 | 59.00 | 68.93 |
| Capture time (ns/tick) | 966.1 | 847.8 | 1229.1 | 1436.1 |
| File bytes per tick | 37.8 | 34.9 | 91.0 | 1344.6 |
| Close time (ms) | 6.93 | 2.10 | 54.97 | 0.17 |
| Write CPU time (ms) | 55.11 | 44.30 | 116.59 | 70.36 |
| Write min / max (ms) | 53.90 / 55.70 | 43.69 / 43.88 | 113.10 / 116.17 | 68.99 / 70.70 |
| search-signal: probes | 36 | 36 | 36 | 36 |
| search-signal: matches | 3 | 3 | 3 | 3 |
| search-signal: p50 (ms) | 0.383 | 0.241 | 0.322 | 13.729 |
| search-signal: p95 (ms) | 0.617 | 0.345 | 3.960 | 33.892 |
| search-signal: peak RSS (MiB) | 6.72 | 5.89 | 15.23 | 6.66 |
| find-signal: probes | 36 | 36 | 36 | 36 |
| find-signal: matches | 6,744 | 6,744 | 6,744 | 6,744 |
| find-signal: p50 (ms) | 0.408 | 0.251 | 0.326 | 35.096 |
| find-signal: p95 (ms) | 0.636 | 0.349 | 3.526 | 36.306 |
| find-signal: peak RSS (MiB) | 6.79 | 6.04 | 15.16 | 6.66 |
| point: probes | 36 | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 | 36 |
| point: p50 (ms) | 0.419 | 0.240 | 0.095 | 13.279 |
| point: p95 (ms) | 0.579 | 0.345 | 0.276 | 33.001 |
| point: peak RSS (MiB) | 6.80 | 5.86 | 5.55 | 6.66 |

## Transaction results

### requests

The producer emitted 205,728 observations. Its null-sink medians were 7.06 ms in the baseline suite and 7.21 ms in the candidate suite.

| Metric | VTR 3.5 | VTR 4.0 | FTR |
|---|---:|---:|---:|
| Write time (ms) | 27.54 | 25.40 | 37.51 |
| Write throughput (Mobs/s) | 7.469 | 8.101 | 5.484 |
| Read time (ms) | 14.16 | 11.69 | 11.06 |
| Read throughput (Mobs/s) | 14.533 | 17.603 | 18.593 |
| File size (MiB) | 1.046 | 0.684 | 4.424 |
| Bytes per observation | 5.33 | 3.48 | 22.55 |
| Logical bytes / file bytes | 12.75 | 19.52 | 3.02 |
| Write peak RSS (MiB) | 6.45 | 6.29 | 4.97 |
| Read peak RSS (MiB) | 6.33 | 6.05 | 8.79 |
| Capture time (ms) | 27.27 | 25.18 | 37.29 |
| Capture time (ns/tick) | 227.3 | 209.8 | 310.8 |
| File bytes per tick | 9.1 | 6.0 | 38.7 |
| Close time (ms) | 0.11 | 0.10 | 0.14 |
| Write CPU time (ms) | 28.32 | 26.03 | 38.14 |
| Write min / max (ms) | 27.42 / 28.34 | 25.04 / 25.52 | 36.04 / 38.40 |
| search-transaction: probes | 36 | 36 | 36 |
| search-transaction: matches | 27 | 27 | 27 |
| search-transaction: p50 (ms) | 0.069 | 0.049 | 3.303 |
| search-transaction: p95 (ms) | 0.132 | 0.119 | 4.189 |
| search-transaction: peak RSS (MiB) | 6.34 | 5.96 | 8.83 |
| find-transaction: probes | 36 | 36 | 36 |
| find-transaction: matches | 2,715 | 2,715 | 2,715 |
| find-transaction: p50 (ms) | 3.459 | 2.246 | 4.684 |
| find-transaction: p95 (ms) | 3.709 | 2.371 | 4.964 |
| find-transaction: peak RSS (MiB) | 6.31 | 6.03 | 8.79 |

### many-generators

The producer emitted 329,168 observations. Its null-sink medians were 13.58 ms in the baseline suite and 13.81 ms in the candidate suite.

| Metric | VTR 3.5 | VTR 4.0 | FTR |
|---|---:|---:|---:|
| Write time (ms) | 50.55 | 46.68 | 65.41 |
| Write throughput (Mobs/s) | 6.511 | 7.052 | 5.032 |
| Read time (ms) | 23.23 | 19.19 | 19.97 |
| Read throughput (Mobs/s) | 14.168 | 17.155 | 16.484 |
| File size (MiB) | 1.662 | 1.244 | 7.571 |
| Bytes per observation | 5.29 | 3.96 | 24.12 |
| Logical bytes / file bytes | 12.84 | 17.15 | 2.82 |
| Write peak RSS (MiB) | 6.62 | 6.53 | 6.21 |
| Read peak RSS (MiB) | 7.18 | 6.64 | 11.84 |
| Capture time (ms) | 50.26 | 46.46 | 64.74 |
| Capture time (ns/tick) | 2094.0 | 1935.7 | 2697.6 |
| File bytes per tick | 72.6 | 54.4 | 330.8 |
| Close time (ms) | 0.12 | 0.11 | 0.63 |
| Write CPU time (ms) | 51.16 | 47.25 | 65.97 |
| Write min / max (ms) | 50.22 / 50.98 | 45.80 / 47.00 | 65.30 / 66.17 |
| search-transaction: probes | 36 | 36 | 36 |
| search-transaction: matches | 15 | 15 | 15 |
| search-transaction: p50 (ms) | 0.146 | 0.110 | 0.580 |
| search-transaction: p95 (ms) | 0.239 | 0.203 | 1.283 |
| search-transaction: peak RSS (MiB) | 7.11 | 6.49 | 11.97 |
| find-transaction: probes | 36 | 36 | 36 |
| find-transaction: matches | 537 | 537 | 537 |
| find-transaction: p50 (ms) | 3.553 | 2.179 | 1.250 |
| find-transaction: p95 (ms) | 3.852 | 2.354 | 1.357 |
| find-transaction: peak RSS (MiB) | 7.36 | 6.74 | 11.94 |

## Mixed signal and transaction results

### mixed

The producer emitted 1,341,285 observations. Its null-sink medians were 11.80 ms in the baseline suite and 11.78 ms in the candidate suite.

| Metric | VTR 3.5 | VTR 4.0 | FST+FTR | VCD+FTR |
|---|---:|---:|---:|---:|
| Write time (ms) | 35.64 | 31.99 | 84.10 | 51.14 |
| Write throughput (Mobs/s) | 37.630 | 41.922 | 15.949 | 26.226 |
| Read time (ms) | 13.23 | 10.99 | 37.02 | 40.52 |
| Read throughput (Mobs/s) | 101.365 | 122.013 | 36.229 | 33.102 |
| File size (MiB) | 1.970 | 1.807 | 4.010 | 31.812 |
| Bytes per observation | 1.54 | 1.41 | 3.13 | 24.87 |
| Logical bytes / file bytes | 11.98 | 13.07 | 5.89 | 0.74 |
| Write peak RSS (MiB) | 15.77 | 14.43 | 41.05 | 6.26 |
| Read peak RSS (MiB) | 7.54 | 7.15 | 9.50 | 6.12 |
| Capture time (ms) | 31.65 | 29.19 | 45.10 | 48.82 |
| Capture time (ns/tick) | 1318.6 | 1216.4 | 1879.2 | 2034.2 |
| File bytes per tick | 86.1 | 78.9 | 175.2 | 1389.9 |
| Close time (ms) | 3.78 | 2.62 | 38.14 | 0.24 |
| Write CPU time (ms) | 36.20 | 32.55 | 83.92 | 50.24 |
| Write min / max (ms) | 35.63 / 35.77 | 31.83 / 32.53 | 83.37 / 91.58 | 47.92 / 59.22 |
| search-signal: probes | 36 | 36 | 36 | 36 |
| search-signal: matches | 294 | 294 | 294 | 294 |
| search-signal: p50 (ms) | 0.080 | 0.042 | 0.208 | 11.441 |
| search-signal: p95 (ms) | 0.220 | 0.108 | 1.750 | 16.076 |
| search-signal: peak RSS (MiB) | 6.79 | 6.36 | 9.92 | 6.68 |
| find-signal: probes | 36 | 36 | 36 | 36 |
| find-signal: matches | 53,496 | 53,496 | 53,496 | 53,496 |
| find-signal: p50 (ms) | 0.092 | 0.053 | 0.204 | 17.245 |
| find-signal: p95 (ms) | 0.234 | 0.158 | 1.613 | 18.079 |
| find-signal: peak RSS (MiB) | 6.74 | 6.32 | 9.92 | 6.65 |
| point: probes | 36 | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 | 36 |
| point: p50 (ms) | 0.085 | 0.048 | 0.036 | 11.341 |
| point: p95 (ms) | 0.211 | 0.107 | 0.134 | 16.322 |
| point: peak RSS (MiB) | 6.77 | 6.38 | 5.22 | 6.73 |
| search-transaction: probes | 36 | 36 | 36 | 36 |
| search-transaction: matches | 24 | 24 | 24 | 24 |
| search-transaction: p50 (ms) | 0.075 | 0.049 | 0.425 | 0.438 |
| search-transaction: p95 (ms) | 0.145 | 0.111 | 1.066 | 1.053 |
| search-transaction: peak RSS (MiB) | 5.96 | 5.92 | 6.18 | 6.17 |
| find-transaction: probes | 36 | 36 | 36 | 36 |
| find-transaction: matches | 543 | 543 | 543 | 543 |
| find-transaction: p50 (ms) | 1.276 | 0.782 | 1.056 | 1.065 |
| find-transaction: p95 (ms) | 1.414 | 0.855 | 1.167 | 1.180 |
| find-transaction: peak RSS (MiB) | 5.96 | 5.87 | 6.16 | 6.13 |

## GPU trace

Each of the 8 compute units has 4 SIMDs with 8 resident wave slots per SIMD and 42,500 instructions per slot at full scale. Each SIMD dispatches its oldest ready wave each clock. Lower-numbered slots are older. Younger waves can issue while an older wave awaits a load result or a free load/store port. Dispatch utilization counts grants across all 32 arbiters from clock zero through the last grant. Arithmetic and branch instructions span five stages. Loads and stores span eight. Zstandard capture, Rust activity index build and selective track loading run in separate processes. The reader retains eight wave slots, twelve located stage tracks and three of four statistics signals. The indexer runs with one worker and a 4 GiB budget. Build RSS is sampled before decoding. Decoded index size counts the retained table allocations.

| Metric | VTR 3.5 | VTR 4.0 |
|---|---:|---:|
| Generator time (ms) | 7480.27 | 5891.38 |
| Generator peak RSS (MiB) | 13.16 | 9.23 |
| Trace size (MiB) | 428.38 | 410.28 |
| Dispatch utilization (%) | 99.17 | 99.17 |
| Index build time (ms) | 1867.10 | 1049.38 |
| Index build peak RSS (MiB) | 472.17 | 454.16 |
| Index size on disk (MiB) | 0.071 | 0.071 |
| Decoded index in memory (MiB) | 9.869 | 7.295 |
| Selected-track load time (ms) | 4152.98 | 2986.47 |
| Selected-track load peak RSS (MiB) | 1990.64 | 1922.23 |

### GPU arithmetic means

Each value averages three full-scale repetitions. Memory peaks come from separate generator, indexer and reader processes. Index allocation and file sizes are shown in bytes to preserve differences below one MiB.

| Metric | VTR 3.5 | VTR 4.0 |
|---|---:|---:|
| Generator time (ms) | 7,495.360 | 5,892.340 |
| Generator peak RSS (MiB) | 13.105 | 9.182 |
| Trace size (bytes) | 449,189,534 | 430,210,621 |
| Dispatch utilization (%) | 99.172 | 99.172 |
| Index build time (ms) | 1,870.420 | 1,048.029 |
| Index build peak RSS (MiB) | 472.142 | 454.138 |
| Index size on disk (bytes) | 74,367 | 74,367 |
| Decoded index in memory (bytes) | 10,348,208 | 7,648,856 |
| Selected-track load time (ms) | 4,157.164 | 3,025.942 |
| Selected-track load peak RSS (MiB) | 1,990.626 | 1,922.186 |

## Rust counter capture and sparse activity indexing

A Rust inline writer declared 256 signals and updated one on each of 2,097,152 ticks, with 32,768 updates per block and default LZ4 compression. The counter advanced by one modulo 65,536. Both readers verified every counter sample in the final trace. The indexing workload used an alternating one-bit clock on the same schedule. Each timed invocation opened the trace, built a fresh sidecar with a 128 MiB budget, and loaded the index. Index times are process wall-clock medians over 30 builds per configuration on logical CPUs 4–11.

| Metric | VTR 3.5 | VTR 4.0 before fixes | VTR 4.0 after fixes |
|---|---:|---:|---:|
| Counter trace size (bytes) | 52,346 | 4,211,868 | 16,860 |
| Clock index, one worker (ms) | 7.34 | 7.41 | 6.98 |
| Clock index, eight workers (ms) | 2.50 | 8.70 | 2.62 |

## Format and profiling

Consecutive clock ticks and regularly sampled counters have direct encodings. Scalar transaction pages store ID and time differences and pack low-range payload fields. The page layout draws on columnar byte splitting and integer delta coding. [Parquet encoding specification](https://parquet.apache.org/docs/file-format/data-pages/encodings/)

CPU sampling during development attributed 23% of a many-generator search to identifying which generators appeared on a page. The reader now stops that scan once it has seen every generator in the block. A separate close-only profile showed about one third of CPU samples in allocator free and consolidation routines. The inline writer caps its list of reusable payload buffers.

Both suites ran on an Intel Core Ultra 7 265K. Reproduce the measurements at the corresponding revision with `python3 benchmarks/build.py` followed by `python3 benchmarks/run.py`. The latter runs three full-scale repetitions by default.

## Interpretation

VTR uses the native C++20 reader and writer in vtr-cpp. FST uses upstream libfst. FTR uses LWTR4SC's standalone upstream writer, bypassing SystemC. VCD uses the included buffered C++ writer and streaming subset reader. FTR reads use the included CBOR/LZ4 subset reader, with stream/time chunk pruning. These read timings compare the named implementations, not inherent format limits. Timed VTR reads and queries explicitly disable whole-section checksum verification; replay validation still checks every decoded observation against the producer. VTR and FST use native signal/time selection; VCD scans from the beginning. FTR and VTR filter attribute values after selecting candidate transactions; no secondary value index is built. The FTR header scan/index is charged on every open. No result asserts asynchronous scaling, four-state/wide-vector performance, recovery, or rich owner/stage/relation navigation in the common-format workloads.
