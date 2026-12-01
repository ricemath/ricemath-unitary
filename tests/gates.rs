//! Tests of the gate matrices (seed): the replay of every fixture row with the routes O and
//! X, and the route P properties.

#[cfg(test)]
mod common;

use ricemath_unitary::gates::{canonical_gate, kron, rx, ry, rz, u3};
use ricemath_unitary::{Complex, Float};

fn replay_all<T: Float>() -> [(usize, usize); 6] {
    let r = [
        common::replay::<T, _>("rx", |_, _, a| rx(a[0]).map(|m| common::flat2(&m))),
        common::replay::<T, _>("ry", |_, _, a| ry(a[0]).map(|m| common::flat2(&m))),
        common::replay::<T, _>("rz", |_, _, a| rz(a[0]).map(|m| common::flat2(&m))),
        common::replay::<T, _>("u3", |_, _, a| {
            u3(a[0], a[1], a[2]).map(|m| common::flat2(&m))
        }),
        common::replay::<T, _>("canonical_gate", |_, _, a| {
            canonical_gate(a[0], a[1], a[2]).map(|m| common::flat4(&m))
        }),
        common::replay::<T, _>("kron", |_, _, a| {
            let (x, y) = common::split(a, 8);
            kron(&common::m2(x), &common::m2(y)).map(|m| common::flat4(&m))
        }),
    ];
    r.map(|x| (x.rows, x.error_rows))
}

#[test]
fn replay_f64() {
    assert_eq!(
        replay_all::<f64>(),
        [(10, 2), (10, 2), (10, 2), (9, 3), (9, 3), (7, 2)]
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        replay_all::<f32>(),
        [(10, 2), (10, 2), (10, 2), (9, 3), (9, 3), (7, 2)]
    );
}

/// Route P: `U3(theta, phi, lambda) = e^(i (phi + lambda)/2) Rz(phi) Ry(theta) Rz(lambda)`;
/// `Rx(t) = Rz(-pi/2) Ry(t) Rz(pi/2)`.
#[test]
fn u3_and_rotations_agree() {
    for (t, p, l) in [(0.4_f64, -1.1, 2.3), (2.9, 0.7, 0.2), (1e-3, 3.0, -3.0)] {
        let m = common::mul2(
            &rz(p).unwrap(),
            &common::mul2(&ry(t).unwrap(), &rz(l).unwrap()),
        );
        let w = Complex::cis(f64::midpoint(p, l));
        let u = u3(t, p, l).unwrap();
        for i in 0..2 {
            for j in 0..2 {
                assert!((u[i][j] - w * m[i][j]).abs() < 8.0 * f64::EPSILON);
            }
        }
    }
    let h = core::f64::consts::FRAC_PI_2;
    let x = common::mul2(
        &rz(-h).unwrap(),
        &common::mul2(&ry(0.8).unwrap(), &rz(h).unwrap()),
    );
    let want = rx(0.8_f64).unwrap();
    for i in 0..2 {
        for j in 0..2 {
            assert!((x[i][j] - want[i][j]).abs() < 8.0 * f64::EPSILON);
        }
    }
}

/// Route P: canonical gates are unitary, commute and add their coordinates; the Kronecker
/// product keeps the product: `kron(a, b) kron(c, d) = kron(ac, bd)`.
#[test]
fn canonical_group_law_and_kron_products() {
    let a = canonical_gate(0.3_f64, -0.2, 1.1).unwrap();
    let b = canonical_gate(0.25_f64, 0.5, -0.4).unwrap();
    let ab = common::mul4(&a, &b);
    let sum = canonical_gate(0.55_f64, 0.3, 0.7).unwrap();
    assert!(common::max_diff4(&ab, &sum) < 16.0 * f64::EPSILON);
    assert!(common::max_diff4(&ab, &common::mul4(&b, &a)) < 16.0 * f64::EPSILON);
    assert!(common::defect4(&a) < 16.0 * f64::EPSILON);
    let (p, q) = (rx(0.3_f32).unwrap(), u3(1.0_f32, 0.2, -0.7).unwrap());
    let (r, s) = (rz(2.0_f32).unwrap(), ry(-0.4_f32).unwrap());
    let left = common::mul4(&kron(&p, &q).unwrap(), &kron(&r, &s).unwrap());
    let right = kron(&common::mul2(&p, &r), &common::mul2(&q, &s)).unwrap();
    assert!(common::max_diff4(&left, &right) < 16.0 * f64::from(f32::EPSILON));
}
