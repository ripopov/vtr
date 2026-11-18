# VTR synthetic format comparison

Status: **complete; all checks passed**. Elapsed suite time: **74.99 s** (budget 280 s; dependency setup/build excluded).

Host: Linux-7.0.0-43-generic-x86_64-with-glibc2.43. CPU affinity: 0. Repeats: 3. Scale divisor: 1. Format-order seed: 20261018.

All backends share one logical CPU and synchronous producers. Binary formats use LZ4, except the gpu-trace profile, which uses Zstandard level 1. Writes include generation, capture, encoding, compression, metadata/indexing, final drain, and close. Buffered I/O is used; fsync and storage durability are not measured. Common-format reads decode every observation and checksum all values/attributes. Read/query results are checked against an independently replayed producer. Fresh processes isolate peak RSS; OS page cache is warm after writing. Every query opens a fresh reader, including metadata/index preparation and close in its latency.

Mobs/s means millions of signal changes or transactions per second; mixed workloads count both. Times and rates are medians of complete repetitions. RSS is the maximum per operation across repetitions. File size includes metadata and indexes (both files for paired formats). Logical bytes count fixed binary observation fields, not in-memory object sizes; logical/file is a defined normalization, not a claim about compression of identical input bytes. A dash indicates an unavailable measurement in an incomplete run.

Capture is the entire producer loop including synchronous tracer work and any stalls; it is not an asynchronous enqueue-only measurement. Close includes final encoding and flushing. The null producer follows the same generation and lifetime schedule with a counting sink. CPU time includes process startup; wall timings start inside the executable.

Twelve deterministic probes per operation and repetition include hits, guaranteed absent values, different sources, and bounded or whole-trace searches. Signal search returns matching transitions in an inclusive window. Transaction search returns all overlapping transactions for a generator whose address attribute equals the target. The find-signal and find-transaction operations apply the same predicates across the entire trace. Point queries return the value already in effect, including during idle windows. p95 is the nearest-rank percentile over all probes, not a confidence interval. All individual timings, counts, checksums, and build provenance are in raw.json.

## Waveform results

### core

Observations: 6,291,079. Null producer: 48.35 ms.

| Metric | VTR | FST | VCD |
|---|---:|---:|---:|
| Write time (ms) | 111.79 | 622.44 | 164.87 |
| Write throughput (Mobs/s) | 56.273 | 10.107 | 38.158 |
| Read time (ms) | 38.82 | 169.47 | 181.43 |
| Read throughput (Mobs/s) | 162.049 | 37.121 | 34.674 |
| File size (MiB) | 7.695 | 8.941 | 149.324 |
| Bytes per observation | 1.28 | 1.49 | 24.89 |
| Logical bytes / file bytes | 11.86 | 10.21 | 0.61 |
| Write peak RSS (MiB) | 19.18 | 141.00 | 5.59 |
| Read peak RSS (MiB) | 14.11 | 26.38 | 5.36 |
| Capture time (ms) | 110.26 | 530.68 | 164.26 |
| Capture time (ns/tick) | 229.7 | 1105.6 | 342.2 |
| File bytes per tick | 16.8 | 19.5 | 326.2 |
| Close time (ms) | 1.38 | 90.52 | 0.11 |
| Write CPU time (ms) | 112.65 | 623.30 | 165.68 |
| Write min / max (ms) | 111.58 / 114.38 | 616.50 / 760.02 | 164.36 / 165.99 |
| search-signal: probes | 36 | 36 | 36 |
| search-signal: matches | 291 | 291 | 291 |
| search-signal: p50 (ms) | 0.115 | 2.461 | 56.721 |
| search-signal: p95 (ms) | 0.431 | 6.208 | 88.720 |
| search-signal: peak RSS (MiB) | 7.77 | 27.03 | 6.64 |
| find-signal: probes | 36 | 36 | 36 |
| find-signal: matches | 1,068,627 | 1,068,627 | 1,068,627 |
| find-signal: p50 (ms) | 0.647 | 3.015 | 92.760 |
| find-signal: p95 (ms) | 2.707 | 8.506 | 96.754 |
| find-signal: peak RSS (MiB) | 10.24 | 27.01 | 6.66 |
| point: probes | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 |
| point: p50 (ms) | 0.122 | 0.365 | 55.629 |
| point: p95 (ms) | 0.486 | 1.358 | 88.587 |
| point: peak RSS (MiB) | 7.74 | 9.02 | 6.69 |

### soc

Observations: 20,143,793. Null producer: 141.78 ms.

| Metric | VTR | FST | VCD |
|---|---:|---:|---:|
| Write time (ms) | 409.74 | 838.55 | 509.07 |
| Write throughput (Mobs/s) | 49.162 | 24.022 | 39.570 |
| Read time (ms) | 123.34 | 589.97 | 562.05 |
| Read throughput (Mobs/s) | 163.323 | 34.144 | 35.840 |
| File size (MiB) | 24.579 | 52.345 | 485.555 |
| Bytes per observation | 1.28 | 2.72 | 25.28 |
| Logical bytes / file bytes | 11.89 | 5.58 | 0.60 |
| Write peak RSS (MiB) | 16.04 | 145.63 | 5.68 |
| Read peak RSS (MiB) | 30.69 | 22.71 | 5.36 |
| Capture time (ms) | 401.79 | 814.02 | 508.16 |
| Capture time (ns/tick) | 16741.3 | 33917.7 | 21173.5 |
| File bytes per tick | 1073.9 | 2287.0 | 21214.2 |
| Close time (ms) | 6.74 | 23.95 | 0.17 |
| Write CPU time (ms) | 410.64 | 839.13 | 509.78 |
| Write min / max (ms) | 403.49 / 423.91 | 832.81 / 840.82 | 506.65 / 509.98 |
| search-signal: probes | 36 | 36 | 36 |
| search-signal: matches | 297 | 297 | 297 |
| search-signal: p50 (ms) | 0.426 | 0.407 | 183.048 |
| search-signal: p95 (ms) | 0.693 | 6.373 | 257.488 |
| search-signal: peak RSS (MiB) | 6.98 | 22.75 | 6.69 |
| find-signal: probes | 36 | 36 | 36 |
| find-signal: matches | 53,517 | 53,517 | 53,517 |
| find-signal: p50 (ms) | 0.597 | 7.095 | 277.509 |
| find-signal: p95 (ms) | 0.819 | 7.437 | 290.745 |
| find-signal: peak RSS (MiB) | 9.53 | 22.39 | 6.70 |
| point: probes | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 |
| point: p50 (ms) | 0.422 | 0.200 | 182.006 |
| point: p95 (ms) | 0.612 | 0.308 | 254.280 |
| point: peak RSS (MiB) | 7.09 | 5.16 | 6.68 |

### idle

Observations: 2,547,072. Null producer: 18.25 ms.

| Metric | VTR | FST | VCD |
|---|---:|---:|---:|
| Write time (ms) | 57.84 | 114.79 | 65.62 |
| Write throughput (Mobs/s) | 44.036 | 22.190 | 38.815 |
| Read time (ms) | 17.06 | 74.12 | 72.62 |
| Read throughput (Mobs/s) | 149.314 | 34.365 | 35.074 |
| File size (MiB) | 1.732 | 4.165 | 61.551 |
| Bytes per observation | 0.71 | 1.71 | 25.34 |
| Logical bytes / file bytes | 21.34 | 8.88 | 0.60 |
| Write peak RSS (MiB) | 15.55 | 77.68 | 5.71 |
| Read peak RSS (MiB) | 7.79 | 14.69 | 5.25 |
| Capture time (ms) | 48.95 | 58.85 | 64.74 |
| Capture time (ns/tick) | 1019.8 | 1226.1 | 1348.8 |
| File bytes per tick | 37.8 | 91.0 | 1344.6 |
| Close time (ms) | 7.67 | 55.30 | 0.17 |
| Write CPU time (ms) | 58.62 | 115.44 | 66.30 |
| Write min / max (ms) | 57.51 / 57.93 | 114.76 / 115.35 | 65.00 / 66.71 |
| search-signal: probes | 36 | 36 | 36 |
| search-signal: matches | 3 | 3 | 3 |
| search-signal: p50 (ms) | 0.414 | 0.331 | 13.591 |
| search-signal: p95 (ms) | 0.678 | 4.153 | 33.669 |
| search-signal: peak RSS (MiB) | 6.79 | 15.19 | 6.68 |
| find-signal: probes | 36 | 36 | 36 |
| find-signal: matches | 6,744 | 6,744 | 6,744 |
| find-signal: p50 (ms) | 0.414 | 0.331 | 34.944 |
| find-signal: p95 (ms) | 0.713 | 3.846 | 36.038 |
| find-signal: peak RSS (MiB) | 6.73 | 15.10 | 6.65 |
| point: probes | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 |
| point: p50 (ms) | 0.393 | 0.096 | 13.593 |
| point: p95 (ms) | 0.656 | 0.289 | 33.364 |
| point: peak RSS (MiB) | 6.77 | 5.51 | 6.70 |

## Transaction results

### requests

Observations: 205,728. Null producer: 7.24 ms.

| Metric | VTR | FTR |
|---|---:|---:|
| Write time (ms) | 28.59 | 38.76 |
| Write throughput (Mobs/s) | 7.195 | 5.308 |
| Read time (ms) | 14.58 | 11.37 |
| Read throughput (Mobs/s) | 14.113 | 18.099 |
| File size (MiB) | 1.046 | 4.424 |
| Bytes per observation | 5.33 | 22.55 |
| Logical bytes / file bytes | 12.75 | 3.02 |
| Write peak RSS (MiB) | 6.48 | 4.95 |
| Read peak RSS (MiB) | 6.41 | 8.83 |
| Capture time (ms) | 28.30 | 38.53 |
| Capture time (ns/tick) | 235.8 | 321.1 |
| File bytes per tick | 9.1 | 38.7 |
| Close time (ms) | 0.12 | 0.16 |
| Write CPU time (ms) | 29.50 | 39.48 |
| Write min / max (ms) | 28.58 / 28.71 | 37.75 / 39.41 |
| search-transaction: probes | 36 | 36 |
| search-transaction: matches | 27 | 27 |
| search-transaction: p50 (ms) | 0.071 | 3.478 |
| search-transaction: p95 (ms) | 0.153 | 4.284 |
| search-transaction: peak RSS (MiB) | 6.44 | 8.82 |
| find-transaction: probes | 36 | 36 |
| find-transaction: matches | 2,715 | 2,715 |
| find-transaction: p50 (ms) | 3.516 | 4.915 |
| find-transaction: p95 (ms) | 3.719 | 5.158 |
| find-transaction: peak RSS (MiB) | 6.32 | 8.83 |

### many-generators

Observations: 329,168. Null producer: 13.96 ms.

| Metric | VTR | FTR |
|---|---:|---:|
| Write time (ms) | 51.91 | 66.98 |
| Write throughput (Mobs/s) | 6.342 | 4.915 |
| Read time (ms) | 24.10 | 20.80 |
| Read throughput (Mobs/s) | 13.659 | 15.828 |
| File size (MiB) | 1.662 | 7.571 |
| Bytes per observation | 5.29 | 24.12 |
| Logical bytes / file bytes | 12.84 | 2.82 |
| Write peak RSS (MiB) | 6.54 | 6.18 |
| Read peak RSS (MiB) | 7.20 | 11.91 |
| Capture time (ms) | 51.56 | 66.23 |
| Capture time (ns/tick) | 2148.3 | 2759.5 |
| File bytes per tick | 72.6 | 330.8 |
| Close time (ms) | 0.14 | 0.70 |
| Write CPU time (ms) | 52.67 | 67.65 |
| Write min / max (ms) | 51.13 / 55.49 | 65.89 / 67.98 |
| search-transaction: probes | 36 | 36 |
| search-transaction: matches | 15 | 15 |
| search-transaction: p50 (ms) | 0.151 | 0.619 |
| search-transaction: p95 (ms) | 0.267 | 1.367 |
| search-transaction: peak RSS (MiB) | 7.18 | 11.95 |
| find-transaction: probes | 36 | 36 |
| find-transaction: matches | 537 | 537 |
| find-transaction: p50 (ms) | 3.685 | 1.310 |
| find-transaction: p95 (ms) | 3.964 | 1.359 |
| find-transaction: peak RSS (MiB) | 7.23 | 11.90 |

## Mixed signal and transaction results

### mixed

Observations: 1,341,285. Null producer: 11.92 ms.

| Metric | VTR | FST+FTR | VCD+FTR |
|---|---:|---:|---:|
| Write time (ms) | 37.03 | 85.65 | 49.03 |
| Write throughput (Mobs/s) | 36.226 | 15.661 | 27.359 |
| Read time (ms) | 13.63 | 38.99 | 40.86 |
| Read throughput (Mobs/s) | 98.388 | 34.404 | 32.827 |
| File size (MiB) | 1.970 | 4.010 | 31.812 |
| Bytes per observation | 1.54 | 3.13 | 24.87 |
| Logical bytes / file bytes | 11.98 | 5.89 | 0.74 |
| Write peak RSS (MiB) | 15.90 | 41.07 | 6.20 |
| Read peak RSS (MiB) | 7.57 | 9.48 | 6.09 |
| Capture time (ms) | 32.56 | 45.70 | 48.32 |
| Capture time (ns/tick) | 1356.7 | 1904.3 | 2013.2 |
| File bytes per tick | 86.1 | 175.2 | 1389.9 |
| Close time (ms) | 4.17 | 39.61 | 0.24 |
| Write CPU time (ms) | 37.73 | 86.30 | 49.65 |
| Write min / max (ms) | 36.36 / 37.29 | 85.39 / 86.48 | 48.87 / 49.32 |
| search-signal: probes | 36 | 36 | 36 |
| search-signal: matches | 294 | 294 | 294 |
| search-signal: p50 (ms) | 0.082 | 0.220 | 11.685 |
| search-signal: p95 (ms) | 0.243 | 1.890 | 16.411 |
| search-signal: peak RSS (MiB) | 6.73 | 9.92 | 6.70 |
| find-signal: probes | 36 | 36 | 36 |
| find-signal: matches | 53,496 | 53,496 | 53,496 |
| find-signal: p50 (ms) | 0.092 | 0.213 | 17.644 |
| find-signal: p95 (ms) | 0.251 | 1.782 | 18.208 |
| find-signal: peak RSS (MiB) | 6.74 | 9.91 | 6.66 |
| point: probes | 36 | 36 | 36 |
| point: matches | 36 | 36 | 36 |
| point: p50 (ms) | 0.085 | 0.036 | 11.638 |
| point: p95 (ms) | 0.229 | 0.148 | 16.392 |
| point: peak RSS (MiB) | 6.77 | 5.23 | 6.70 |
| search-transaction: probes | 36 | 36 | 36 |
| search-transaction: matches | 24 | 24 | 24 |
| search-transaction: p50 (ms) | 0.074 | 0.436 | 0.428 |
| search-transaction: p95 (ms) | 0.156 | 1.096 | 1.103 |
| search-transaction: peak RSS (MiB) | 5.88 | 6.18 | 6.02 |
| find-transaction: probes | 36 | 36 | 36 |
| find-transaction: matches | 543 | 543 | 543 |
| find-transaction: p50 (ms) | 1.321 | 1.083 | 1.068 |
| find-transaction: p95 (ms) | 1.425 | 1.137 | 1.143 |
| find-transaction: peak RSS (MiB) | 5.94 | 6.16 | 6.17 |

## GPU trace

Zstandard capture, Rust activity index build and selective track loading in separate processes. The reader retains eight wave slots, twelve located stage tracks and three of four statistics signals. The indexer runs with one worker and a 1 GiB budget. Build RSS is sampled before decoding. Decoded index size counts the retained table allocations.

| Metric | VTR |
|---|---:|
| Generator time (ms) | 1547.20 |
| Generator peak RSS (MiB) | 12.68 |
| Trace size (MiB) | 99.78 |
| Index build time (ms) | 1499.95 |
| Index build peak RSS (MiB) | 411.68 |
| Index size on disk (MiB) | 0.187 |
| Decoded index in memory (MiB) | 305.516 |
| Selected-track load time (ms) | 4255.84 |
| Selected-track load peak RSS (MiB) | 460.71 |

## Interpretation

VTR uses the native C++20 reader and writer in vtr-cpp. FST uses upstream libfst. FTR uses LWTR4SC's standalone upstream writer, bypassing SystemC. VCD uses the included buffered C++ writer and streaming subset reader. FTR reads use the included CBOR/LZ4 subset reader, with stream/time chunk pruning. These read timings compare the named implementations, not inherent format limits. Timed VTR reads and queries explicitly disable whole-section checksum verification; replay validation still checks every decoded observation against the producer. VTR and FST use native signal/time selection; VCD scans from the beginning. FTR and VTR filter attribute values after selecting candidate transactions; no secondary value index is built. The FTR header scan/index is charged on every open. No result asserts asynchronous scaling, four-state/wide-vector performance, recovery, or rich owner/stage/relation navigation in the common-format workloads.
