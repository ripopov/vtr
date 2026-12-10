# VTR synthetic format comparison

Status: **complete; all checks passed**. Elapsed suite time: **82.81 s** (budget 280 s; dependency setup/build excluded).

Host: Linux-7.0.0-48-generic-x86_64-with-glibc2.43. CPU affinity: 0. Repeats: 3. Scale divisor: 1. Format-order seed: 20261018.

VTR at `a7e0a4a` completed the full suite in 84.00 s under the same kernel and benchmark settings. All 255 operation and repetition combinations matched the baseline's replay digests and file sizes. GPU dispatch utilization and index sizes also matched. The new trigger is evaluated by trace consumers. These workloads measure the VTR reader and writer with their existing declarations.

The full suites initially measured 6.25 and 8.99 MiB peak RSS for the core whole-trace signal query. In 24 alternating pairs reading the same trace, median RSS was 6.14 and 6.19 MiB for a trace under `/tmp` and 8.87 MiB for both binaries for a trace in the benchmark results directory. Five alternating full-scale pairs on CPU 0 measured 6.15 and 6.27 MiB peak RSS for that query and 0.110 and 0.106 ms p95 for the mixed signal search. The largest relative timing increase in the paired run was 2.8% for idle capture. No repeatable regression emerged.

All backends share one logical CPU and synchronous producers. Binary formats use LZ4, except the gpu-trace profile, which uses Zstandard level 1. Writes include generation, capture, encoding, compression, metadata/indexing, final drain, and close. Buffered I/O is used; fsync and storage durability are not measured. Common-format reads decode every observation and checksum all values/attributes. Read/query results are checked against an independently replayed producer. Fresh processes isolate peak RSS; OS page cache is warm after writing. Every query opens a fresh reader, including metadata/index preparation and close in its latency.

Mobs/s means millions of signal changes or transactions per second; mixed workloads count both. Times and rates are medians of complete repetitions. RSS is the maximum per operation across repetitions. File size includes metadata and indexes (both files for paired formats). Logical bytes count fixed binary observation fields, not in-memory object sizes; logical/file is a defined normalization, not a claim about compression of identical input bytes. A dash indicates an unavailable measurement in an incomplete run.

Capture is the entire producer loop including synchronous tracer work and any stalls; it is not an asynchronous enqueue-only measurement. Close includes final encoding and flushing. The null producer follows the same generation and lifetime schedule with a counting sink. CPU time includes process startup; wall timings start inside the executable.

Twelve deterministic probes per operation and repetition include hits, guaranteed absent values, different sources, and bounded or whole-trace searches. Signal search returns matching transitions in an inclusive window. Transaction search returns all overlapping transactions for a generator whose address attribute equals the target. The find-signal and find-transaction operations apply the same predicates across the entire trace. Point queries return the value already in effect, including during idle windows. p95 is the nearest-rank percentile over all probes, not a confidence interval. All individual timings, counts, checksums, and build provenance are in raw.json.

## Waveform results

### core

Observations: 6,291,079. Null producer: 48.28 ms (baseline 48.04 ms).

| Metric | VTR at a7e0a4a | VTR with value-change clocks | FST | VCD |
|---|---:|---:|---:|---:|
| Write time (ms) | 104.02 | 103.83 | 616.13 | 164.77 |
| Write throughput (Mobs/s) | 60.481 | 60.587 | 10.211 | 38.181 |
| Read time (ms) | 32.65 | 32.64 | 166.26 | 181.92 |
| Read throughput (Mobs/s) | 192.693 | 192.712 | 37.838 | 34.582 |
| File size (MiB) | 7.631 | 7.631 | 8.941 | 149.324 |
| Bytes per observation | 1.27 | 1.27 | 1.49 | 24.89 |
| Logical bytes / file bytes | 11.96 | 11.96 | 10.21 | 0.61 |
| Write peak RSS (MiB) | 13.92 | 14.14 | 141.06 | 5.43 |
| Read peak RSS (MiB) | 12.40 | 12.52 | 26.32 | 5.31 |
| Capture time (ms) | 102.62 | 102.52 | 532.64 | 164.15 |
| Capture time (ns/tick) | 213.8 | 213.6 | 1109.7 | 342.0 |
| File bytes per tick | 16.7 | 16.7 | 19.5 | 326.2 |
| Close time (ms) | 1.30 | 1.22 | 84.09 | 0.10 |
| Write CPU time (ms) | 104.88 | 104.65 | 617.04 | 165.55 |
| Write min / max (ms) | 100.71 / 104.73 | 103.39 / 104.70 | 615.25 / 645.37 | 163.50 / 165.09 |
| search-signal: probes | 36 | 36 | 36 | 36 |
| search-signal: matches | 291 | 291 | 291 | 291 |
| search-signal: p50 (ms) | 0.026 | 0.027 | 2.411 | 56.435 |
| search-signal: p95 (ms) | 0.084 | 0.090 | 6.268 | 89.581 |
| search-signal: peak RSS (MiB) | 5.52 | 6.52 | 27.01 | 6.69 |
| find-signal: probes | 36 | 36 | 36 | 36 |
| find-signal: matches | 1,068,627 | 1,068,627 | 1,068,627 | 1,068,627 |
| find-signal: p50 (ms) | 0.280 | 0.285 | 2.943 | 94.401 |
| find-signal: p95 (ms) | 2.192 | 2.188 | 8.477 | 98.215 |
| find-signal: peak RSS (MiB) | 6.25 | 8.99 | 27.02 | 6.68 |
| point: probes | 36 | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 | 36 |
| point: p50 (ms) | 0.033 | 0.035 | 0.359 | 55.578 |
| point: p95 (ms) | 0.305 | 0.311 | 1.318 | 88.020 |
| point: peak RSS (MiB) | 5.52 | 6.43 | 8.93 | 6.68 |

### soc

Observations: 20,143,793. Null producer: 139.54 ms (baseline 139.47 ms).

| Metric | VTR at a7e0a4a | VTR with value-change clocks | FST | VCD |
|---|---:|---:|---:|---:|
| Write time (ms) | 300.92 | 307.16 | 822.47 | 510.59 |
| Write throughput (Mobs/s) | 66.942 | 65.580 | 24.492 | 39.452 |
| Read time (ms) | 105.12 | 104.12 | 585.67 | 564.27 |
| Read throughput (Mobs/s) | 191.635 | 193.465 | 34.394 | 35.699 |
| File size (MiB) | 24.278 | 24.278 | 52.345 | 485.555 |
| Bytes per observation | 1.26 | 1.26 | 2.72 | 25.28 |
| Logical bytes / file bytes | 12.04 | 12.04 | 5.58 | 0.60 |
| Write peak RSS (MiB) | 13.86 | 13.92 | 145.56 | 5.72 |
| Read peak RSS (MiB) | 29.64 | 29.76 | 22.68 | 5.33 |
| Capture time (ms) | 298.61 | 304.61 | 798.10 | 509.52 |
| Capture time (ns/tick) | 12441.9 | 12691.9 | 33254.0 | 21230.0 |
| File bytes per tick | 1060.7 | 1060.7 | 2287.0 | 21214.2 |
| Close time (ms) | 1.35 | 1.52 | 23.48 | 0.34 |
| Write CPU time (ms) | 301.60 | 308.11 | 823.09 | 507.90 |
| Write min / max (ms) | 299.44 / 302.95 | 304.47 / 307.37 | 820.01 / 822.91 | 507.31 / 541.53 |
| search-signal: probes | 36 | 36 | 36 | 36 |
| search-signal: matches | 297 | 297 | 297 | 297 |
| search-signal: p50 (ms) | 0.252 | 0.250 | 0.419 | 180.614 |
| search-signal: p95 (ms) | 0.384 | 0.382 | 6.495 | 256.800 |
| search-signal: peak RSS (MiB) | 6.34 | 6.53 | 22.73 | 6.70 |
| find-signal: probes | 36 | 36 | 36 | 36 |
| find-signal: matches | 53,517 | 53,517 | 53,517 | 53,517 |
| find-signal: p50 (ms) | 0.359 | 0.338 | 7.031 | 274.428 |
| find-signal: p95 (ms) | 0.486 | 0.465 | 7.379 | 282.352 |
| find-signal: peak RSS (MiB) | 8.73 | 8.85 | 22.44 | 6.67 |
| point: probes | 36 | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 | 36 |
| point: p50 (ms) | 0.251 | 0.248 | 0.195 | 178.340 |
| point: p95 (ms) | 0.346 | 0.343 | 0.300 | 252.811 |
| point: peak RSS (MiB) | 6.46 | 6.69 | 5.16 | 6.64 |

### idle

Observations: 2,547,072. Null producer: 17.85 ms (baseline 17.97 ms).

| Metric | VTR at a7e0a4a | VTR with value-change clocks | FST | VCD |
|---|---:|---:|---:|---:|
| Write time (ms) | 44.29 | 46.47 | 113.72 | 65.85 |
| Write throughput (Mobs/s) | 57.514 | 54.813 | 22.398 | 38.682 |
| Read time (ms) | 15.66 | 15.76 | 73.25 | 71.71 |
| Read throughput (Mobs/s) | 162.614 | 161.655 | 34.773 | 35.521 |
| File size (MiB) | 1.596 | 1.596 | 4.165 | 61.551 |
| Bytes per observation | 0.66 | 0.66 | 1.71 | 25.34 |
| Logical bytes / file bytes | 23.16 | 23.16 | 8.88 | 0.60 |
| Write peak RSS (MiB) | 14.56 | 14.74 | 77.55 | 5.72 |
| Read peak RSS (MiB) | 7.13 | 7.14 | 14.80 | 5.29 |
| Capture time (ms) | 41.31 | 43.31 | 58.49 | 65.02 |
| Capture time (ns/tick) | 860.6 | 902.3 | 1218.4 | 1354.6 |
| File bytes per tick | 34.9 | 34.9 | 91.0 | 1344.6 |
| Close time (ms) | 2.08 | 2.27 | 54.67 | 0.18 |
| Write CPU time (ms) | 45.15 | 47.40 | 114.46 | 66.38 |
| Write min / max (ms) | 44.11 / 44.61 | 46.44 / 46.72 | 113.52 / 114.63 | 65.64 / 65.99 |
| search-signal: probes | 36 | 36 | 36 | 36 |
| search-signal: matches | 3 | 3 | 3 | 3 |
| search-signal: p50 (ms) | 0.241 | 0.238 | 0.328 | 13.419 |
| search-signal: p95 (ms) | 0.338 | 0.345 | 3.977 | 32.728 |
| search-signal: peak RSS (MiB) | 5.76 | 5.93 | 15.13 | 6.68 |
| find-signal: probes | 36 | 36 | 36 | 36 |
| find-signal: matches | 6,744 | 6,744 | 6,744 | 6,744 |
| find-signal: p50 (ms) | 0.250 | 0.254 | 0.335 | 34.827 |
| find-signal: p95 (ms) | 0.342 | 0.369 | 3.980 | 35.836 |
| find-signal: peak RSS (MiB) | 5.91 | 6.03 | 15.10 | 6.68 |
| point: probes | 36 | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 | 36 |
| point: p50 (ms) | 0.239 | 0.240 | 0.095 | 13.439 |
| point: p95 (ms) | 0.341 | 0.333 | 0.293 | 32.896 |
| point: peak RSS (MiB) | 5.73 | 5.83 | 5.52 | 6.67 |

## Transaction results

### requests

Observations: 205,728. Null producer: 7.30 ms (baseline 7.22 ms).

| Metric | VTR at a7e0a4a | VTR with value-change clocks | FTR |
|---|---:|---:|---:|
| Write time (ms) | 25.62 | 25.84 | 37.71 |
| Write throughput (Mobs/s) | 8.031 | 7.961 | 5.455 |
| Read time (ms) | 12.06 | 11.95 | 11.37 |
| Read throughput (Mobs/s) | 17.052 | 17.217 | 18.101 |
| File size (MiB) | 0.684 | 0.684 | 4.424 |
| Bytes per observation | 3.48 | 3.48 | 22.55 |
| Logical bytes / file bytes | 19.52 | 19.52 | 3.02 |
| Write peak RSS (MiB) | 6.27 | 6.30 | 4.96 |
| Read peak RSS (MiB) | 5.98 | 6.02 | 8.82 |
| Capture time (ms) | 25.41 | 25.62 | 37.51 |
| Capture time (ns/tick) | 211.8 | 213.5 | 312.5 |
| File bytes per tick | 6.0 | 6.0 | 38.7 |
| Close time (ms) | 0.09 | 0.10 | 0.16 |
| Write CPU time (ms) | 26.46 | 26.73 | 38.51 |
| Write min / max (ms) | 25.48 / 25.65 | 25.75 / 25.99 | 36.89 / 38.03 |
| search-transaction: probes | 36 | 36 | 36 |
| search-transaction: matches | 27 | 27 | 27 |
| search-transaction: p50 (ms) | 0.049 | 0.049 | 3.340 |
| search-transaction: p95 (ms) | 0.124 | 0.125 | 4.194 |
| search-transaction: peak RSS (MiB) | 6.04 | 5.97 | 8.82 |
| find-transaction: probes | 36 | 36 | 36 |
| find-transaction: matches | 2,715 | 2,715 | 2,715 |
| find-transaction: p50 (ms) | 2.245 | 2.252 | 4.800 |
| find-transaction: p95 (ms) | 2.366 | 2.340 | 5.011 |
| find-transaction: peak RSS (MiB) | 6.00 | 6.11 | 8.74 |

### many-generators

Observations: 329,168. Null producer: 13.93 ms (baseline 14.26 ms).

| Metric | VTR at a7e0a4a | VTR with value-change clocks | FTR |
|---|---:|---:|---:|
| Write time (ms) | 47.71 | 47.55 | 66.73 |
| Write throughput (Mobs/s) | 6.900 | 6.923 | 4.933 |
| Read time (ms) | 19.45 | 19.74 | 20.54 |
| Read throughput (Mobs/s) | 16.924 | 16.673 | 16.029 |
| File size (MiB) | 1.244 | 1.244 | 7.571 |
| Bytes per observation | 3.96 | 3.96 | 24.12 |
| Logical bytes / file bytes | 17.15 | 17.15 | 2.82 |
| Write peak RSS (MiB) | 6.48 | 6.58 | 6.09 |
| Read peak RSS (MiB) | 6.50 | 6.63 | 11.99 |
| Capture time (ms) | 47.48 | 47.28 | 66.00 |
| Capture time (ns/tick) | 1978.4 | 1970.2 | 2749.9 |
| File bytes per tick | 54.4 | 54.4 | 330.8 |
| Close time (ms) | 0.12 | 0.13 | 0.68 |
| Write CPU time (ms) | 48.38 | 48.35 | 67.53 |
| Write min / max (ms) | 47.33 / 47.89 | 47.08 / 47.71 | 66.55 / 67.04 |
| search-transaction: probes | 36 | 36 | 36 |
| search-transaction: matches | 15 | 15 | 15 |
| search-transaction: p50 (ms) | 0.108 | 0.110 | 0.602 |
| search-transaction: p95 (ms) | 0.214 | 0.210 | 1.354 |
| search-transaction: peak RSS (MiB) | 6.58 | 6.67 | 12.00 |
| find-transaction: probes | 36 | 36 | 36 |
| find-transaction: matches | 537 | 537 | 537 |
| find-transaction: p50 (ms) | 2.058 | 2.099 | 1.299 |
| find-transaction: p95 (ms) | 2.267 | 2.314 | 1.350 |
| find-transaction: peak RSS (MiB) | 6.65 | 6.84 | 11.94 |

## Mixed signal and transaction results

### mixed

Observations: 1,341,285. Null producer: 11.99 ms (baseline 12.02 ms).

| Metric | VTR at a7e0a4a | VTR with value-change clocks | FST+FTR | VCD+FTR |
|---|---:|---:|---:|---:|
| Write time (ms) | 32.62 | 33.20 | 84.26 | 49.32 |
| Write throughput (Mobs/s) | 41.121 | 40.402 | 15.919 | 27.198 |
| Read time (ms) | 11.32 | 11.32 | 37.85 | 40.88 |
| Read throughput (Mobs/s) | 118.525 | 118.485 | 35.436 | 32.812 |
| File size (MiB) | 1.807 | 1.807 | 4.010 | 31.812 |
| Bytes per observation | 1.41 | 1.41 | 3.13 | 24.87 |
| Logical bytes / file bytes | 13.07 | 13.07 | 5.89 | 0.74 |
| Write peak RSS (MiB) | 14.29 | 14.49 | 41.13 | 6.20 |
| Read peak RSS (MiB) | 6.88 | 7.15 | 9.43 | 6.12 |
| Capture time (ms) | 29.80 | 30.17 | 45.37 | 48.56 |
| Capture time (ns/tick) | 1241.6 | 1257.1 | 1890.2 | 2023.5 |
| File bytes per tick | 78.9 | 78.9 | 175.2 | 1389.9 |
| Close time (ms) | 2.65 | 2.86 | 38.75 | 0.26 |
| Write CPU time (ms) | 33.25 | 34.03 | 84.94 | 50.04 |
| Write min / max (ms) | 32.52 / 33.13 | 32.94 / 33.38 | 84.00 / 84.83 | 49.25 / 49.70 |
| search-signal: probes | 36 | 36 | 36 | 36 |
| search-signal: matches | 294 | 294 | 294 | 294 |
| search-signal: p50 (ms) | 0.042 | 0.043 | 0.219 | 11.833 |
| search-signal: p95 (ms) | 0.104 | 0.120 | 1.908 | 16.680 |
| search-signal: peak RSS (MiB) | 5.88 | 6.23 | 9.88 | 6.70 |
| find-signal: probes | 36 | 36 | 36 | 36 |
| find-signal: matches | 53,496 | 53,496 | 53,496 | 53,496 |
| find-signal: p50 (ms) | 0.052 | 0.054 | 0.207 | 17.710 |
| find-signal: p95 (ms) | 0.155 | 0.158 | 1.655 | 18.300 |
| find-signal: peak RSS (MiB) | 5.91 | 6.23 | 9.89 | 6.59 |
| point: probes | 36 | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 | 36 |
| point: p50 (ms) | 0.045 | 0.048 | 0.037 | 11.717 |
| point: p95 (ms) | 0.109 | 0.112 | 0.135 | 16.556 |
| point: peak RSS (MiB) | 5.86 | 6.27 | 5.30 | 6.68 |
| search-transaction: probes | 36 | 36 | 36 | 36 |
| search-transaction: matches | 24 | 24 | 24 | 24 |
| search-transaction: p50 (ms) | 0.048 | 0.050 | 0.435 | 0.430 |
| search-transaction: p95 (ms) | 0.109 | 0.113 | 1.066 | 1.106 |
| search-transaction: peak RSS (MiB) | 5.80 | 5.89 | 6.18 | 6.09 |
| find-transaction: probes | 36 | 36 | 36 | 36 |
| find-transaction: matches | 543 | 543 | 543 | 543 |
| find-transaction: p50 (ms) | 0.760 | 0.768 | 1.067 | 1.075 |
| find-transaction: p95 (ms) | 0.827 | 0.845 | 1.144 | 1.139 |
| find-transaction: peak RSS (MiB) | 5.90 | 5.93 | 6.14 | 6.16 |

## GPU trace

Each of the 8 compute units has 4 SIMDs with 8 resident wave slots per SIMD and 42,500 instructions per slot at full scale. Each SIMD dispatches its oldest ready wave each clock. Lower-numbered slots are older. Younger waves can issue while an older wave awaits a load result or a free load/store port. Dispatch utilization counts grants across all 32 arbiters from clock zero through the last grant. Arithmetic and branch instructions span five stages. Loads and stores span eight. Zstandard capture, Rust activity index build and selective track loading run in separate processes. The reader retains eight wave slots, twelve located stage tracks and three of four statistics signals. The indexer runs with one worker and a 4 GiB budget. Build RSS is sampled before decoding. Decoded index size counts the retained table allocations.

| Metric | VTR at a7e0a4a | VTR with value-change clocks |
|---|---:|---:|
| Generator time (ms) | 6013.40 | 6087.76 |
| Generator peak RSS (MiB) | 9.16 | 9.37 |
| Trace size (MiB) | 410.28 | 410.28 |
| Dispatch utilization (%) | 99.17 | 99.17 |
| Index build time (ms) | 1060.32 | 1056.80 |
| Index build peak RSS (MiB) | 454.08 | 454.09 |
| Index size on disk (MiB) | 0.071 | 0.071 |
| Decoded index in memory (MiB) | 7.295 | 7.295 |
| Selected-track load time (ms) | 2979.38 | 3054.78 |
| Selected-track load peak RSS (MiB) | 1922.08 | 1922.09 |

### GPU arithmetic means

Each value averages three full-scale repetitions. Memory peaks come from separate generator, indexer and reader processes. Index allocation and file sizes are shown in bytes.

| Metric | VTR at a7e0a4a | VTR with value-change clocks |
|---|---:|---:|
| Generator time (ms) | 6,012.876 | 6,115.318 |
| Generator peak RSS (MiB) | 9.033 | 9.329 |
| Trace size (bytes) | 430,210,621 | 430,210,621 |
| Dispatch utilization (%) | 99.172 | 99.172 |
| Index build time (ms) | 1,061.755 | 1,059.625 |
| Index build peak RSS (MiB) | 454.034 | 454.086 |
| Index size on disk (bytes) | 74,367 | 74,367 |
| Decoded index in memory (bytes) | 7,648,856 | 7,648,856 |
| Selected-track load time (ms) | 2,987.408 | 3,046.821 |
| Selected-track load peak RSS (MiB) | 1,922.066 | 1,922.043 |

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
