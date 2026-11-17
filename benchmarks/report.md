# VTR synthetic format comparison

Status: **complete; all checks passed**. Elapsed suite time: **80.15 s** (budget 280 s; dependency setup/build excluded).

Host: Linux-7.0.0-43-generic-x86_64-with-glibc2.43. CPU affinity: 0. Repeats: 3. Scale divisor: 1. Format-order seed: 20261018.

All backends share one logical CPU and synchronous producers. Binary formats use LZ4, except the gpu-instructions-zstd profile, which uses Zstandard level 1. Writes include generation, capture, encoding, compression, metadata/indexing, final drain, and close. Buffered I/O is used; fsync and storage durability are not measured. Reads decode every observation and checksum all values/attributes. Read/query results are checked against an independently replayed producer. Fresh processes isolate peak RSS; OS page cache is warm after writing. Every query opens a fresh reader, including metadata/index preparation and close in its latency.

Mobs/s means millions of signal changes or transactions per second; mixed workloads count both. Times and rates are medians of complete repetitions. RSS is the maximum per operation across repetitions. File size includes metadata and indexes (both files for paired formats). Logical bytes count fixed binary observation fields, not in-memory object sizes; logical/file is a defined normalization, not a claim about compression of identical input bytes. A dash indicates an unavailable measurement in an incomplete run.

Capture is the entire producer loop including synchronous tracer work and any stalls; it is not an asynchronous enqueue-only measurement. Close includes final encoding and flushing. The null producer follows the same generation and lifetime schedule with a counting sink. CPU time includes process startup; wall timings start inside the executable.

Twelve deterministic probes per operation and repetition include hits, guaranteed absent values, different sources, and bounded or whole-trace searches. Signal search returns matching transitions in an inclusive window. Transaction search returns all overlapping transactions for a generator whose address attribute equals the target. The find-signal and find-transaction operations apply the same predicates across the entire trace. Point queries return the value already in effect, including during idle windows. p95 is the nearest-rank percentile over all probes, not a confidence interval. All individual timings, counts, checksums, and build provenance are in raw.json.

## Waveform results

### core

Observations: 6,291,079. Null producer: 47.07 ms.

| Metric | VTR | FST | VCD |
|---|---:|---:|---:|
| Write time (ms) | 106.83 | 580.49 | 156.22 |
| Write throughput (Mobs/s) | 58.887 | 10.838 | 40.270 |
| Read time (ms) | 38.04 | 163.21 | 172.60 |
| Read throughput (Mobs/s) | 165.365 | 38.545 | 36.448 |
| File size (MiB) | 7.695 | 8.941 | 149.324 |
| Bytes per observation | 1.28 | 1.49 | 24.89 |
| Logical bytes / file bytes | 11.86 | 10.21 | 0.61 |
| Write peak RSS (MiB) | 19.12 | 141.16 | 5.66 |
| Read peak RSS (MiB) | 14.27 | 26.48 | 5.44 |
| Capture time (ms) | 105.49 | 507.89 | 155.74 |
| Capture time (ns/tick) | 219.8 | 1058.1 | 324.5 |
| File bytes per tick | 16.8 | 19.5 | 326.2 |
| Close time (ms) | 1.24 | 73.60 | 0.10 |
| Write CPU time (ms) | 107.57 | 581.25 | 156.76 |
| Write min / max (ms) | 105.67 / 108.22 | 578.58 / 593.51 | 155.08 / 157.08 |
| search-signal: probes | 36 | 36 | 36 |
| search-signal: matches | 291 | 291 | 291 |
| search-signal: p50 (ms) | 0.112 | 2.333 | 54.077 |
| search-signal: p95 (ms) | 0.364 | 5.936 | 86.502 |
| search-signal: peak RSS (MiB) | 7.82 | 27.12 | 6.74 |
| find-signal: probes | 36 | 36 | 36 |
| find-signal: matches | 1,068,627 | 1,068,627 | 1,068,627 |
| find-signal: p50 (ms) | 0.622 | 2.678 | 88.922 |
| find-signal: p95 (ms) | 2.603 | 8.008 | 93.223 |
| find-signal: peak RSS (MiB) | 10.40 | 27.12 | 6.71 |
| point: probes | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 |
| point: p50 (ms) | 0.120 | 0.350 | 54.249 |
| point: p95 (ms) | 0.416 | 1.141 | 85.721 |
| point: peak RSS (MiB) | 7.89 | 9.10 | 6.72 |

### soc

Observations: 20,143,793. Null producer: 135.98 ms.

| Metric | VTR | FST | VCD |
|---|---:|---:|---:|
| Write time (ms) | 388.97 | 792.19 | 484.37 |
| Write throughput (Mobs/s) | 51.787 | 25.428 | 41.587 |
| Read time (ms) | 116.52 | 574.11 | 536.80 |
| Read throughput (Mobs/s) | 172.878 | 35.087 | 37.526 |
| File size (MiB) | 24.579 | 52.345 | 485.555 |
| Bytes per observation | 1.28 | 2.72 | 25.28 |
| Logical bytes / file bytes | 11.89 | 5.58 | 0.60 |
| Write peak RSS (MiB) | 16.43 | 145.59 | 5.82 |
| Read peak RSS (MiB) | 30.77 | 22.84 | 5.40 |
| Capture time (ms) | 381.38 | 768.97 | 483.55 |
| Capture time (ns/tick) | 15890.9 | 32040.6 | 20147.8 |
| File bytes per tick | 1073.9 | 2287.0 | 21214.2 |
| Close time (ms) | 5.80 | 22.67 | 0.14 |
| Write CPU time (ms) | 389.66 | 792.63 | 482.42 |
| Write min / max (ms) | 382.13 / 404.22 | 791.23 / 794.84 | 476.76 / 507.86 |
| search-signal: probes | 36 | 36 | 36 |
| search-signal: matches | 297 | 297 | 297 |
| search-signal: p50 (ms) | 0.423 | 0.405 | 178.257 |
| search-signal: p95 (ms) | 0.608 | 5.805 | 253.238 |
| search-signal: peak RSS (MiB) | 7.11 | 22.84 | 6.78 |
| find-signal: probes | 36 | 36 | 36 |
| find-signal: matches | 53,517 | 53,517 | 53,517 |
| find-signal: p50 (ms) | 0.549 | 6.580 | 270.454 |
| find-signal: p95 (ms) | 0.750 | 7.038 | 273.203 |
| find-signal: peak RSS (MiB) | 9.49 | 22.57 | 6.75 |
| point: probes | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 |
| point: p50 (ms) | 0.409 | 0.193 | 175.691 |
| point: p95 (ms) | 0.557 | 0.277 | 246.863 |
| point: peak RSS (MiB) | 7.20 | 5.20 | 6.80 |

### idle

Observations: 2,547,072. Null producer: 17.34 ms.

| Metric | VTR | FST | VCD |
|---|---:|---:|---:|
| Write time (ms) | 55.72 | 109.37 | 61.25 |
| Write throughput (Mobs/s) | 45.714 | 23.289 | 41.583 |
| Read time (ms) | 16.16 | 71.93 | 66.88 |
| Read throughput (Mobs/s) | 157.646 | 35.412 | 38.084 |
| File size (MiB) | 1.732 | 4.165 | 61.551 |
| Bytes per observation | 0.71 | 1.71 | 25.34 |
| Logical bytes / file bytes | 21.34 | 8.88 | 0.60 |
| Write peak RSS (MiB) | 15.42 | 77.77 | 5.75 |
| Read peak RSS (MiB) | 7.88 | 14.91 | 5.45 |
| Capture time (ms) | 47.62 | 54.83 | 60.47 |
| Capture time (ns/tick) | 992.2 | 1142.2 | 1259.8 |
| File bytes per tick | 37.8 | 91.0 | 1344.6 |
| Close time (ms) | 6.91 | 52.58 | 0.13 |
| Write CPU time (ms) | 56.53 | 109.90 | 61.79 |
| Write min / max (ms) | 53.87 / 56.34 | 107.80 / 109.45 | 61.11 / 62.27 |
| search-signal: probes | 36 | 36 | 36 |
| search-signal: matches | 3 | 3 | 3 |
| search-signal: p50 (ms) | 0.381 | 0.327 | 13.013 |
| search-signal: p95 (ms) | 0.590 | 3.551 | 32.375 |
| search-signal: peak RSS (MiB) | 6.81 | 15.23 | 6.76 |
| find-signal: probes | 36 | 36 | 36 |
| find-signal: matches | 6,744 | 6,744 | 6,744 |
| find-signal: p50 (ms) | 0.396 | 0.317 | 33.515 |
| find-signal: p95 (ms) | 0.612 | 3.354 | 34.920 |
| find-signal: peak RSS (MiB) | 6.90 | 15.23 | 6.75 |
| point: probes | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 |
| point: p50 (ms) | 0.391 | 0.093 | 12.682 |
| point: p95 (ms) | 0.563 | 0.269 | 31.651 |
| point: peak RSS (MiB) | 6.82 | 5.61 | 6.79 |

## Transaction results

### requests

Observations: 205,728. Null producer: 6.93 ms.

| Metric | VTR | FTR |
|---|---:|---:|
| Write time (ms) | 27.88 | 36.09 |
| Write throughput (Mobs/s) | 7.378 | 5.701 |
| Read time (ms) | 13.99 | 10.86 |
| Read throughput (Mobs/s) | 14.710 | 18.946 |
| File size (MiB) | 1.046 | 4.424 |
| Bytes per observation | 5.33 | 22.55 |
| Logical bytes / file bytes | 12.75 | 3.02 |
| Write peak RSS (MiB) | 6.56 | 5.11 |
| Read peak RSS (MiB) | 6.40 | 8.85 |
| Capture time (ms) | 27.63 | 35.91 |
| Capture time (ns/tick) | 230.3 | 299.3 |
| File bytes per tick | 9.1 | 38.7 |
| Close time (ms) | 0.11 | 0.14 |
| Write CPU time (ms) | 28.66 | 36.66 |
| Write min / max (ms) | 27.67 / 29.14 | 35.44 / 37.21 |
| search-transaction: probes | 36 | 36 |
| search-transaction: matches | 27 | 27 |
| search-transaction: p50 (ms) | 0.070 | 3.291 |
| search-transaction: p95 (ms) | 0.130 | 4.078 |
| search-transaction: peak RSS (MiB) | 6.39 | 8.84 |
| find-transaction: probes | 36 | 36 |
| find-transaction: matches | 2,715 | 2,715 |
| find-transaction: p50 (ms) | 3.406 | 4.681 |
| find-transaction: p95 (ms) | 3.719 | 5.043 |
| find-transaction: peak RSS (MiB) | 6.43 | 8.94 |

### many-generators

Observations: 329,168. Null producer: 13.47 ms.

| Metric | VTR | FTR |
|---|---:|---:|
| Write time (ms) | 50.38 | 64.42 |
| Write throughput (Mobs/s) | 6.533 | 5.110 |
| Read time (ms) | 23.08 | 20.07 |
| Read throughput (Mobs/s) | 14.261 | 16.399 |
| File size (MiB) | 1.662 | 7.571 |
| Bytes per observation | 5.29 | 24.12 |
| Logical bytes / file bytes | 12.84 | 2.82 |
| Write peak RSS (MiB) | 6.69 | 6.29 |
| Read peak RSS (MiB) | 7.22 | 12.00 |
| Capture time (ms) | 50.09 | 63.76 |
| Capture time (ns/tick) | 2087.0 | 2656.8 |
| File bytes per tick | 72.6 | 330.8 |
| Close time (ms) | 0.12 | 0.63 |
| Write CPU time (ms) | 50.97 | 65.09 |
| Write min / max (ms) | 50.26 / 50.39 | 63.87 / 64.92 |
| search-transaction: probes | 36 | 36 |
| search-transaction: matches | 15 | 15 |
| search-transaction: p50 (ms) | 0.146 | 0.583 |
| search-transaction: p95 (ms) | 0.246 | 1.284 |
| search-transaction: peak RSS (MiB) | 7.26 | 12.03 |
| find-transaction: probes | 36 | 36 |
| find-transaction: matches | 537 | 537 |
| find-transaction: p50 (ms) | 3.562 | 1.248 |
| find-transaction: p95 (ms) | 3.856 | 1.324 |
| find-transaction: peak RSS (MiB) | 7.42 | 12.02 |

## Mixed signal and transaction results

### mixed

Observations: 1,341,285. Null producer: 11.68 ms.

| Metric | VTR | FST+FTR | VCD+FTR |
|---|---:|---:|---:|
| Write time (ms) | 35.81 | 82.15 | 46.61 |
| Write throughput (Mobs/s) | 37.452 | 16.328 | 28.777 |
| Read time (ms) | 13.19 | 37.18 | 39.06 |
| Read throughput (Mobs/s) | 101.656 | 36.074 | 34.342 |
| File size (MiB) | 1.970 | 4.010 | 31.812 |
| Bytes per observation | 1.54 | 3.13 | 24.87 |
| Logical bytes / file bytes | 11.98 | 5.89 | 0.74 |
| Write peak RSS (MiB) | 15.95 | 41.17 | 6.32 |
| Read peak RSS (MiB) | 7.78 | 9.55 | 6.22 |
| Capture time (ms) | 31.59 | 43.61 | 45.99 |
| Capture time (ns/tick) | 1316.2 | 1817.2 | 1916.1 |
| File bytes per tick | 86.1 | 175.2 | 1389.9 |
| Close time (ms) | 3.74 | 38.18 | 0.23 |
| Write CPU time (ms) | 36.34 | 82.69 | 47.15 |
| Write min / max (ms) | 35.34 / 36.62 | 81.28 / 83.01 | 46.48 / 47.62 |
| search-signal: probes | 36 | 36 | 36 |
| search-signal: matches | 294 | 294 | 294 |
| search-signal: p50 (ms) | 0.078 | 0.202 | 11.463 |
| search-signal: p95 (ms) | 0.213 | 1.714 | 15.945 |
| search-signal: peak RSS (MiB) | 6.75 | 9.98 | 6.79 |
| find-signal: probes | 36 | 36 | 36 |
| find-signal: matches | 53,496 | 53,496 | 53,496 |
| find-signal: p50 (ms) | 0.092 | 0.198 | 17.106 |
| find-signal: p95 (ms) | 0.239 | 1.590 | 17.923 |
| find-signal: peak RSS (MiB) | 6.81 | 9.96 | 6.79 |
| point: probes | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 |
| point: p50 (ms) | 0.084 | 0.036 | 11.442 |
| point: p95 (ms) | 0.210 | 0.130 | 15.994 |
| point: peak RSS (MiB) | 6.78 | 5.39 | 6.73 |
| search-transaction: probes | 36 | 36 | 36 |
| search-transaction: matches | 24 | 24 | 24 |
| search-transaction: p50 (ms) | 0.073 | 0.421 | 0.417 |
| search-transaction: p95 (ms) | 0.139 | 1.045 | 1.076 |
| search-transaction: peak RSS (MiB) | 5.93 | 6.22 | 6.14 |
| find-transaction: probes | 36 | 36 | 36 |
| find-transaction: matches | 543 | 543 | 543 |
| find-transaction: p50 (ms) | 1.273 | 1.049 | 1.059 |
| find-transaction: p95 (ms) | 1.428 | 1.098 | 1.222 |
| find-transaction: peak RSS (MiB) | 6.01 | 6.23 | 6.25 |

## GPU instruction descriptions

### gpu-instructions

Observations: 262,144. Null producer: 0.55 ms.

| Metric | VTR-PAYLOAD | VTR-INTERNED | VTR-PAYLOAD-BATCHED | VTR-INTERNED-BATCHED | VTR-PAYLOAD-FIXED | VTR-INTERNED-FIXED |
|---|---:|---:|---:|---:|---:|---:|
| Write time (ms) | 102.47 | 93.32 | 105.49 | 94.71 | 103.25 | 95.19 |
| Write throughput (Mobs/s) | 2.558 | 2.809 | 2.485 | 2.768 | 2.539 | 2.754 |
| Read time (ms) | 691.68 | 621.38 | 684.61 | 642.08 | 691.68 | 620.75 |
| Read throughput (Mobs/s) | 0.379 | 0.422 | 0.383 | 0.408 | 0.379 | 0.422 |
| File size (MiB) | 3.736 | 3.754 | 3.438 | 3.541 | 3.630 | 3.790 |
| Bytes per observation | 14.94 | 15.02 | 13.75 | 14.16 | 14.52 | 15.16 |
| Logical bytes / file bytes | 18.30 | 18.21 | 19.88 | 19.30 | 18.83 | 18.03 |
| Write peak RSS (MiB) | 6.97 | 6.93 | 9.29 | 8.94 | 7.07 | 6.97 |
| Read peak RSS (MiB) | 9.81 | 9.93 | 9.27 | 9.38 | 9.79 | 9.78 |
| Capture time (ms) | 102.07 | 92.93 | 104.86 | 93.86 | 102.99 | 94.90 |
| Capture time (ns/tick) | 389.4 | 354.5 | 400.0 | 358.0 | 392.9 | 362.0 |
| File bytes per tick | 14.9 | 15.0 | 13.8 | 14.2 | 14.5 | 15.2 |
| Close time (ms) | 0.15 | 0.13 | 0.35 | 0.57 | 0.02 | 0.02 |
| Write CPU time (ms) | 103.21 | 94.02 | 106.27 | 95.46 | 104.05 | 95.96 |
| Write min / max (ms) | 102.19 / 102.99 | 92.97 / 93.49 | 101.63 / 105.71 | 94.67 / 95.52 | 102.20 / 105.34 | 94.75 / 98.94 |
| Transaction blocks | 306 | 324 | 77 | 81 | 257 | 257 |
| Peak transaction buffer (KiB) | 512.56 | 512.60 | 2048.56 | 2048.50 | 614.00 | 650.00 |

### gpu-instructions-zstd

Observations: 262,144. Null producer: 0.55 ms.

| Metric | VTR-PAYLOAD | VTR-INTERNED | VTR-PAYLOAD-BATCHED | VTR-INTERNED-BATCHED | VTR-PAYLOAD-FIXED | VTR-INTERNED-FIXED |
|---|---:|---:|---:|---:|---:|---:|
| Write time (ms) | 112.02 | 101.51 | 112.02 | 99.45 | 110.19 | 101.70 |
| Write throughput (Mobs/s) | 2.340 | 2.582 | 2.340 | 2.636 | 2.379 | 2.578 |
| Read time (ms) | 825.19 | 801.54 | 749.83 | 722.81 | 824.09 | 752.11 |
| Read throughput (Mobs/s) | 0.318 | 0.327 | 0.350 | 0.363 | 0.318 | 0.349 |
| File size (MiB) | 2.359 | 2.313 | 2.084 | 2.024 | 2.273 | 2.194 |
| Bytes per observation | 9.44 | 9.25 | 8.34 | 8.10 | 9.09 | 8.78 |
| Logical bytes / file bytes | 28.97 | 29.55 | 32.80 | 33.77 | 30.08 | 31.15 |
| Write peak RSS (MiB) | 7.54 | 7.39 | 9.50 | 9.41 | 7.65 | 7.61 |
| Read peak RSS (MiB) | 8.68 | 8.66 | 8.27 | 8.12 | 8.58 | 8.35 |
| Capture time (ms) | 111.61 | 101.10 | 111.32 | 98.47 | 109.89 | 101.37 |
| Capture time (ns/tick) | 425.7 | 385.7 | 424.6 | 375.6 | 419.2 | 386.7 |
| File bytes per tick | 9.4 | 9.3 | 8.3 | 8.1 | 9.1 | 8.8 |
| Close time (ms) | 0.17 | 0.15 | 0.40 | 0.66 | 0.03 | 0.03 |
| Write CPU time (ms) | 112.79 | 102.35 | 112.86 | 100.27 | 111.02 | 102.54 |
| Write min / max (ms) | 111.05 / 113.06 | 99.74 / 102.24 | 108.99 / 117.93 | 99.37 / 102.06 | 109.35 / 110.28 | 100.97 / 101.91 |
| Transaction blocks | 306 | 324 | 77 | 81 | 257 | 257 |
| Peak transaction buffer (KiB) | 512.56 | 512.60 | 2048.56 | 2048.50 | 614.00 | 650.00 |

## Interpretation

VTR uses the native C++20 reader and writer in vtr-cpp. FST uses upstream libfst. FTR uses LWTR4SC's standalone upstream writer, bypassing SystemC. VCD uses the included buffered C++ writer and streaming subset reader. FTR reads use the included CBOR/LZ4 subset reader, with stream/time chunk pruning. These read timings compare the named implementations, not inherent format limits. Timed VTR reads and queries explicitly disable whole-section checksum verification; replay validation still checks every decoded observation against the producer. VTR and FST use native signal/time selection; VCD scans from the beginning. FTR and VTR filter attribute values after selecting candidate transactions; no secondary value index is built. The FTR header scan/index is charged on every open. No result asserts asynchronous scaling, four-state/wide-vector performance, recovery, or rich owner/stage/relation navigation in the common-format workloads.

The VTR-only gpu-instructions profile compares identical typed instruction content in canonical payload fields and in 50 shared descriptions referenced by an attribute. A short loop runs across 128 wave sources; each instruction has five embedded phases, dynamic execution masks, memory-phase attributes and a wave ownership relation. Both representations retain the viewer label. Default variants use the production buffer limits. Fixed variants use a 2,048-item block limit and a nonbinding byte limit to isolate compression from memory-based batching. Batched variants use a 2 MiB block limit; independently decoded pages remain bounded by the default 64 KiB target. Reads check instruction content, IDs, ownership, times, phases and all 128 waves' relationships against the generated schedule. Its null baseline measures schedule checksumming only and does not model phase capture costs.
