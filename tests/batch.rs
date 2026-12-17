//! Batch functions against the scalar functions: bits, errors and length errors.

#[cfg(test)]
mod common;

use ricemath_unitary::{
    BatchError, Complex, Error, Float, Mat2, Mat4, batch_kernel, frobenius_distance,
    frobenius_distance_batch, kron, kron_batch, trace_overlap, trace_overlap_batch,
};

const COUNTS: [usize; 6] = [0, 1, 63, 64, 65, 200];

type OperatorPair<T> = (usize, Vec<Complex<T>>, Vec<Complex<T>>);

/// Fixture operator pairs of `function`: (d, u, v), error rows included.
fn pairs<T: Float>(function: &str) -> Vec<OperatorPair<T>> {
    let t = common::Table::read::<T>();
    let (cf, ci, ca) = (t.col("function"), t.col("ints"), t.col("args"));
    t.rows
        .iter()
        .filter(|r| r[cf] == function)
        .map(|r| {
            let d = common::ints(&r[ci])[0];
            let all = common::args::<T>(&r[ca]);
            let (u, v) = common::split(&all, 2 * d * d);
            (d, common::cm(u), common::cm(v))
        })
        .collect()
}

fn same_real<T: Float>(a: &Result<T, Error>, b: &Result<T, Error>) -> bool {
    match (a, b) {
        (Ok(x), Ok(y)) => x.to_f64().to_bits() == y.to_f64().to_bits(),
        _ => a == b,
    }
}

fn same_complex<T: Float>(a: &Result<Complex<T>, Error>, b: &Result<Complex<T>, Error>) -> bool {
    match (a, b) {
        (Ok(x), Ok(y)) => {
            x.re.to_f64().to_bits() == y.re.to_f64().to_bits()
                && x.im.to_f64().to_bits() == y.im.to_f64().to_bits()
        }
        _ => a == b,
    }
}

/// A batch of `n` lanes of dimension `d`, cycling through the fixture rows of that dimension.
fn lanes<T: Float>(
    rows: &[OperatorPair<T>],
    d: usize,
    n: usize,
) -> (Vec<Complex<T>>, Vec<Complex<T>>) {
    let w = d * d;
    let same: Vec<_> = rows
        .iter()
        .filter(|r| r.0 == d && r.1.len() == w && r.2.len() == w)
        .collect();
    let (mut u, mut v) = (Vec::new(), Vec::new());
    for k in 0..n {
        let r = &same[k % same.len()];
        u.extend_from_slice(&r.1);
        v.extend_from_slice(&r.2);
    }
    (u, v)
}

fn distance_and_overlap<T: Float>() {
    let fro = pairs::<T>("frobenius_distance");
    let tr = pairs::<T>("trace_overlap");
    for d in [1, 2, 4, 8] {
        for n in COUNTS {
            if [&fro, &tr].iter().any(|s| {
                s.iter()
                    .all(|r| r.0 != d || r.1.len() != d * d || r.2.len() != d * d)
            }) {
                continue;
            }
            let (u, v) = lanes(&fro, d, n);
            let mut out = vec![Ok(T::ZERO); n];
            frobenius_distance_batch(d, &u, &v, &mut out).unwrap();
            for (k, o) in out.iter().enumerate() {
                let w = d * d;
                let want = frobenius_distance(d, &u[k * w..(k + 1) * w], &v[k * w..(k + 1) * w]);
                assert!(same_real(o, &want), "frobenius d={d} n={n} lane={k}");
            }
            let (u, v) = lanes(&tr, d, n);
            let mut out = vec![Ok(Complex::zero()); n];
            trace_overlap_batch(d, &u, &v, &mut out).unwrap();
            for (k, o) in out.iter().enumerate() {
                let w = d * d;
                let want = trace_overlap(d, &u[k * w..(k + 1) * w], &v[k * w..(k + 1) * w]);
                assert!(same_complex(o, &want), "overlap d={d} n={n} lane={k}");
            }
        }
    }
}

#[test]
fn distance_and_overlap_f64() {
    distance_and_overlap::<f64>();
}

#[test]
fn distance_and_overlap_f32() {
    distance_and_overlap::<f32>();
}

fn one_bad_lane<T: Float>() {
    let one = [Complex::<T>::one()];
    for (bad, name) in [(T::NAN, "u"), (T::INFINITY, "u")] {
        let n = 65;
        let u = vec![Complex::<T>::one(); n];
        let mut w = u.clone();
        w[64] = Complex::new(bad, T::ZERO);
        let mut out = vec![Ok(T::ZERO); n];
        frobenius_distance_batch(1, &u, &w, &mut out).unwrap();
        assert!(out[..64].iter().all(|o| *o == Ok(T::ZERO)));
        assert!(
            matches!(out[64], Err(Error::InvalidInput { name: "v", .. })),
            "{name}"
        );
        let mut out = vec![Ok(Complex::zero()); n];
        trace_overlap_batch(1, &w, &u, &mut out).unwrap();
        assert!(out[..64].iter().all(|o| *o == Ok(one[0])));
        assert!(matches!(
            out[64],
            Err(Error::InvalidInput { name: "u", .. })
        ));
    }
    let mut out = vec![Ok(T::ZERO); 3];
    frobenius_distance_batch(0, &[], &[], &mut out).unwrap();
    assert!(
        out.iter()
            .all(|o| matches!(o, Err(Error::InvalidInput { name: "d", .. })))
    );
}

#[test]
fn one_bad_lane_f64() {
    one_bad_lane::<f64>();
}

#[test]
fn one_bad_lane_f32() {
    one_bad_lane::<f32>();
}

fn length_errors<T: Float>() {
    let u = vec![Complex::<T>::one(); 3];
    let mark = Ok(T::from_f64(7.0));
    let mut out = vec![mark; 3];
    let e = frobenius_distance_batch(1, &u[..2], &u, &mut out).unwrap_err();
    assert_eq!(
        e,
        BatchError {
            name: "u",
            expected: 3,
            got: 2
        }
    );
    let e = frobenius_distance_batch(1, &u, &u[..1], &mut out).unwrap_err();
    assert_eq!((e.name, e.expected, e.got), ("v", 3, 1));
    assert!(out.iter().all(|o| *o == mark));
    let mut out = vec![Ok(Complex::real(T::from_f64(7.0))); 3];
    assert!(trace_overlap_batch(1, &u, &u[..2], &mut out).is_err());
    assert!(trace_overlap_batch(1, &u[..2], &u, &mut out).is_err());
    assert!(
        out.iter()
            .all(|o| *o == Ok(Complex::real(T::from_f64(7.0))))
    );
    assert_ne!(e.to_string(), "");
}

#[test]
fn length_errors_f64() {
    length_errors::<f64>();
}

#[test]
fn length_errors_f32() {
    length_errors::<f32>();
}

fn kron_lanes<T: Float>() {
    let t = common::Table::read::<T>();
    let (cf, ca) = (t.col("function"), t.col("args"));
    let rows: Vec<(Mat2<T>, Mat2<T>)> = t
        .rows
        .iter()
        .filter(|r| r[cf] == "kron")
        .map(|r| {
            let all = common::args::<T>(&r[ca]);
            let (a, b) = common::split(&all, 8);
            (common::m2(a), common::m2(b))
        })
        .collect();
    for n in COUNTS {
        let a: Vec<Mat2<T>> = (0..n).map(|k| rows[k % rows.len()].0).collect();
        let b: Vec<Mat2<T>> = (0..n).map(|k| rows[k % rows.len()].1).collect();
        let mut out: Vec<Result<Mat4<T>, Error>> = vec![Err(Error::NoValue { reason: "" }); n];
        kron_batch(&a, &b, &mut out).unwrap();
        for k in 0..n {
            let want = kron(&a[k], &b[k]);
            let (Ok(x), Ok(y)) = (&out[k], &want) else {
                assert_eq!(out[k], want);
                continue;
            };
            assert_eq!(
                common::flat4(x)
                    .iter()
                    .map(|v| v.to_f64().to_bits())
                    .collect::<Vec<_>>(),
                common::flat4(y)
                    .iter()
                    .map(|v| v.to_f64().to_bits())
                    .collect::<Vec<_>>()
            );
        }
    }
    let mut out = vec![Err(Error::NoValue { reason: "" }); 2];
    let a = [rows[0].0; 2];
    assert_eq!(kron_batch(&a[..1], &a, &mut out).unwrap_err().name, "a");
    assert_eq!(kron_batch(&a, &a[..1], &mut out).unwrap_err().name, "b");
}

#[test]
fn kron_lanes_f64() {
    kron_lanes::<f64>();
}

#[test]
fn kron_lanes_f32() {
    kron_lanes::<f32>();
}

#[cfg(not(feature = "simd"))]
#[test]
fn kernel_is_scalar() {
    assert_eq!(batch_kernel(), "scalar");
}

/// Entries that stress the bits: signs, zeros, tiny, huge (overflow) and a bad entry.
fn stress<T: Float>() -> Vec<Mat2<T>> {
    let v = [
        T::ZERO,
        -T::ZERO,
        T::ONE,
        T::from_f64(-1.5),
        T::from_f64(0.1),
        T::from_f64(1e-30),
        T::from_f64(3e38),
        T::from_f64(-2e38),
        T::from_f64(7.25),
        T::ONE + T::EPSILON,
        T::ONE - T::EPSILON,
        T::from_f64(1e-40),
        T::from_f64(2e-308),
        T::from_f64(1e300),
        T::INFINITY,
        -T::INFINITY,
    ];
    (0..65)
        .map(|k| {
            let z = |i: usize| Complex::new(v[(k * 3 + i) % v.len()], v[(k + 5 * i) % v.len()]);
            let mut m = [[z(0), z(1)], [z(2), z(3)]];
            if k % 13 == 12 {
                m[1][0] = Complex::new(T::NAN, T::ONE);
            }
            m
        })
        .collect()
}

fn stress_lanes<T: Float>() {
    let a = stress::<T>();
    let b: Vec<Mat2<T>> = a.iter().rev().copied().collect();
    let mut out = vec![Err(Error::NoValue { reason: "" }); a.len()];
    kron_batch(&a, &b, &mut out).unwrap();
    for k in 0..a.len() {
        let want = kron(&a[k], &b[k]);
        match (&out[k], &want) {
            (Ok(x), Ok(y)) => assert_eq!(
                common::flat4(x)
                    .iter()
                    .map(|v| v.to_f64().to_bits())
                    .collect::<Vec<_>>(),
                common::flat4(y)
                    .iter()
                    .map(|v| v.to_f64().to_bits())
                    .collect::<Vec<_>>()
            ),
            _ => assert_eq!(out[k], want),
        }
    }
}

#[test]
fn stress_lanes_both_floats() {
    stress_lanes::<f64>();
    stress_lanes::<f32>();
}

#[cfg(feature = "simd")]
#[test]
fn kernel_names_and_forced_scalar() {
    use ricemath_unitary::force_scalar_kernel;
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    let expected = if std::arch::is_x86_feature_detected!("avx2") {
        "avx2"
    } else {
        "scalar"
    };
    #[cfg(target_arch = "aarch64")]
    let expected = "neon";
    #[cfg(not(any(target_arch = "aarch64", all(target_arch = "x86_64", feature = "std"))))]
    let expected = "scalar";
    force_scalar_kernel(false);
    assert_eq!(batch_kernel(), expected);
    force_scalar_kernel(true);
    assert_eq!(batch_kernel(), "scalar");
    kron_lanes::<f64>();
    kron_lanes::<f32>();
    stress_lanes::<f64>();
    stress_lanes::<f32>();
    force_scalar_kernel(false);
}
