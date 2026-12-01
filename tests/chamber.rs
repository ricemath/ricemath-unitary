//! Tests of the reduction to the Weyl chamber (seed): the replay of every fixture row with
//! the routes O and X, and the route P properties, among them the gate identity of each
//! reduction step (the module doc of `chamber`), which the KAK row uses.

#[cfg(test)]
mod common;

use ricemath_unitary::chamber::weyl_chamber;
use ricemath_unitary::gates::{canonical_gate, kron, rx, ry, rz};
use ricemath_unitary::{ChamberMove, Complex, Float, Mat2, Mat4};

fn replay_all<T: Float>() -> (usize, usize) {
    let r = common::replay::<T, _>("weyl_chamber", |_, _, a| {
        weyl_chamber([a[0], a[1], a[2], a[3]]).map(|c| c.c.to_vec())
    });
    (r.rows, r.error_rows)
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), (12, 2));
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), (12, 2));
}

/// `2 t_k` of `Can(a, b, c)`: `t = (a - b + c, a + b - c, -a - b - c, -a + b + c)`.
fn phases(a: f64, b: f64, c: f64) -> [f64; 4] {
    [a - b + c, a + b - c, -a - b - c, -a + b + c].map(|t| 2.0 * t)
}

fn pauli(k: usize) -> Mat2<f64> {
    let (o, l, i) = (Complex::zero(), Complex::one(), Complex::new(0.0, 1.0));
    match k {
        0 => [[o, l], [l, o]],
        1 => [[o, -i], [i, o]],
        _ => [[l, o], [o, -l]],
    }
}

fn scale4(m: &Mat4<f64>, w: Complex<f64>) -> Mat4<f64> {
    m.map(|row| row.map(|z| w * z))
}

fn identity4() -> Mat4<f64> {
    let mut m = [[Complex::zero(); 4]; 4];
    for (k, row) in m.iter_mut().enumerate() {
        row[k] = Complex::one();
    }
    m
}

/// The local operators `(V, V^dagger)` of a step, and `R` of a shift (module doc of `chamber`).
fn step(m: ChamberMove) -> (Mat4<f64>, Mat4<f64>, Mat4<f64>) {
    let h = core::f64::consts::FRAC_PI_2;
    let id = identity4();
    match m {
        ChamberMove::Shift { axis, k } => {
            let pp = kron(&pauli(axis), &pauli(axis)).unwrap();
            let r = match k.rem_euclid(4) {
                0 => id,
                1 => scale4(&pp, Complex::new(0.0, 1.0)),
                2 => scale4(&id, Complex::real(-1.0)),
                _ => scale4(&pp, Complex::new(0.0, -1.0)),
            };
            (id, id, r)
        }
        ChamberMove::Swap { i, j } => {
            let v = match (i, j) {
                (0, 1) => rz(h).unwrap(),
                (0, 2) => ry(h).unwrap(),
                _ => rx(h).unwrap(),
            };
            let big = kron(&v, &v).unwrap();
            (big, common::adjoint4(&big), id)
        }
        ChamberMove::Flip { i, j } => {
            let p = match (i, j) {
                (0, 1) => pauli(2),
                (0, 2) => pauli(1),
                _ => pauli(0),
            };
            let ip = p.map(|row| row.map(|z| Complex::new(0.0, 1.0) * z));
            let one = [
                [Complex::one(), Complex::zero()],
                [Complex::zero(), Complex::one()],
            ];
            let w = kron(&ip, &one).unwrap();
            (w, common::adjoint4(&w), id)
        }
        ChamberMove::None => (id, id, id),
    }
}

/// Route P: `Can(raw) = L1 Can(c) L2` with `L1`, `L2` built from the steps; the result is in
/// the chamber; the invariants of the class do not change (the same `c` for a permuted or
/// shifted input).
#[test]
fn steps_are_gate_identities() {
    let q = core::f64::consts::FRAC_PI_4;
    let inputs = [
        (0.5, 0.25, -0.125),
        (1.1, -0.4, 0.3),
        (-0.2, 0.7, -0.65),
        (2.0, 1.3, -0.9),
        (q, 0.3, -0.2),
        (-1.4, -0.2, 0.75),
        (0.3, 0.1, -0.05),
    ];
    let mut shifted = 0;
    for (a, b, c) in inputs {
        let ph = phases(a, b, c).map(|x| {
            (x + core::f64::consts::PI).rem_euclid(2.0 * core::f64::consts::PI)
                - core::f64::consts::PI
        });
        let r = weyl_chamber(ph).unwrap();
        let (mut l1, mut l2) = (identity4(), identity4());
        for m in &r.moves[..r.count] {
            let (v, vd, rr) = step(*m);
            l1 = common::mul4(&l1, &v);
            l2 = common::mul4(&rr, &common::mul4(&vd, &l2));
            if *m == (ChamberMove::Shift { axis: 0, k: 1 }) {
                shifted += 1;
            }
        }
        let raw = canonical_gate(r.raw[0], r.raw[1], r.raw[2]).unwrap();
        let red = canonical_gate(r.c[0], r.c[1], r.c[2]).unwrap();
        let back = common::mul4(&l1, &common::mul4(&red, &l2));
        assert!(
            common::max_diff4(&back, &raw) < 64.0 * f64::EPSILON,
            "{a} {b} {c}"
        );
        assert!(r.c[0] <= q + 4096.0 * f64::EPSILON);
        assert!(r.c[0] >= r.c[1] && r.c[1] >= r.c[2].abs());
    }
    assert!(shifted > 0);
}
