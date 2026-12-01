//! Replay and route P checks for the Makhlin local invariants.

#[cfg(test)]
mod common;

use ricemath_unitary::gates::{canonical_gate, kron, u3};
use ricemath_unitary::invariants::{makhlin_from_weyl, makhlin_invariants};
use ricemath_unitary::{Complex, Error, Float, Mat4};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("makhlin_invariants", |_, _, a| {
        makhlin_invariants(&common::m4(a)).map(|g| g.to_vec())
    });
    assert_eq!((r.rows, r.error_rows), (21, 2));
    let r = common::replay::<T, _>("makhlin_from_weyl", |_, _, a| {
        makhlin_from_weyl([a[0], a[1], a[2]]).map(|g| g.to_vec())
    });
    assert_eq!((r.rows, r.error_rows), (9, 3));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

fn agree<T: Float>(a: [T; 3], b: [T; 3], factor: usize) {
    for (x, y) in a.into_iter().zip(b) {
        assert!(
            common::within(
                (x - y).abs().to_f64(),
                (T::from_usize(factor) * T::EPSILON).to_f64()
            ),
            "{a:?} != {b:?}"
        );
    }
}

fn permutation<T: Float>(columns: [usize; 4]) -> Mat4<T> {
    let mut u = [[Complex::zero(); 4]; 4];
    for (row, col) in u.iter_mut().zip(columns) {
        row[col] = Complex::one();
    }
    u
}

fn points<T: Float>() -> [[T; 3]; 5] {
    [
        [T::ZERO; 3],
        [T::FRAC_PI_4, T::ZERO, T::ZERO],
        [T::FRAC_PI_4; 3],
        [T::from_f64(0.6), T::from_f64(0.3), T::from_f64(-0.2)],
        [T::from_f64(0.4), T::from_f64(0.4), T::from_f64(1e-7)],
    ]
}

fn named_gates<T: Float>() {
    for (columns, expected) in [
        ([0, 1, 2, 3], [1.0, 0.0, 3.0]),
        ([0, 1, 3, 2], [0.0, 0.0, 1.0]),
        ([0, 2, 1, 3], [-1.0, 0.0, -3.0]),
    ] {
        agree(
            makhlin_invariants(&permutation::<T>(columns)).unwrap(),
            expected.map(T::from_f64),
            64,
        );
    }
}

fn canonical_agreement<T: Float>() {
    for c in points::<T>() {
        let u = canonical_gate(c[0], c[1], c[2]).unwrap();
        agree(
            makhlin_invariants(&u).unwrap(),
            makhlin_from_weyl(c).unwrap(),
            64,
        );
    }
}

fn local_equivalence<T: Float>() {
    let factor = |t, p, l| u3(T::from_f64(t), T::from_f64(p), T::from_f64(l)).unwrap();
    let left = kron(&factor(0.4, -0.7, 1.2), &factor(1.3, 0.2, -0.6)).unwrap();
    let right = kron(&factor(-0.8, 1.1, 0.3), &factor(2.0, -0.4, 0.9)).unwrap();
    for c in points::<T>().into_iter().skip(2) {
        let u = canonical_gate(c[0], c[1], c[2]).unwrap();
        let transformed = common::mul4(&common::mul4(&left, &u), &right);
        agree(
            makhlin_invariants(&transformed).unwrap(),
            makhlin_invariants(&u).unwrap(),
            256,
        );
    }
}

fn invalid_inputs<T: Float>() {
    for value in [T::NAN, T::INFINITY, -T::INFINITY] {
        let mut u = permutation::<T>([0, 1, 2, 3]);
        u[1][2].im = value;
        assert!(matches!(
            makhlin_invariants(&u),
            Err(Error::InvalidInput { name: "u", .. })
        ));
        for index in 0..3 {
            let mut c = [T::ZERO; 3];
            c[index] = value;
            assert!(matches!(
                makhlin_from_weyl(c),
                Err(Error::InvalidInput { name: "c", .. })
            ));
        }
    }
    assert!(matches!(
        makhlin_invariants(&[[Complex::<T>::zero(); 4]; 4]),
        Err(Error::InvalidInput { name: "u", .. })
    ));
}

#[test]
fn named_gate_values() {
    named_gates::<f64>();
    named_gates::<f32>();
}

#[test]
fn canonical_and_coordinate_invariants_agree() {
    canonical_agreement::<f64>();
    canonical_agreement::<f32>();
}

#[test]
fn local_factors_preserve_invariants() {
    local_equivalence::<f64>();
    local_equivalence::<f32>();
}

#[test]
fn invalid_inputs_name_the_argument() {
    invalid_inputs::<f64>();
    invalid_inputs::<f32>();
}

#[test]
fn precisions_agree() {
    for c in points::<f32>() {
        let wide_c = c.map(f64::from);
        let u = canonical_gate(c[0], c[1], c[2]).unwrap();
        let wide_u = u.map(|row| row.map(|z| Complex::new(f64::from(z.re), f64::from(z.im))));
        for (narrow, wide) in [
            (
                makhlin_from_weyl(c).unwrap(),
                makhlin_from_weyl(wide_c).unwrap(),
            ),
            (
                makhlin_invariants(&u).unwrap(),
                makhlin_invariants(&wide_u).unwrap(),
            ),
        ] {
            for (a, b) in narrow.into_iter().zip(wide) {
                assert!(common::within(
                    (f64::from(a) - b).abs(),
                    256.0 * f64::from(f32::EPSILON)
                ));
            }
        }
    }
}
