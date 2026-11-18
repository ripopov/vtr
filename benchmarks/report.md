# VTR synthetic format comparison

Status: **complete; all checks passed**. Elapsed suite time: **94.06 s** (budget 280 s; dependency setup/build excluded).

Host: Linux-7.0.0-43-generic-x86_64-with-glibc2.43. CPU affinity: 0. Repeats: 3. Scale divisor: 1. Format-order seed: 20261018.

All backends share one logical CPU and synchronous producers. Binary formats use LZ4, except the gpu-trace profile, which uses Zstandard level 1. Writes include generation, capture, encoding, compression, metadata/indexing, final drain, and close. Buffered I/O is used; fsync and storage durability are not measured. Common-format reads decode every observation and checksum all values/attributes. Read/query results are checked against an independently replayed producer. Fresh processes isolate peak RSS; OS page cache is warm after writing. Every query opens a fresh reader, including metadata/index preparation and close in its latency.

Mobs/s means millions of signal changes or transactions per second; mixed workloads count both. Times and rates are medians of complete repetitions. RSS is the maximum per operation across repetitions. File size includes metadata and indexes (both files for paired formats). Logical bytes count fixed binary observation fields, not in-memory object sizes; logical/file is a defined normalization, not a claim about compression of identical input bytes. A dash indicates an unavailable measurement in an incomplete run.

Capture is the entire producer loop including synchronous tracer work and any stalls; it is not an asynchronous enqueue-only measurement. Close includes final encoding and flushing. The null producer follows the same generation and lifetime schedule with a counting sink. CPU time includes process startup; wall timings start inside the executable.

Twelve deterministic probes per operation and repetition include hits, guaranteed absent values, different sources, and bounded or whole-trace searches. Signal search returns matching transitions in an inclusive window. Transaction search returns all overlapping transactions for a generator whose address attribute equals the target. The find-signal and find-transaction operations apply the same predicates across the entire trace. Point queries return the value already in effect, including during idle windows. p95 is the nearest-rank percentile over all probes, not a confidence interval. All individual timings, counts, checksums, and build provenance are in raw.json.

## Waveform results

### core

Observations: 6,291,079. Null producer: 48.33 ms.

| Metric | VTR | FST | VCD |
|---|---:|---:|---:|
| Write time (ms) | 111.41 | 582.36 | 177.77 |
| Write throughput (Mobs/s) | 56.468 | 10.803 | 35.389 |
| Read time (ms) | 38.87 | 164.85 | 176.86 |
| Read throughput (Mobs/s) | 161.834 | 38.163 | 35.572 |
| File size (MiB) | 7.695 | 8.941 | 149.324 |
| Bytes per observation | 1.28 | 1.49 | 24.89 |
| Logical bytes / file bytes | 11.86 | 10.21 | 0.61 |
| Write peak RSS (MiB) | 19.00 | 140.90 | 5.59 |
| Read peak RSS (MiB) | 14.20 | 26.35 | 5.38 |
| Capture time (ms) | 109.70 | 509.98 | 177.23 |
| Capture time (ns/tick) | 228.5 | 1062.5 | 369.2 |
| File bytes per tick | 16.8 | 19.5 | 326.2 |
| Close time (ms) | 1.56 | 73.05 | 0.13 |
| Write CPU time (ms) | 112.11 | 582.98 | 178.31 |
| Write min / max (ms) | 110.38 / 119.88 | 575.07 / 692.37 | 163.55 / 184.21 |
| search-signal: probes | 36 | 36 | 36 |
| search-signal: matches | 291 | 291 | 291 |
| search-signal: p50 (ms) | 0.114 | 2.370 | 54.961 |
| search-signal: p95 (ms) | 0.382 | 6.144 | 87.996 |
| search-signal: peak RSS (MiB) | 7.80 | 27.06 | 6.68 |
| find-signal: probes | 36 | 36 | 36 |
| find-signal: matches | 1,068,627 | 1,068,627 | 1,068,627 |
| find-signal: p50 (ms) | 0.632 | 2.856 | 90.831 |
| find-signal: p95 (ms) | 2.774 | 8.289 | 95.177 |
| find-signal: peak RSS (MiB) | 10.24 | 26.98 | 6.69 |
| point: probes | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 |
| point: p50 (ms) | 0.120 | 0.380 | 54.866 |
| point: p95 (ms) | 0.436 | 1.283 | 87.143 |
| point: peak RSS (MiB) | 7.76 | 8.97 | 6.70 |

### soc

Observations: 20,143,793. Null producer: 137.34 ms.

| Metric | VTR | FST | VCD |
|---|---:|---:|---:|
| Write time (ms) | 395.48 | 802.44 | 588.39 |
| Write throughput (Mobs/s) | 50.935 | 25.103 | 34.235 |
| Read time (ms) | 118.10 | 575.17 | 537.95 |
| Read throughput (Mobs/s) | 170.565 | 35.022 | 37.445 |
| File size (MiB) | 24.579 | 52.345 | 485.555 |
| Bytes per observation | 1.28 | 2.72 | 25.28 |
| Logical bytes / file bytes | 11.89 | 5.58 | 0.60 |
| Write peak RSS (MiB) | 16.34 | 145.60 | 5.59 |
| Read peak RSS (MiB) | 30.72 | 22.68 | 5.34 |
| Capture time (ms) | 388.40 | 778.54 | 587.57 |
| Capture time (ns/tick) | 16183.5 | 32439.2 | 24481.9 |
| File bytes per tick | 1073.9 | 2287.0 | 21214.2 |
| Close time (ms) | 5.88 | 23.24 | 0.18 |
| Write CPU time (ms) | 396.23 | 803.09 | 588.87 |
| Write min / max (ms) | 390.26 / 395.71 | 801.14 / 810.29 | 510.57 / 627.91 |
| search-signal: probes | 36 | 36 | 36 |
| search-signal: matches | 297 | 297 | 297 |
| search-signal: p50 (ms) | 0.420 | 0.393 | 178.491 |
| search-signal: p95 (ms) | 0.636 | 6.031 | 250.972 |
| search-signal: peak RSS (MiB) | 7.07 | 22.76 | 6.70 |
| find-signal: probes | 36 | 36 | 36 |
| find-signal: matches | 53,517 | 53,517 | 53,517 |
| find-signal: p50 (ms) | 0.569 | 6.763 | 270.584 |
| find-signal: p95 (ms) | 0.743 | 6.976 | 274.104 |
| find-signal: peak RSS (MiB) | 9.45 | 22.42 | 6.63 |
| point: probes | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 |
| point: p50 (ms) | 0.415 | 0.196 | 176.585 |
| point: p95 (ms) | 0.588 | 0.281 | 250.915 |
| point: peak RSS (MiB) | 7.10 | 5.12 | 6.72 |

### idle

Observations: 2,547,072. Null producer: 17.53 ms.

| Metric | VTR | FST | VCD |
|---|---:|---:|---:|
| Write time (ms) | 56.12 | 111.15 | 64.82 |
| Write throughput (Mobs/s) | 45.383 | 22.916 | 39.293 |
| Read time (ms) | 16.89 | 72.60 | 69.40 |
| Read throughput (Mobs/s) | 150.775 | 35.083 | 36.699 |
| File size (MiB) | 1.732 | 4.165 | 61.551 |
| Bytes per observation | 0.71 | 1.71 | 25.34 |
| Logical bytes / file bytes | 21.34 | 8.88 | 0.60 |
| Write peak RSS (MiB) | 15.40 | 77.54 | 5.77 |
| Read peak RSS (MiB) | 7.75 | 14.75 | 5.34 |
| Capture time (ms) | 47.83 | 57.01 | 64.01 |
| Capture time (ns/tick) | 996.4 | 1187.6 | 1333.5 |
| File bytes per tick | 37.8 | 91.0 | 1344.6 |
| Close time (ms) | 7.20 | 53.58 | 0.16 |
| Write CPU time (ms) | 56.68 | 111.80 | 65.40 |
| Write min / max (ms) | 55.49 / 56.36 | 109.56 / 117.19 | 63.60 / 70.79 |
| search-signal: probes | 36 | 36 | 36 |
| search-signal: matches | 3 | 3 | 3 |
| search-signal: p50 (ms) | 0.398 | 0.322 | 13.305 |
| search-signal: p95 (ms) | 0.603 | 3.778 | 33.245 |
| search-signal: peak RSS (MiB) | 6.74 | 15.12 | 6.69 |
| find-signal: probes | 36 | 36 | 36 |
| find-signal: matches | 6,744 | 6,744 | 6,744 |
| find-signal: p50 (ms) | 0.409 | 0.328 | 34.344 |
| find-signal: p95 (ms) | 0.649 | 3.416 | 35.332 |
| find-signal: peak RSS (MiB) | 6.82 | 15.21 | 6.69 |
| point: probes | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 |
| point: p50 (ms) | 0.396 | 0.095 | 12.947 |
| point: p95 (ms) | 0.590 | 0.281 | 32.532 |
| point: peak RSS (MiB) | 6.86 | 5.52 | 6.70 |

## Transaction results

### requests

Observations: 205,728. Null producer: 7.25 ms.

| Metric | VTR | FTR |
|---|---:|---:|
| Write time (ms) | 28.38 | 37.22 |
| Write throughput (Mobs/s) | 7.249 | 5.527 |
| Read time (ms) | 14.71 | 11.06 |
| Read throughput (Mobs/s) | 13.984 | 18.608 |
| File size (MiB) | 1.046 | 4.424 |
| Bytes per observation | 5.33 | 22.55 |
| Logical bytes / file bytes | 12.75 | 3.02 |
| Write peak RSS (MiB) | 6.44 | 4.95 |
| Read peak RSS (MiB) | 6.31 | 8.80 |
| Capture time (ms) | 28.06 | 37.02 |
| Capture time (ns/tick) | 233.8 | 308.5 |
| File bytes per tick | 9.1 | 38.7 |
| Close time (ms) | 0.13 | 0.15 |
| Write CPU time (ms) | 29.25 | 37.92 |
| Write min / max (ms) | 28.25 / 28.62 | 36.84 / 37.88 |
| search-transaction: probes | 36 | 36 |
| search-transaction: matches | 27 | 27 |
| search-transaction: p50 (ms) | 0.069 | 3.282 |
| search-transaction: p95 (ms) | 0.140 | 4.189 |
| search-transaction: peak RSS (MiB) | 6.31 | 8.77 |
| find-transaction: probes | 36 | 36 |
| find-transaction: matches | 2,715 | 2,715 |
| find-transaction: p50 (ms) | 3.426 | 4.741 |
| find-transaction: p95 (ms) | 3.531 | 4.935 |
| find-transaction: peak RSS (MiB) | 6.36 | 8.80 |

### many-generators

Observations: 329,168. Null producer: 13.84 ms.

| Metric | VTR | FTR |
|---|---:|---:|
| Write time (ms) | 51.41 | 65.94 |
| Write throughput (Mobs/s) | 6.403 | 4.992 |
| Read time (ms) | 23.59 | 20.33 |
| Read throughput (Mobs/s) | 13.954 | 16.195 |
| File size (MiB) | 1.662 | 7.571 |
| Bytes per observation | 5.29 | 24.12 |
| Logical bytes / file bytes | 12.84 | 2.82 |
| Write peak RSS (MiB) | 6.60 | 6.16 |
| Read peak RSS (MiB) | 7.05 | 11.82 |
| Capture time (ms) | 51.09 | 65.22 |
| Capture time (ns/tick) | 2128.6 | 2717.6 |
| File bytes per tick | 72.6 | 330.8 |
| Close time (ms) | 0.13 | 0.65 |
| Write CPU time (ms) | 52.01 | 66.52 |
| Write min / max (ms) | 51.36 / 51.53 | 65.79 / 66.15 |
| search-transaction: probes | 36 | 36 |
| search-transaction: matches | 15 | 15 |
| search-transaction: p50 (ms) | 0.147 | 0.657 |
| search-transaction: p95 (ms) | 0.244 | 1.357 |
| search-transaction: peak RSS (MiB) | 7.05 | 11.94 |
| find-transaction: probes | 36 | 36 |
| find-transaction: matches | 537 | 537 |
| find-transaction: p50 (ms) | 3.544 | 1.277 |
| find-transaction: p95 (ms) | 3.834 | 1.609 |
| find-transaction: peak RSS (MiB) | 7.36 | 11.95 |

## Mixed signal and transaction results

### mixed

Observations: 1,341,285. Null producer: 11.84 ms.

| Metric | VTR | FST+FTR | VCD+FTR |
|---|---:|---:|---:|
| Write time (ms) | 36.53 | 83.50 | 48.58 |
| Write throughput (Mobs/s) | 36.721 | 16.063 | 27.607 |
| Read time (ms) | 13.59 | 37.28 | 39.84 |
| Read throughput (Mobs/s) | 98.697 | 35.980 | 33.670 |
| File size (MiB) | 1.970 | 4.010 | 31.812 |
| Bytes per observation | 1.54 | 3.13 | 24.87 |
| Logical bytes / file bytes | 11.98 | 5.89 | 0.74 |
| Write peak RSS (MiB) | 15.77 | 41.09 | 6.20 |
| Read peak RSS (MiB) | 7.43 | 9.42 | 6.12 |
| Capture time (ms) | 32.43 | 43.94 | 47.84 |
| Capture time (ns/tick) | 1351.3 | 1830.8 | 1993.3 |
| File bytes per tick | 86.1 | 175.2 | 1389.9 |
| Close time (ms) | 3.85 | 38.90 | 0.25 |
| Write CPU time (ms) | 37.21 | 84.14 | 49.15 |
| Write min / max (ms) | 36.52 / 37.21 | 80.54 / 83.58 | 47.98 / 49.00 |
| search-signal: probes | 36 | 36 | 36 |
| search-signal: matches | 294 | 294 | 294 |
| search-signal: p50 (ms) | 0.083 | 0.208 | 11.412 |
| search-signal: p95 (ms) | 0.218 | 1.752 | 16.015 |
| search-signal: peak RSS (MiB) | 6.75 | 9.90 | 6.68 |
| find-signal: probes | 36 | 36 | 36 |
| find-signal: matches | 53,496 | 53,496 | 53,496 |
| find-signal: p50 (ms) | 0.097 | 0.205 | 17.366 |
| find-signal: p95 (ms) | 0.238 | 1.601 | 18.230 |
| find-signal: peak RSS (MiB) | 6.73 | 9.88 | 6.72 |
| point: probes | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 |
| point: p50 (ms) | 0.083 | 0.035 | 11.401 |
| point: p95 (ms) | 0.212 | 0.133 | 15.956 |
| point: peak RSS (MiB) | 6.68 | 5.25 | 6.64 |
| search-transaction: probes | 36 | 36 | 36 |
| search-transaction: matches | 24 | 24 | 24 |
| search-transaction: p50 (ms) | 0.073 | 0.419 | 0.432 |
| search-transaction: p95 (ms) | 0.141 | 1.073 | 1.083 |
| search-transaction: peak RSS (MiB) | 5.95 | 6.17 | 6.11 |
| find-transaction: probes | 36 | 36 | 36 |
| find-transaction: matches | 543 | 543 | 543 |
| find-transaction: p50 (ms) | 1.301 | 1.050 | 1.063 |
| find-transaction: p95 (ms) | 1.460 | 1.109 | 1.126 |
| find-transaction: peak RSS (MiB) | 5.88 | 6.18 | 6.09 |

## GPU trace

Each of the 8 compute units has 4 SIMDs with 8 resident wave slots per SIMD and 42,500 instructions per slot at full scale. Each SIMD dispatches its oldest ready wave each clock. Lower-numbered slots are older. Younger waves can issue while an older wave awaits a load result or a free load/store port. Dispatch utilization counts grants across all 32 arbiters from clock zero through the last grant. Arithmetic and branch instructions span five stages. Loads and stores span eight. Zstandard capture, Rust activity index build and selective track loading run in separate processes. The reader retains eight wave slots, twelve located stage tracks and three of four statistics signals. The indexer runs with one worker and a 4 GiB budget. Build RSS is sampled before decoding. Decoded index size counts the retained table allocations.

| Metric | VTR |
|---|---:|
| Generator time (ms) | 7924.83 |
| Generator peak RSS (MiB) | 13.14 |
| Trace size (MiB) | 428.38 |
| Dispatch utilization (%) | 99.17 |
| Index build time (ms) | 1896.53 |
| Index build peak RSS (MiB) | 472.12 |
| Index size on disk (MiB) | 0.071 |
| Decoded index in memory (MiB) | 9.869 |
| Selected-track load time (ms) | 4161.89 |
| Selected-track load peak RSS (MiB) | 1990.63 |

## Interpretation

VTR uses the native C++20 reader and writer in vtr-cpp. FST uses upstream libfst. FTR uses LWTR4SC's standalone upstream writer, bypassing SystemC. VCD uses the included buffered C++ writer and streaming subset reader. FTR reads use the included CBOR/LZ4 subset reader, with stream/time chunk pruning. These read timings compare the named implementations, not inherent format limits. Timed VTR reads and queries explicitly disable whole-section checksum verification; replay validation still checks every decoded observation against the producer. VTR and FST use native signal/time selection; VCD scans from the beginning. FTR and VTR filter attribute values after selecting candidate transactions; no secondary value index is built. The FTR header scan/index is charged on every open. No result asserts asynchronous scaling, four-state/wide-vector performance, recovery, or rich owner/stage/relation navigation in the common-format workloads.
