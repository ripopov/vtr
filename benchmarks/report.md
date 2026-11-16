# VTR synthetic format comparison

Status: **complete; all checks passed**. Elapsed suite time: **81.08 s** (budget 280 s; dependency setup/build excluded).

Host: Linux-7.0.0-43-generic-x86_64-with-glibc2.43. CPU affinity: 0. Repeats: 3. Scale divisor: 1. Format-order seed: 20261018.

All backends share one logical CPU and synchronous producers. Binary formats use LZ4, except the gpu-instructions-zstd profile, which uses Zstandard level 1. Writes include generation, capture, encoding, compression, metadata/indexing, final drain, and close. Buffered I/O is used; fsync and storage durability are not measured. Reads decode every observation and checksum all values/attributes. Read/query results are checked against an independently replayed producer. Fresh processes isolate peak RSS; OS page cache is warm after writing. Every query opens a fresh reader, including metadata/index preparation and close in its latency.

Mobs/s means millions of signal changes or transactions per second; mixed workloads count both. Times and rates are medians of complete repetitions. RSS is the maximum per operation across repetitions. File size includes metadata and indexes (both files for paired formats). Logical bytes count fixed binary observation fields, not in-memory object sizes; logical/file is a defined normalization, not a claim about compression of identical input bytes. A dash indicates an unavailable measurement in an incomplete run.

Capture is the entire producer loop including synchronous tracer work and any stalls; it is not an asynchronous enqueue-only measurement. Close includes final encoding and flushing. The null producer follows the same generation and lifetime schedule with a counting sink. CPU time includes process startup; wall timings start inside the executable.

Twelve deterministic probes per operation and repetition include hits, guaranteed absent values, different sources, and bounded or whole-trace searches. Signal search returns matching transitions in an inclusive window. Transaction search returns all overlapping transactions for a generator whose address attribute equals the target. The find-signal and find-transaction operations apply the same predicates across the entire trace. Point queries return the value already in effect, including during idle windows. p95 is the nearest-rank percentile over all probes, not a confidence interval. All individual timings, counts, checksums, and build provenance are in raw.json.

## Waveform results

### core

Observations: 6,291,079. Null producer: 47.26 ms.

| Metric | VTR | FST | VCD |
|---|---:|---:|---:|
| Write time (ms) | 105.84 | 566.24 | 159.39 |
| Write throughput (Mobs/s) | 59.441 | 11.110 | 39.469 |
| Read time (ms) | 37.91 | 164.85 | 176.34 |
| Read throughput (Mobs/s) | 165.948 | 38.161 | 35.677 |
| File size (MiB) | 7.695 | 8.941 | 149.324 |
| Bytes per observation | 1.28 | 1.49 | 24.89 |
| Logical bytes / file bytes | 11.86 | 10.21 | 0.61 |
| Write peak RSS (MiB) | 19.15 | 141.12 | 5.41 |
| Read peak RSS (MiB) | 14.21 | 26.43 | 5.34 |
| Capture time (ms) | 104.47 | 494.65 | 158.80 |
| Capture time (ns/tick) | 217.7 | 1030.5 | 330.8 |
| File bytes per tick | 16.8 | 19.5 | 326.2 |
| Close time (ms) | 1.21 | 71.46 | 0.11 |
| Write CPU time (ms) | 106.45 | 566.74 | 160.01 |
| Write min / max (ms) | 105.77 / 107.80 | 558.73 / 571.00 | 157.56 / 160.52 |
| search-signal: probes | 36 | 36 | 36 |
| search-signal: matches | 291 | 291 | 291 |
| search-signal: p50 (ms) | 0.112 | 2.280 | 54.774 |
| search-signal: p95 (ms) | 0.367 | 6.085 | 86.880 |
| search-signal: peak RSS (MiB) | 7.74 | 27.02 | 6.65 |
| find-signal: probes | 36 | 36 | 36 |
| find-signal: matches | 1,068,627 | 1,068,627 | 1,068,627 |
| find-signal: p50 (ms) | 0.637 | 2.686 | 91.979 |
| find-signal: p95 (ms) | 2.680 | 8.100 | 96.335 |
| find-signal: peak RSS (MiB) | 10.25 | 27.00 | 6.69 |
| point: probes | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 |
| point: p50 (ms) | 0.117 | 0.350 | 54.710 |
| point: p95 (ms) | 0.409 | 1.139 | 87.038 |
| point: peak RSS (MiB) | 7.78 | 8.96 | 6.66 |

### soc

Observations: 20,143,793. Null producer: 139.98 ms.

| Metric | VTR | FST | VCD |
|---|---:|---:|---:|
| Write time (ms) | 399.46 | 808.99 | 485.21 |
| Write throughput (Mobs/s) | 50.427 | 24.900 | 41.515 |
| Read time (ms) | 119.24 | 591.57 | 534.52 |
| Read throughput (Mobs/s) | 168.933 | 34.052 | 37.686 |
| File size (MiB) | 24.579 | 52.345 | 485.555 |
| Bytes per observation | 1.28 | 2.72 | 25.28 |
| Logical bytes / file bytes | 11.89 | 5.58 | 0.60 |
| Write peak RSS (MiB) | 16.11 | 145.62 | 5.75 |
| Read peak RSS (MiB) | 30.71 | 22.71 | 5.31 |
| Capture time (ms) | 392.09 | 784.30 | 484.10 |
| Capture time (ns/tick) | 16337.0 | 32679.3 | 20171.0 |
| File bytes per tick | 1073.9 | 2287.0 | 21214.2 |
| Close time (ms) | 6.19 | 23.45 | 0.14 |
| Write CPU time (ms) | 394.60 | 809.51 | 485.75 |
| Write min / max (ms) | 393.84 / 409.50 | 802.15 / 815.54 | 484.79 / 493.63 |
| search-signal: probes | 36 | 36 | 36 |
| search-signal: matches | 297 | 297 | 297 |
| search-signal: p50 (ms) | 0.412 | 0.401 | 174.978 |
| search-signal: p95 (ms) | 0.599 | 5.670 | 255.028 |
| search-signal: peak RSS (MiB) | 7.11 | 22.77 | 6.72 |
| find-signal: probes | 36 | 36 | 36 |
| find-signal: matches | 53,517 | 53,517 | 53,517 |
| find-signal: p50 (ms) | 0.556 | 6.354 | 268.444 |
| find-signal: p95 (ms) | 0.726 | 7.044 | 280.956 |
| find-signal: peak RSS (MiB) | 9.45 | 22.41 | 6.67 |
| point: probes | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 |
| point: p50 (ms) | 0.414 | 0.190 | 175.056 |
| point: p95 (ms) | 0.558 | 0.279 | 247.565 |
| point: peak RSS (MiB) | 7.11 | 5.14 | 6.65 |

### idle

Observations: 2,547,072. Null producer: 17.40 ms.

| Metric | VTR | FST | VCD |
|---|---:|---:|---:|
| Write time (ms) | 53.94 | 110.19 | 62.38 |
| Write throughput (Mobs/s) | 47.224 | 23.115 | 40.834 |
| Read time (ms) | 16.60 | 71.45 | 68.29 |
| Read throughput (Mobs/s) | 153.471 | 35.646 | 37.296 |
| File size (MiB) | 1.732 | 4.165 | 61.551 |
| Bytes per observation | 0.71 | 1.71 | 25.34 |
| Logical bytes / file bytes | 21.34 | 8.88 | 0.60 |
| Write peak RSS (MiB) | 15.46 | 77.70 | 5.70 |
| Read peak RSS (MiB) | 7.78 | 14.80 | 5.36 |
| Capture time (ms) | 46.08 | 56.10 | 61.61 |
| Capture time (ns/tick) | 960.0 | 1168.8 | 1283.6 |
| File bytes per tick | 37.8 | 91.0 | 1344.6 |
| Close time (ms) | 6.74 | 53.79 | 0.15 |
| Write CPU time (ms) | 54.52 | 110.81 | 62.95 |
| Write min / max (ms) | 53.63 / 54.38 | 110.13 / 110.85 | 62.04 / 62.49 |
| search-signal: probes | 36 | 36 | 36 |
| search-signal: matches | 3 | 3 | 3 |
| search-signal: p50 (ms) | 0.393 | 0.323 | 13.489 |
| search-signal: p95 (ms) | 0.618 | 3.656 | 32.574 |
| search-signal: peak RSS (MiB) | 6.81 | 15.14 | 6.68 |
| find-signal: probes | 36 | 36 | 36 |
| find-signal: matches | 6,744 | 6,744 | 6,744 |
| find-signal: p50 (ms) | 0.410 | 0.326 | 34.074 |
| find-signal: p95 (ms) | 0.662 | 3.411 | 36.166 |
| find-signal: peak RSS (MiB) | 6.71 | 15.09 | 6.66 |
| point: probes | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 |
| point: p50 (ms) | 0.385 | 0.094 | 13.156 |
| point: p95 (ms) | 0.587 | 0.271 | 33.804 |
| point: peak RSS (MiB) | 6.85 | 5.55 | 6.62 |

## Transaction results

### requests

Observations: 205,728. Null producer: 7.05 ms.

| Metric | VTR | FTR |
|---|---:|---:|
| Write time (ms) | 27.61 | 37.56 |
| Write throughput (Mobs/s) | 7.452 | 5.478 |
| Read time (ms) | 14.42 | 11.16 |
| Read throughput (Mobs/s) | 14.268 | 18.427 |
| File size (MiB) | 1.046 | 4.424 |
| Bytes per observation | 5.33 | 22.55 |
| Logical bytes / file bytes | 12.75 | 3.02 |
| Write peak RSS (MiB) | 6.48 | 4.98 |
| Read peak RSS (MiB) | 6.27 | 8.80 |
| Capture time (ms) | 27.35 | 37.38 |
| Capture time (ns/tick) | 228.0 | 311.5 |
| File bytes per tick | 9.1 | 38.7 |
| Close time (ms) | 0.10 | 0.14 |
| Write CPU time (ms) | 28.32 | 38.15 |
| Write min / max (ms) | 27.49 / 27.98 | 36.09 / 37.89 |
| search-transaction: probes | 36 | 36 |
| search-transaction: matches | 27 | 27 |
| search-transaction: p50 (ms) | 0.070 | 3.321 |
| search-transaction: p95 (ms) | 0.135 | 4.152 |
| search-transaction: peak RSS (MiB) | 6.29 | 8.79 |
| find-transaction: probes | 36 | 36 |
| find-transaction: matches | 2,715 | 2,715 |
| find-transaction: p50 (ms) | 3.397 | 4.668 |
| find-transaction: p95 (ms) | 3.613 | 4.952 |
| find-transaction: peak RSS (MiB) | 6.50 | 8.78 |

### many-generators

Observations: 329,168. Null producer: 13.53 ms.

| Metric | VTR | FTR |
|---|---:|---:|
| Write time (ms) | 50.03 | 65.01 |
| Write throughput (Mobs/s) | 6.580 | 5.064 |
| Read time (ms) | 23.46 | 20.06 |
| Read throughput (Mobs/s) | 14.030 | 16.412 |
| File size (MiB) | 1.662 | 7.571 |
| Bytes per observation | 5.29 | 24.12 |
| Logical bytes / file bytes | 12.84 | 2.82 |
| Write peak RSS (MiB) | 6.59 | 6.20 |
| Read peak RSS (MiB) | 7.04 | 11.95 |
| Capture time (ms) | 49.72 | 64.35 |
| Capture time (ns/tick) | 2071.6 | 2681.4 |
| File bytes per tick | 72.6 | 330.8 |
| Close time (ms) | 0.12 | 0.61 |
| Write CPU time (ms) | 50.71 | 65.58 |
| Write min / max (ms) | 49.87 / 51.40 | 64.45 / 65.31 |
| search-transaction: probes | 36 | 36 |
| search-transaction: matches | 15 | 15 |
| search-transaction: p50 (ms) | 0.149 | 0.581 |
| search-transaction: p95 (ms) | 0.243 | 1.326 |
| search-transaction: peak RSS (MiB) | 7.17 | 11.96 |
| find-transaction: probes | 36 | 36 |
| find-transaction: matches | 537 | 537 |
| find-transaction: p50 (ms) | 3.614 | 1.251 |
| find-transaction: p95 (ms) | 3.941 | 1.319 |
| find-transaction: peak RSS (MiB) | 7.41 | 11.92 |

## Mixed signal and transaction results

### mixed

Observations: 1,341,285. Null producer: 11.75 ms.

| Metric | VTR | FST+FTR | VCD+FTR |
|---|---:|---:|---:|
| Write time (ms) | 35.77 | 81.56 | 47.26 |
| Write throughput (Mobs/s) | 37.500 | 16.446 | 28.383 |
| Read time (ms) | 13.14 | 37.26 | 39.14 |
| Read throughput (Mobs/s) | 102.068 | 35.994 | 34.272 |
| File size (MiB) | 1.970 | 4.010 | 31.812 |
| Bytes per observation | 1.54 | 3.13 | 24.87 |
| Logical bytes / file bytes | 11.98 | 5.89 | 0.74 |
| Write peak RSS (MiB) | 15.72 | 41.10 | 6.25 |
| Read peak RSS (MiB) | 7.64 | 9.46 | 6.12 |
| Capture time (ms) | 31.77 | 43.45 | 46.62 |
| Capture time (ns/tick) | 1324.0 | 1810.2 | 1942.4 |
| File bytes per tick | 86.1 | 175.2 | 1389.9 |
| Close time (ms) | 3.77 | 37.74 | 0.23 |
| Write CPU time (ms) | 36.31 | 82.12 | 47.82 |
| Write min / max (ms) | 35.60 / 35.90 | 81.22 / 82.08 | 46.77 / 47.73 |
| search-signal: probes | 36 | 36 | 36 |
| search-signal: matches | 294 | 294 | 294 |
| search-signal: p50 (ms) | 0.079 | 0.203 | 11.598 |
| search-signal: p95 (ms) | 0.215 | 1.715 | 16.343 |
| search-signal: peak RSS (MiB) | 6.80 | 9.95 | 6.67 |
| find-signal: probes | 36 | 36 | 36 |
| find-signal: matches | 53,496 | 53,496 | 53,496 |
| find-signal: p50 (ms) | 0.089 | 0.198 | 17.375 |
| find-signal: p95 (ms) | 0.237 | 1.570 | 17.892 |
| find-signal: peak RSS (MiB) | 6.77 | 9.90 | 6.65 |
| point: probes | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 |
| point: p50 (ms) | 0.083 | 0.035 | 11.519 |
| point: p95 (ms) | 0.213 | 0.129 | 15.805 |
| point: peak RSS (MiB) | 6.69 | 5.25 | 6.64 |
| search-transaction: probes | 36 | 36 | 36 |
| search-transaction: matches | 24 | 24 | 24 |
| search-transaction: p50 (ms) | 0.072 | 0.428 | 0.424 |
| search-transaction: p95 (ms) | 0.136 | 1.060 | 1.057 |
| search-transaction: peak RSS (MiB) | 5.85 | 6.14 | 6.11 |
| find-transaction: probes | 36 | 36 | 36 |
| find-transaction: matches | 543 | 543 | 543 |
| find-transaction: p50 (ms) | 1.269 | 1.046 | 1.061 |
| find-transaction: p95 (ms) | 1.384 | 1.115 | 1.117 |
| find-transaction: peak RSS (MiB) | 5.89 | 6.11 | 6.18 |

## GPU instruction descriptions

### gpu-instructions

Observations: 262,144. Null producer: 0.55 ms.

| Metric | VTR-PAYLOAD | VTR-INTERNED | VTR-PAYLOAD-BATCHED | VTR-INTERNED-BATCHED | VTR-PAYLOAD-FIXED | VTR-INTERNED-FIXED |
|---|---:|---:|---:|---:|---:|---:|
| Write time (ms) | 104.60 | 95.20 | 105.70 | 96.06 | 103.17 | 97.06 |
| Write throughput (Mobs/s) | 2.506 | 2.754 | 2.480 | 2.729 | 2.541 | 2.701 |
| Read time (ms) | 694.30 | 642.74 | 676.11 | 638.90 | 670.29 | 622.44 |
| Read throughput (Mobs/s) | 0.378 | 0.408 | 0.388 | 0.410 | 0.391 | 0.421 |
| File size (MiB) | 3.736 | 3.754 | 3.438 | 3.541 | 3.630 | 3.790 |
| Bytes per observation | 14.94 | 15.02 | 13.75 | 14.16 | 14.52 | 15.16 |
| Logical bytes / file bytes | 18.30 | 18.21 | 19.88 | 19.30 | 18.83 | 18.03 |
| Write peak RSS (MiB) | 6.97 | 6.79 | 9.04 | 8.83 | 6.89 | 6.87 |
| Read peak RSS (MiB) | 9.80 | 9.80 | 9.19 | 9.24 | 9.54 | 9.72 |
| Capture time (ms) | 104.22 | 94.79 | 105.07 | 95.17 | 102.92 | 96.78 |
| Capture time (ns/tick) | 397.6 | 361.6 | 400.8 | 363.0 | 392.6 | 369.2 |
| File bytes per tick | 14.9 | 15.0 | 13.8 | 14.2 | 14.5 | 15.2 |
| Close time (ms) | 0.14 | 0.12 | 0.35 | 0.56 | 0.02 | 0.02 |
| Write CPU time (ms) | 105.44 | 95.77 | 106.58 | 96.79 | 103.99 | 97.89 |
| Write min / max (ms) | 104.17 / 105.39 | 94.51 / 97.00 | 102.86 / 107.45 | 95.96 / 96.29 | 102.99 / 110.03 | 96.01 / 97.49 |
| Transaction blocks | 306 | 324 | 77 | 81 | 257 | 257 |
| Peak transaction buffer (KiB) | 512.56 | 512.60 | 2048.56 | 2048.50 | 614.00 | 650.00 |

### gpu-instructions-zstd

Observations: 262,144. Null producer: 0.54 ms.

| Metric | VTR-PAYLOAD | VTR-INTERNED | VTR-PAYLOAD-BATCHED | VTR-INTERNED-BATCHED | VTR-PAYLOAD-FIXED | VTR-INTERNED-FIXED |
|---|---:|---:|---:|---:|---:|---:|
| Write time (ms) | 114.42 | 104.03 | 115.55 | 101.66 | 112.18 | 102.45 |
| Write throughput (Mobs/s) | 2.291 | 2.520 | 2.269 | 2.579 | 2.337 | 2.559 |
| Read time (ms) | 850.83 | 797.35 | 767.91 | 709.30 | 823.02 | 749.47 |
| Read throughput (Mobs/s) | 0.308 | 0.329 | 0.341 | 0.370 | 0.319 | 0.350 |
| File size (MiB) | 2.359 | 2.313 | 2.084 | 2.024 | 2.273 | 2.194 |
| Bytes per observation | 9.44 | 9.25 | 8.34 | 8.10 | 9.09 | 8.78 |
| Logical bytes / file bytes | 28.97 | 29.55 | 32.80 | 33.77 | 30.08 | 31.15 |
| Write peak RSS (MiB) | 7.43 | 7.33 | 9.50 | 9.20 | 7.56 | 7.52 |
| Read peak RSS (MiB) | 8.60 | 8.59 | 7.96 | 8.00 | 8.43 | 8.30 |
| Capture time (ms) | 113.97 | 103.57 | 114.81 | 100.69 | 111.86 | 102.15 |
| Capture time (ns/tick) | 434.8 | 395.1 | 438.0 | 384.1 | 426.7 | 389.7 |
| File bytes per tick | 9.4 | 9.3 | 8.3 | 8.1 | 9.1 | 8.8 |
| Close time (ms) | 0.18 | 0.16 | 0.42 | 0.66 | 0.03 | 0.03 |
| Write CPU time (ms) | 115.09 | 104.99 | 116.36 | 102.25 | 113.08 | 103.26 |
| Write min / max (ms) | 110.77 / 114.94 | 102.95 / 105.54 | 110.53 / 118.33 | 101.11 / 110.73 | 108.58 / 113.73 | 100.68 / 103.93 |
| Transaction blocks | 306 | 324 | 77 | 81 | 257 | 257 |
| Peak transaction buffer (KiB) | 512.56 | 512.60 | 2048.56 | 2048.50 | 614.00 | 650.00 |

## Interpretation

VTR uses the native C++20 reader and writer in vtr-cpp. FST uses upstream libfst. FTR uses LWTR4SC's standalone upstream writer, bypassing SystemC. VCD uses the included buffered C++ writer and streaming subset reader. FTR reads use the included CBOR/LZ4 subset reader, with stream/time chunk pruning. These read timings compare the named implementations, not inherent format limits. Timed VTR reads and queries explicitly disable whole-section checksum verification; replay validation still checks every decoded observation against the producer. VTR and FST use native signal/time selection; VCD scans from the beginning. FTR and VTR filter attribute values after selecting candidate transactions; no secondary value index is built. The FTR header scan/index is charged on every open. No result asserts asynchronous scaling, four-state/wide-vector performance, recovery, or rich owner/stage/relation navigation in the common-format workloads.

The VTR-only gpu-instructions profile compares identical typed instruction content in canonical payload fields and in 50 shared descriptions referenced by an attribute. A short loop runs across 128 wave sources; each instruction has five embedded phases, dynamic execution masks, memory-phase attributes and a wave ownership relation. Both representations retain the viewer label. Default variants use the production buffer limits. Fixed variants use a 2,048-item block limit and a nonbinding byte limit to isolate compression from memory-based batching. Batched variants use a 2 MiB block limit; independently decoded pages remain bounded by the default 64 KiB target. Reads check instruction content, IDs, ownership, times, phases and all 128 waves' relationships against the generated schedule. Its null baseline measures schedule checksumming only and does not model phase capture costs.
