//! Batch timings and checks for the measured document. No benchmark dependency is needed.

#[cfg(test)]
#[path = "../tests/common/mod.rs"]
mod common;

#[test]
fn measured_table_has_all_cases() {
    let doc = std::fs::read_to_string("docs/benchmarks.md").unwrap();
    assert!(doc.contains(
        "| Function | Type | Elements | Scalar loop (us) | Scalar batch (us) | SIMD batch (us) |"
    ));
    let rows: Vec<_> = doc.lines().filter(|line| line.starts_with("| ")).collect();
    assert_eq!(rows.len(), 19);
    for function in ["frobenius_distance", "trace_overlap", "kron"] {
        for float in ["f32", "f64"] {
            for n in [64, 1_000, 100_000] {
                let prefix = format!("| {function} | {float} | {n} | ");
                let matches: Vec<_> = rows.iter().filter(|r| r.starts_with(&prefix)).collect();
                assert_eq!(matches.len(), 1, "missing or duplicate {prefix}");
                let columns: Vec<_> = matches[0].split('|').map(str::trim).collect();
                assert_eq!(columns.len(), 8);
                for value in &columns[4..7] {
                    let value: f64 = value.parse().unwrap();
                    assert!(value.is_finite() && value > 0.0);
                }
            }
        }
    }
    assert!(doc.contains("cargo test --offline --locked -j 2 --release --bench batch --features simd -- --ignored --nocapture --test-threads=1"));
    assert!(doc.contains("Processor family:") && doc.contains("Compiler:"));
}

#[test]
fn readme_explains_simd_bits() {
    let doc = std::fs::read_to_string("README.md").unwrap();
    assert!(doc.contains("features = [\"simd\"]"));
    assert!(doc.contains("same bits as the scalar functions"));
    assert!(doc.contains("docs/benchmarks.md"));
}

#[cfg(feature = "simd")]
mod measure {
    use core::hint::black_box;
    use core::time::Duration;
    use std::io::{self, Write};
    use std::time::Instant;

    use ricemath_unitary::{
        Complex, Error, Float, batch_kernel, force_scalar_kernel, frobenius_distance,
        frobenius_distance_batch, kron, kron_batch, ry, rz, trace_overlap, trace_overlap_batch,
    };

    // A separate sample repeats whole calls for at least 20 ms; allocations are outside it.
    fn sample(f: &mut impl FnMut()) -> f64 {
        let start = Instant::now();
        let mut repeats = 0_u32;
        loop {
            f();
            repeats += 1;
            if start.elapsed() >= Duration::from_millis(20) {
                return start.elapsed().as_secs_f64() * 1e6 / f64::from(repeats);
            }
        }
    }

    fn time(mut f: impl FnMut()) -> f64 {
        f();
        let a = sample(&mut f);
        let b = sample(&mut f);
        let c = sample(&mut f);
        a.max(b.min(c)).min(b.max(c))
    }

    fn row(name: &str, float: &str, n: usize, mut run: impl FnMut(bool)) -> io::Result<()> {
        force_scalar_kernel(true);
        let scalar = time(|| run(false));
        let batch = time(|| run(true));
        force_scalar_kernel(false);
        let simd = time(|| run(true));
        writeln!(
            io::stdout().lock(),
            "| {name} | {float} | {n} | {scalar:.3} | {batch:.3} | {simd:.3} |"
        )
    }

    fn floats<T: Float>(float: &str) -> Result<(), Box<dyn core::error::Error>> {
        for n in [64, 1_000, 100_000] {
            let a: Vec<_> = (0..n)
                .map(|i| ry(T::from_usize(i % 17) / T::from_f64(32.0)))
                .collect::<Result<_, _>>()?;
            let b: Vec<_> = (0..n)
                .map(|i| rz(T::from_usize(i % 13) / T::from_f64(16.0)))
                .collect::<Result<_, _>>()?;
            let u: Vec<_> = a.iter().flatten().flatten().copied().collect();
            let v: Vec<_> = b.iter().flatten().flatten().copied().collect();
            let mut distances = vec![Ok(T::ZERO); n];
            row("frobenius_distance", float, n, |batch| {
                let (u, v) = (black_box(&u), black_box(&v));
                if batch {
                    assert!(frobenius_distance_batch(2, u, v, &mut distances).is_ok());
                } else {
                    for ((x, y), out) in
                        u.chunks_exact(4).zip(v.chunks_exact(4)).zip(&mut distances)
                    {
                        *out = frobenius_distance(2, x, y);
                    }
                }
                black_box(&distances);
            })?;
            let mut overlaps = vec![Ok(Complex::<T>::zero()); n];
            row("trace_overlap", float, n, |batch| {
                let (u, v) = (black_box(&u), black_box(&v));
                if batch {
                    assert!(trace_overlap_batch(2, u, v, &mut overlaps).is_ok());
                } else {
                    for ((x, y), out) in u.chunks_exact(4).zip(v.chunks_exact(4)).zip(&mut overlaps)
                    {
                        *out = trace_overlap(2, x, y);
                    }
                }
                black_box(&overlaps);
            })?;
            let mut products = vec![
                Err(Error::NoValue {
                    reason: "not measured"
                });
                n
            ];
            row("kron", float, n, |batch| {
                let (a, b) = (black_box(&a), black_box(&b));
                if batch {
                    assert!(kron_batch(a, b, &mut products).is_ok());
                } else {
                    for ((x, y), out) in a.iter().zip(b).zip(&mut products) {
                        *out = kron(x, y);
                    }
                }
                black_box(&products);
            })?;
        }
        Ok(())
    }

    #[test]
    #[ignore = "manual release benchmark; see docs/benchmarks.md"]
    fn benchmark() -> Result<(), Box<dyn core::error::Error>> {
        force_scalar_kernel(false);
        let selected = batch_kernel();
        assert_ne!(
            selected, "scalar",
            "this run requires an available SIMD kernel"
        );
        writeln!(io::stdout().lock(), "Kernel: {selected}")?;
        floats::<f32>("f32")?;
        floats::<f64>("f64")?;
        force_scalar_kernel(false);
        Ok(())
    }
}
