# Batch benchmarks

Measured on 2026-12-14 with the `simd` feature and the AVX2 kernel.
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

| Function | Type | Elements | Scalar loop (us) | Scalar batch (us) | SIMD batch (us) |
|---|---|---:|---:|---:|---:|
| frobenius_distance | f32 | 64 | 9.051 | 11.076 | 11.418 |
| trace_overlap | f32 | 64 | 9.904 | 10.367 | 11.324 |
| kron | f32 | 64 | 3.441 | 3.767 | 6.638 |
| frobenius_distance | f32 | 1000 | 125.069 | 133.457 | 148.932 |
| trace_overlap | f32 | 1000 | 118.448 | 149.758 | 147.050 |
| kron | f32 | 1000 | 46.568 | 61.073 | 108.647 |
| frobenius_distance | f32 | 100000 | 16361.856 | 16379.234 | 13213.316 |
| trace_overlap | f32 | 100000 | 11659.401 | 14728.632 | 16977.211 |
| kron | f32 | 100000 | 5293.146 | 5904.386 | 11304.611 |
| frobenius_distance | f64 | 64 | 9.521 | 10.704 | 9.320 |
| trace_overlap | f64 | 64 | 10.560 | 10.067 | 11.911 |
| kron | f64 | 64 | 6.511 | 7.020 | 10.359 |
| frobenius_distance | f64 | 1000 | 150.553 | 132.135 | 123.569 |
| trace_overlap | f64 | 1000 | 118.185 | 133.134 | 127.526 |
| kron | f64 | 1000 | 68.793 | 88.169 | 134.854 |
| frobenius_distance | f64 | 100000 | 16446.815 | 16644.713 | 12031.038 |
| trace_overlap | f64 | 100000 | 17542.019 | 17233.391 | 18918.819 |
| kron | f64 | 100000 | 10235.094 | 10993.354 | 18735.283 |

Cause and result. The only AVX2 kernel was `kron`. It ran once per element: each call checked
the inputs, copied them into arrays, called a small function with one intrinsic and copied the
result back through memory. That cost more than the four complex products it saved (cause b and c
of the task text). The table above shows it: at 1000 elements the SIMD batch took 108.6 us against
61.1 us for f32 and 134.9 us against 88.2 us for f64 (scalar batch). A second try was not made.
The AVX2 path is therefore removed. The distance and overlap batches never had an AVX2 kernel; their
differences in the table are noise. No kernel uses AVX2 now, so on x86-64 the feature `simd` runs
the scalar kernel, `batch_kernel()` returns `"scalar"`, and the "after" times equal the scalar
batch column. Only the NEON kernels remain. The new run of this table was not made in this change;
the "before" table is the measured evidence.
Load, clock changes and memory traffic can change these measurements.
The kernels preserve the same bits as the scalar functions.
The batch tests check that property. These timings do not prove it.

To check the table format and README instructions without measuring:

```sh
nice -n 10 cargo test --offline --locked -j 2 --bench batch
```
