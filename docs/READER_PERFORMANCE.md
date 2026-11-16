# Reader performance

The reader retains validated block directories, filters candidate blocks before
decompression, and validates nonmatching argument rows without retaining their
decoded values. Owners with child locators enter the bounded owner cache before
transaction callbacks. Expansion shares decompressed located pages through a
separate 8 MiB FIFO cache. These optimizations use the existing VTR layout;
they do not retain an unbounded decoded copy of the trace. See
[query and lifetime semantics](TRANSACTIONS.md#7-queries-validation-and-lifetime).

## GPU instruction loading

Measured on macOS arm64 on October 31, 2026, with optimized native builds.
The baseline is `2b144b5`. The recording contains 121,744,801 bytes, 3,314
transaction blocks, 2,910,486 owners, and 2,910,473 relations. Each selected SIMD
slot contains 11,364 instructions; 1,044 owners reference located children.
The OS file cache is warm, and the first load uses a fresh reader cache.

| Operation | Baseline | Optimized |
|---|---:|---:|
| Volna slot 0 complete track load | 10,005.9 ms | 449.5 ms |
| Volna slot 1 complete track load | 10,660.4 ms | 447.3 ms |
| Rust generator-filtered owner query, slot 0 | 994.3 ms | 222.0 ms |
| Rust relation scan with incident-edge filtering | 1,065.7 ms | 77.5 ms |
| C++ generator-filtered owner query, slot 0 | 615.5 ms | 160.3 ms |
| C++ owner query with nested expansion | 1,675.8 ms | 267.1 ms |
| C++ relation scan | 626.1 ms | 48.7 ms |

C++ optimized figures are medians of three fresh-reader runs. Reader phases
exclude viewer conversion and indexing; the Volna figures include them. Both
slots' selective results match full-scan decoding for identity, classification,
timestamps, payload bytes, attributes, embedded detail, and locators. Expansion
retains 69 located pages using 3,173,159 bytes, below its configured limit.

## Default benchmark validation

The full default comparison suite passes before and after optimization on
Linux aarch64, using the same container image, compiler, CPU affinity 0,
three repetitions, scale divisor 1, and format-order seed. All independent
producer replays and file sizes match exactly for every backend. The generated
[default report](../benchmarks/report.md) contains every measured metric.

A separate seven-pair comparison runs the original and optimized binaries in
shuffled order on the same CPU, with complete default workloads and all query
probes. Changes below are candidate / baseline minus one.

| Workload | Write time | Full read time |
|---|---:|---:|
| core | +0.1% | +1.0% |
| soc | −0.3% | +1.1% |
| idle | +3.3% | −1.4% |
| requests | −2.0% | −4.4% |
| many-generators | −1.0% | −7.4% |
| mixed | −0.2% | −2.2% |

Query medians in the paired run range from −15.0% to +4.2%; query p95 changes
range from −33.4% to +2.2%. Both the original baseline and the optimized reader
show occasional process RSS jumps. Linux memory diagnostics identify 2 MiB
anonymous huge pages as a source of that variation; a single maximum is not
evidence of an equivalent increase in retained reader data. The intentional
retained-memory costs are block directories, bounded owner storage, and the
explicitly configured located-page cache. Owner charges include vector capacity
and recursively owned attribute buffers.

The common-format benchmarks do not exercise rich owner expansion or embedded
detail. Their near-neutral timings complement the GPU workload rather than
measuring the same access pattern.

Validation also includes all 40 native CTest cases, including Rust/C++
interoperability, the full Rust workspace, strict workspace Clippy, and Volna's
default test suite. Regression cases cover nested callbacks, cache eviction and
clearing, disabled caches, payload lifetime, dictionary state after skipped
rows and errors, full-record delivery at decoder boundaries, retained-capacity
admission, and selective results against the full decoder. The C++ allocation
failure sweep covers 19 admission failure points and verifies subsequent
expansion, embedded lookup, cache limits, and clearing.

## Shared-block expansion and page selection

The Rust and C++ readers provide `expand_many` for caller-retained ordinary
owners. Located blocks shared by a batch are decoded once, with exact parent
selection applied before materializing payloads. Volna loads its owners first
and uses this operation to attach located activity. This avoids repeated owner
lookups and repeated traversal of the same argument streams.

Transaction generator queries derive per-page membership from the existing
generator column. Pages without the requested generator need no payload or
embedded-detail decoding. A separate bounded FIFO index avoids decompressing
those pages on later queries. Single-generator blocks bypass this index.
Both general and scalar transaction pages keep their existing wire layout.
Scalar queries also avoid reconstructing payload words for unselected rows;
numeric-plane and owner-metadata validation remains unchanged.

On November 16, 2026, an optimized Linux x86-64 build on logical CPU 0 loaded a
276,195,322-byte GPU trace with 608 transaction tracks. One instruction track
contains 19,158 owners, 277,845 embedded stages, and 18,300 located children.
The former per-owner expansion examined 474,461,753 located rows across 108
shared blocks. Its owner query also decoded 9,527 candidate transaction pages;
6,531 contain no records from that generator.

Three loads through one session took 8,108 / 8,039 / 8,007 ms before the change
and 1,041 / 777 / 782 ms afterward. These timings include viewer projection,
relations, parent lookup, and raw track indexing, and exclude session opening
and display preparation. The first load starts with fresh reader caches; the
OS file cache is warm. Serialized transactions, relations, parent locations, and
display labels are byte-identical across all six results: 44,230,342 bytes,
SHA-256 `ad42355f9d4f61ea8e60b43880696b7dcdd31634973b4c9b0811578e417fa8ea`.

The native C++ owner/located-child read and serialization took 10.68 s before
and 0.79 s afterward. Its 7,160,461-byte output is also byte-identical. These are
single-run phase measurements, separate from the complete Volna load above.

Four isolated full default suites alternate baseline and candidate binaries on
the same Intel Core Ultra 7 265K, logical CPU 0, with three repetitions per suite,
default workload sizes, and the same format-order seed. Every producer digest
and exact file size matches. The [complete comparison](../benchmarks/reader-regression/comparison.json)
retains every reported metric for every workload and format, build provenance,
producer costs, and a cell-by-cell comparison with the previous committed report.
That historical report used a different AArch64 host; the fresh paired runs
provide the comparable timing baseline.

Across the VTR workloads, aggregate write-time changes range from −3.3% to +2.3%
and full-read changes from −2.5% to +4.6%. Whole-trace transaction search medians
improve by 2.2–8.6%. Apparent short-query and read increases were investigated
with additional shuffled pairs rather than accepted from suite extrema:

| Follow-up | Pairs | Median time change |
|---|---:|---:|
| Core bounded waveform search | 30 | +1.3% |
| Core whole-trace waveform search | 30 | −0.2% |
| Core waveform point query | 30 | −0.3% |
| Requests full read | 10 | −2.8% |
| Mixed full read | 10 | −0.5% |
| GPU payload, fixed batches, full read | 10 | +0.8% |
| GPU payload, Zstandard, large batches, full read | 10 | +0.1% |

The [waveform](../benchmarks/reader-regression/wave-pairs.json),
[full-read](../benchmarks/reader-regression/read-pairs.json), and
[transaction-query](../benchmarks/reader-regression/query-pairs.json) observations
retain the individual measurements. Core waveform p95 changes in the 30-pair
follow-up range from +0.03% to +3.9%. These checks reproduce no unintended
regression. The intentional memory addition is the independently bounded
page-membership index; it does not retain decoded transactions.

Validation passes all 192 VTR Rust tests, 1,162 default Volna workspace tests,
41 native CTest cases including interoperability, strict Clippy in both
workspaces, and the benchmark runner tests. Behavioral cases cover generator
selection inside scalar pages, repeated owners and child occurrences, cache
eviction and clearing, disabled caches, nested queries and cancellation,
missing blocks, foreign owners, and retained payloads after reader destruction.
The C++ selection-cache failure sweep verifies reader reuse after 43 allocation
failure points.

## Bulk parent and endpoint resolution

Resource rows can have a different parent on every row. In the same
276,195,322-byte trace, `root.system.Shader.CUs0.SIMD0.VALU` contains 95,574
located stages and 95,574 distinct instruction parents. Reading its stages takes
about 21 ms; resolving each parent separately repeatedly decompresses overlapping
owner pages and walks their attribute and argument streams.

Volna resolves the whole reference set through `summaries`, including embedded
relation endpoints and their runtime owners. The Rust and C++ readers share
candidate-page work across each caller batch and expose complete records through
`lookup_many`. Summaries retain payload and attributes without reconstructing
embedded activity. General-page ID membership is checked before argument
decoding. Checksum verification is remembered per immutable section; full
validation still forces checksums and checks every column. Unchecked reads avoid
verification bookkeeping. Scalar pages validate their identity and classification
in an outlined visitor, keeping general-record activity checks outside the
numeric loop.

The following optimized native measurements use the same Intel Core Ultra 7
265K, logical CPU 0, and warm OS file cache. Every candidate load opens a fresh
session; timing covers complete track loading and indexing, excluding session
opening and subsequent display preparation. Candidate entries are medians of
three loads; baseline entries are individual loads through the original reader.
All six serialized outputs match exactly for transactions, relations, parent
locations, and display labels.

| Track | Rows | Baseline (ms) | Bulk resolution (ms) |
|---|---:|---:|---:|
| SIMD0.VALU | 95,574 | 22,458.2 | 979.3 |
| SIMD0.slot0.instructions | 19,158 | 8,058.2 | 949.0 |
| SMEM | 316 | 272.5 | 160.4 |
| SALU0 | 15,541 | 3,863.9 | 586.6 |
| VMEM | 632 | 579.2 | 163.0 |
| 150,000-edge fixture | 50,000 | 4,099.1 | 122.9 |

The relation fixture has 50,000 rows, 150,000 edges, and both ordinary and
embedded external endpoints, including repeated edges. C++ resolution and
metadata/payload serialization of the real track's 95,574 parents takes
100,311.0 ms before batching and 718.4 ms afterward. Its 8,577,837-byte
output also matches exactly. All output digests, timings, and benchmark metrics
are retained in the [bulk-resolution evidence](../benchmarks/reader-regression/bulk-resolution.json).

The full default suite compares all 28 workload/format combinations and all
694 reported metric cells with a fresh comparable baseline; it also records
all 694 cells from the historical committed report. Producer digests and exact
file sizes match. VTR write-time changes range from -2.2% to +2.8%
and full-read changes from -5.4% to +3.2%. Sixteen shuffled paired
runs investigate read and query differences; thirty-pair follow-ups cover
short-query tails. Whole-trace search over many generators improves by
18.8% at the median and 17.4% at p95. Waveform and short-query
variations are reported in the evidence, including microsecond-scale tail
variation; these checks reveal no material regression in the other workloads.
The [default report](../benchmarks/report.md) contains the final candidate suite.

Validation includes 193 VTR Rust tests, 1,162 default Volna tests, all eight
normally ignored Release scale/rendering tests, 41 native/interoperability CTest
cases, benchmark-runner tests, and strict Clippy in both workspaces. The large
pipeline check uses `VOLNA_OBJECT_MIB=2048` to admit its 843 MiB generator;
500,000 rows load in 2.06 s and layout/paint takes 0.42–2.96 ms across the tested
views. Mixed lookup cases cover scalar and general payloads, clocks, per-callsite
logs, embedded and located records, repeated requests, missing IDs, cancellation,
nested lookup, and retention after reader closure. Malformed scalar identity,
parent, status, and span values fail before reaching query visitors.

## Shared validation and record delivery

Ordinary scalar queries and bulk ID resolution use the same page validator for
ID ordering, aggregate bounds, and cancellation. C++ general and scalar readers
share one identity/classification predicate; interval and representation checks
remain with their respective decoders. Lookup visits requested occurrences
directly, including embedded records, without temporary per-owner record lists.

A comparison against the preceding optimized reader runs all 28 default
workload/format combinations and checks every reported metric. Producer digests
and exact file sizes match. Sixteen paired query/read runs keep median changes
within 0.9%. All six real/synthetic track outputs remain byte-identical. Fresh
reader/session medians on logical CPU 0 with a warm OS cache are:

| Track | Before (ms) | Shared validation (ms) |
|---|---:|---:|
| SIMD0.VALU | 988.2 | 995.8 |
| SIMD0.slot0.instructions | 976.4 | 954.9 |
| SMEM | 160.9 | 160.8 |
| SALU0 | 585.6 | 587.3 |
| VMEM | 161.6 | 163.8 |
| 150,000-edge fixture | 118.5 | 116.4 |

The `reader_refactoring` section of the [evidence](../benchmarks/reader-regression/bulk-resolution.json)
retains all metric comparisons and checks. Validation passes 193 VTR Rust tests,
1,162 default Volna tests, all 41 native/interoperability tests, the benchmark
runner tests, and strict Clippy in both workspaces. The Release application is
rebuilt. The [default report](../benchmarks/report.md) contains this candidate run.
