# Batch benchmarks

Measured on 2026-12-27 with the `simd` feature (x86-64 with AVX2; no AVX2 kernel is kept).
Processor family: Intel Xeon E5 v4 (Broadwell), x86-64, AVX2.
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25).
The release profile uses its default settings. No extra target flags are set.

Run from the repository root:

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --bench batch --features simd -- --ignored --nocapture --test-threads=1
```

The program has no new dependency. It requires an available SIMD kernel.
It prints the selected kernel and the table rows. On ARM64 it measures NEON.
This table contains native AVX2 measurements. NEON was not measured.

Each value is microseconds per call over all elements in the row.
Each call writes one result per element. All inputs are valid.
The distance and overlap inputs are 2 by 2 operators.
The Kronecker product takes two 2 by 2 operators per element.
The inputs cycle through Ry and Rz angles to avoid one repeated operator.
Input generation and output allocation are outside the timer.
Each path runs once to warm up. Each sample repeats calls for at least 20 ms.
The value is the median of three samples. Inputs and outputs use `black_box`.
The scalar loop calls the scalar function once per element.
The scalar batch forces the scalar kernel. The SIMD batch clears that override.
The override changes outside the timer. All three paths use the same output buffer.

| Function | Type | Elements | Scalar loop (us) | Scalar batch (us) | SIMD batch (us) | SIMD batch before (us) |
|---|---|---:|---:|---:|---:|---:|
| frobenius_distance | f32 | 64 | 8.821 | 9.083 | 8.506 | 11.418 |
| trace_overlap | f32 | 64 | 9.460 | 8.554 | 9.470 | 11.324 |
| kron | f32 | 64 | 2.337 | 2.805 | 2.828 | 6.638 |
| frobenius_distance | f32 | 1000 | 114.842 | 125.238 | 125.016 | 148.932 |
| trace_overlap | f32 | 1000 | 114.700 | 132.770 | 134.393 | 147.050 |
| kron | f32 | 1000 | 34.566 | 41.731 | 43.985 | 108.647 |
| frobenius_distance | f32 | 100000 | 11110.751 | 11942.543 | 12234.198 | 13213.316 |
| trace_overlap | f32 | 100000 | 11034.189 | 12121.446 | 12008.716 | 16977.211 |
| kron | f32 | 100000 | 3886.954 | 4759.288 | 4882.711 | 11304.611 |
| frobenius_distance | f64 | 64 | 8.340 | 8.656 | 9.298 | 9.320 |
| trace_overlap | f64 | 64 | 9.243 | 9.532 | 9.392 | 11.911 |
| kron | f64 | 64 | 4.122 | 4.210 | 4.252 | 10.359 |
| frobenius_distance | f64 | 1000 | 141.613 | 150.302 | 148.337 | 123.569 |
| trace_overlap | f64 | 1000 | 145.587 | 148.479 | 151.300 | 127.526 |
| kron | f64 | 1000 | 62.664 | 62.032 | 64.779 | 134.854 |
| frobenius_distance | f64 | 100000 | 13204.584 | 15065.449 | 15144.469 | 12031.038 |
| trace_overlap | f64 | 100000 | 13868.195 | 14085.923 | 12839.873 | 18918.819 |
| kron | f64 | 100000 | 8016.427 | 7775.920 | 8002.352 | 18735.283 |

The table is a new run with the same command: the value is the median of five runs, each run with the three paths in turn.
The last column is the SIMD column of the run of 2026-12-14. The machine is shared, so times vary by 10% or more between runs.

Cause: only `kron` had an AVX2 kernel. The distance and overlap batches never had one, so their SIMD and scalar columns run the same code and differ only by noise.
The `kron` kernel did the arithmetic of 16 complex products (a few vector instructions) but paid for each element in a `Result`, a finite check on each entry, arrays for the result and a scatter of each lane into the 4 by 4 output (causes a and c of the task).
The work for each element is too small to repay this, so the kernel was 1.3 to 2.3 times slower than the scalar batch at 1000 elements (cause c).
It had no repair that wins, so its AVX2 path is removed: no kernel keeps an AVX2 path on x86-64, and `kron_batch` runs the scalar function.
`batch_kernel()` still reports `"avx2"` on a processor with AVX2 (it names the processor check, not a faster path). The NEON kernel was not measured here and is unchanged.
The kernels preserve the same bits as the scalar functions.
The batch tests check that property. These timings do not prove it.

To check the table format and README instructions without measuring:

```sh
nice -n 10 cargo test --offline --locked -j 2 --bench batch
```
