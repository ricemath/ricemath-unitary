//! Tests of the unitarity defect and the trace overlap (seed): the replay of every fixture
//! row with the routes O and X, and the route P properties.

#[cfg(test)]
mod common;

use ricemath_unitary::overlap::{trace_overlap, unitarity_defect};
use ricemath_unitary::{Complex, Error, Float};

fn replay_all<T: Float>() -> [(usize, usize); 2] {
    let a = common::replay::<T, _>("unitarity_defect", |_, i, a| {
        unitarity_defect(i[0], &common::cm(a)).map(|v| vec![v])
    });
    let b = common::replay::<T, _>("trace_overlap", |_, i, a| {
        let (u, v) = common::split(a, 2 * i[0] * i[0]);
        trace_overlap(i[0], &common::cm(u), &common::cm(v)).map(|t| vec![t.re, t.im])
    });
    [(a.rows, a.error_rows), (b.rows, b.error_rows)]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(11, 4), (17, 4)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(11, 4), (17, 4)]);
}

/// Route P: `Tr(U^dagger V) = conj(Tr(V^dagger U))`; `|Tr(U^dagger U)| = d` for an exact
/// unitary; a global phase moves into the overlap.
#[test]
fn overlap_symmetry_and_phase() {
    let h = 0.5_f64.sqrt();
    let had = [
        Complex::real(h),
        Complex::real(h),
        Complex::real(h),
        Complex::real(-h),
    ];
    let s = [
        Complex::one(),
        Complex::zero(),
        Complex::zero(),
        Complex::new(0.0, 1.0),
    ];
    let t1 = trace_overlap(2, &had, &s).unwrap();
    let t2 = trace_overlap(2, &s, &had).unwrap();
    assert!((t1 - t2.conj()).abs() < 4.0 * f64::EPSILON);
    let w = Complex::cis(0.7);
    let ws: Vec<Complex<f64>> = s.iter().map(|z| w * *z).collect();
    let t = trace_overlap(2, &s, &ws).unwrap();
    assert!((t - w.scale(2.0)).abs() < 8.0 * f64::EPSILON);
    assert!(unitarity_defect(2, &s).unwrap() <= 0.0);
    assert!(matches!(
        trace_overlap(17, &s, &s),
        Err(Error::InvalidInput { name: "d", .. })
    ));
}
