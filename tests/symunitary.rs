//! Tests of the eigen decomposition of a symmetric unitary matrix (seed): the replay of every
//! fixture row with the routes O and X, and the route P properties.

#[cfg(test)]
mod common;

use common::Table;
use ricemath_unitary::symunitary::symmetric_unitary_eigen;
use ricemath_unitary::{Complex, Error, Float, Mat4};

fn replay_all<T: Float>() -> (usize, usize) {
    let r = common::replay::<T, _>("symmetric_unitary_eigen", |_, _, a| {
        symmetric_unitary_eigen(&common::m4(a)).map(|e| e.phases.to_vec())
    });
    (r.rows, r.error_rows)
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), (15, 3));
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), (15, 3));
}

/// `O diag(e^(i phases)) O^T`.
fn rebuild<T: Float>(o: &[[T; 4]; 4], phases: &[T; 4]) -> Mat4<T> {
    let mut m = [[Complex::zero(); 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            for k in 0..4 {
                m[i][j] = m[i][j] + Complex::cis(phases[k]).scale(o[i][k] * o[j][k]);
            }
        }
    }
    m
}

/// Route P: for every value row, `O` is orthogonal with `det O = 1` (within `64 eps`), and
/// `O diag(e^(i phi)) O^T` is within `64 eps + 2 defect(m)` of the input (the decomposition
/// is that of the polar factor, which is within the defect of the input).
fn rows_rebuild<T: Float>() -> usize {
    let t = Table::read::<T>();
    let (f, e, ca) = (t.col("function"), t.col("error"), t.col("args"));
    let eps = common::eps::<T>();
    let mut n = 0;
    for r in t
        .rows
        .iter()
        .filter(|r| r[f] == "symmetric_unitary_eigen" && r[e] == "-")
    {
        let m = common::m4(&common::args::<T>(&r[ca]));
        let d = symmetric_unitary_eigen(&m).unwrap();
        let mut gram: f64 = 0.0;
        for i in 0..4 {
            for j in 0..4 {
                let s: f64 = (0..4).map(|k| (d.o[k][i] * d.o[k][j]).to_f64()).sum();
                gram = gram.max((s - if i == j { 1.0 } else { 0.0 }).abs());
            }
        }
        assert!(gram < 64.0 * eps, "{r:?}");
        let back = rebuild(&d.o, &d.phases);
        let bound = 64.0 * eps + 2.0 * common::defect4(&m);
        assert!(common::max_diff4(&back, &m) < bound, "{r:?}");
        assert!(d.phases.windows(2).all(|w| w[0] <= w[1]));
        n += 1;
    }
    n
}

#[test]
fn decomposition_rebuilds_the_input() {
    assert_eq!(rows_rebuild::<f64>(), 12);
    assert_eq!(rows_rebuild::<f32>(), 12);
}

#[test]
fn a_matrix_that_is_not_symmetric_is_refused() {
    let mut m = [[Complex::<f64>::zero(); 4]; 4];
    m[0][1] = Complex::one();
    m[1][0] = Complex::new(0.0, 1.0);
    m[2][2] = Complex::one();
    m[3][3] = Complex::one();
    assert!(matches!(
        symmetric_unitary_eigen(&m),
        Err(Error::InvalidInput { name: "m", .. })
    ));
}
