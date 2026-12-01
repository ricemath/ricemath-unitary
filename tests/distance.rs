//! Replay and route P tests for both unitary distances in f32 and f64.

#[cfg(test)]
mod common;

use ricemath_unitary::distance::{frobenius_distance, phase_invariant_distance};
use ricemath_unitary::gates::{rx, ry, rz};
use ricemath_unitary::{Complex, Error, Float};

fn replay_all<T: Float>() -> [(usize, usize); 2] {
    let r = common::replay::<T, _>("frobenius_distance", |_, i, a| {
        let (u, v) = common::split(a, 2 * i[0] * i[0]);
        frobenius_distance(i[0], &common::cm(u), &common::cm(v)).map(|x| vec![x])
    });
    let s = common::replay::<T, _>("phase_invariant_distance", |_, i, a| {
        let (u, v) = common::split(a, 2 * i[0] * i[0]);
        phase_invariant_distance(i[0], &common::cm(u), &common::cm(v)).map(|x| vec![x])
    });
    [(r.rows, r.error_rows), (s.rows, s.error_rows)]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(17, 4), (17, 4)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(17, 4), (17, 4)]);
}

fn distances<T: Float>(d: usize, u: &[Complex<T>], v: &[Complex<T>]) -> [T; 2] {
    [
        frobenius_distance(d, u, v).unwrap(),
        phase_invariant_distance(d, u, v).unwrap(),
    ]
}

fn identity<T: Float>(d: usize) -> Vec<Complex<T>> {
    (0..d * d)
        .map(|k| {
            if k / d == k % d {
                Complex::one()
            } else {
                Complex::zero()
            }
        })
        .collect()
}

fn metric_properties<T: Float>() {
    let eps = T::EPSILON;
    for d in [1, 2, 4, 8, 16] {
        let u = identity::<T>(d);
        for x in distances(d, &u, &u) {
            assert!(x.abs() <= T::ZERO);
        }
        for g in [0.7, -2.1, 3.0] {
            let w = Complex::cis(T::from_f64(g));
            let v: Vec<_> = u.iter().map(|z| w * *z).collect();
            assert!(phase_invariant_distance(d, &u, &v).unwrap() <= T::from_f64(64.0) * eps);
        }
    }
    let u: Vec<_> = rx(T::from_f64(0.8))
        .unwrap()
        .into_iter()
        .flatten()
        .collect();
    let v: Vec<_> = ry(T::from_f64(-1.2))
        .unwrap()
        .into_iter()
        .flatten()
        .collect();
    let z: Vec<_> = rz(T::from_f64(2.4))
        .unwrap()
        .into_iter()
        .flatten()
        .collect();
    for (a, b, c) in [(&u, &v, &z), (&v, &z, &u), (&z, &u, &v)] {
        let ab = distances(2, a, b);
        let ba = distances(2, b, a);
        let ac = distances(2, a, c);
        let cb = distances(2, c, b);
        assert!(ab[1] <= ab[0] + T::from_f64(16.0) * eps);
        for k in 0..2 {
            assert!((ab[k] - ba[k]).abs() <= T::from_f64(16.0) * eps);
            assert!(ab[k] <= ac[k] + cb[k] + T::from_f64(16.0) * eps);
        }
    }
    // Orthogonal operators exercise the phase choice when the overlap is zero.
    let u = identity::<T>(2);
    let v = [
        Complex::one(),
        Complex::zero(),
        Complex::zero(),
        -Complex::one(),
    ];
    for x in distances(2, &u, &v) {
        assert!((x - T::TWO).abs() <= T::from_f64(16.0) * eps);
    }
    let opposite: Vec<_> = u.iter().map(|z| -*z).collect();
    let pair = distances(2, &u, &opposite);
    assert!((pair[0] - T::TWO * T::TWO.sqrt()).abs() <= T::from_f64(16.0) * eps);
    assert!(pair[1].abs() <= T::ZERO);
}

fn small_rotations<T: Float>() {
    let u = identity::<T>(2);
    for angle in [0.5, 1e-6] {
        let t = T::from_f64(angle);
        let v: Vec<_> = rz(t).unwrap().into_iter().flatten().collect();
        let want = T::TWO * T::TWO.sqrt() * (t / T::from_f64(4.0)).sin();
        for x in distances(2, &u, &v) {
            assert!((x - want).abs() <= T::from_f64(64.0) * T::EPSILON * want);
        }
    }
}

fn invalid_inputs<T: Float>() {
    let u = identity::<T>(2);
    let mut bad = u.clone();
    bad[0] = Complex::new(T::NAN, T::ZERO);
    for (d, a, b, name) in [
        (0, &bad[..], &bad[..], "d"),
        (17, &u[..], &u[..], "d"),
        (2, &bad[..], &bad[..], "u"),
        (2, &u[..], &bad[..], "v"),
        (2, &u[..3], &u[..], "u"),
        (2, &u[..], &u[..3], "v"),
    ] {
        for result in [
            frobenius_distance(d, a, b),
            phase_invariant_distance(d, a, b),
        ] {
            assert!(matches!(result, Err(Error::InvalidInput { name: n, .. }) if n == name));
        }
    }
    for value in [T::INFINITY, T::from_f64(2.0)] {
        bad[0] = Complex::real(value);
        for result in [
            frobenius_distance(2, &bad, &u),
            phase_invariant_distance(2, &bad, &u),
        ] {
            assert!(matches!(result, Err(Error::InvalidInput { name: "u", .. })));
        }
        for result in [
            frobenius_distance(2, &u, &bad),
            phase_invariant_distance(2, &u, &bad),
        ] {
            assert!(matches!(result, Err(Error::InvalidInput { name: "v", .. })));
        }
    }
}

#[test]
fn properties_f64() {
    metric_properties::<f64>();
    small_rotations::<f64>();
    invalid_inputs::<f64>();
}

#[test]
fn properties_f32() {
    metric_properties::<f32>();
    small_rotations::<f32>();
    invalid_inputs::<f32>();
}

#[test]
fn f32_agrees_with_f64() {
    for (a, b) in [(0.8, -1.2), (1e-6, 0.0), (0.0, 0.0)] {
        let u: Vec<_> = rx(a).unwrap().into_iter().flatten().collect();
        let v: Vec<_> = ry(b).unwrap().into_iter().flatten().collect();
        let uf: Vec<_> = rx(f32::from_f64(a))
            .unwrap()
            .into_iter()
            .flatten()
            .collect();
        let vf: Vec<_> = ry(f32::from_f64(b))
            .unwrap()
            .into_iter()
            .flatten()
            .collect();
        for (x, y) in distances(2, &u, &v).into_iter().zip(distances(2, &uf, &vf)) {
            assert!((x - f64::from(y)).abs() <= 256.0 * f64::from(f32::EPSILON));
        }
    }
}
