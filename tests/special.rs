//! Tests of the special unitary part and the magic basis (seed): the replay of every fixture
//! row with the routes O and X, and the route P properties.

#[cfg(test)]
mod common;

use ricemath_unitary::gates::{canonical_gate, kron, u3};
use ricemath_unitary::special::{from_magic_basis, magic_basis, special_unitary};
use ricemath_unitary::{Complex, Float, Mat4};

fn replay_all<T: Float>() -> [(usize, usize); 3] {
    let r = [
        common::replay::<T, _>("special_unitary", |_, _, a| {
            special_unitary(&common::m4(a)).map(|(x, g)| {
                let mut v = common::flat4(&x);
                v.push(g);
                v
            })
        }),
        common::replay::<T, _>("magic_basis", |_, _, a| {
            magic_basis(&common::m4(a)).map(|m| common::flat4(&m))
        }),
        common::replay::<T, _>("from_magic_basis", |_, _, a| {
            from_magic_basis(&common::m4(a)).map(|m| common::flat4(&m))
        }),
    ];
    r.map(|x| (x.rows, x.error_rows))
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(13, 2), (5, 1), (5, 1)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(13, 2), (5, 1), (5, 1)]);
}

fn det_of(x: &Mat4<f64>) -> Complex<f64> {
    // The Leibniz sum over the 24 permutations.
    let perms = permutations();
    let mut s = Complex::zero();
    for (p, sign) in perms {
        let mut t = Complex::real(sign);
        for (i, &j) in p.iter().enumerate() {
            t = t * x[i][j];
        }
        s = s + t;
    }
    s
}

fn permutations() -> Vec<([usize; 4], f64)> {
    let mut out = Vec::new();
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                for d in 0..4 {
                    let p = [a, b, c, d];
                    let mut seen = [false; 4];
                    if p.iter().all(|&k| !core::mem::replace(&mut seen[k], true)) {
                        let mut inv = 0;
                        for i in 0..4 {
                            for j in (i + 1)..4 {
                                if p[i] > p[j] {
                                    inv += 1;
                                }
                            }
                        }
                        out.push((p, if inv % 2 == 0 { 1.0 } else { -1.0 }));
                    }
                }
            }
        }
    }
    out
}

/// Route P: `det x = 1` and `u = e^(i g) x` for a product of gates; in the magic basis a
/// product of `SU(2)` operators is real and a canonical gate is diagonal.
#[test]
fn determinant_and_magic_basis_properties() {
    let a = u3(0.7_f64, 0.2, -1.3).unwrap();
    let b = u3(2.1_f64, -0.4, 0.9).unwrap();
    let local = kron(&a, &b).unwrap();
    let u = common::mul4(&local, &canonical_gate(0.4, 0.1, -0.3).unwrap());
    let (x, g) = special_unitary(&u).unwrap();
    assert!((det_of(&x) - Complex::one()).abs() < 64.0 * f64::EPSILON);
    let w = Complex::cis(g);
    for i in 0..4 {
        for j in 0..4 {
            assert!((w * x[i][j] - u[i][j]).abs() < 64.0 * f64::EPSILON);
        }
    }
    let (s, _) = special_unitary(&local).unwrap();
    let y = magic_basis(&s).unwrap();
    assert!(y.iter().flatten().all(|z| z.im.abs() < 64.0 * f64::EPSILON));
    let c = magic_basis(&canonical_gate(0.4_f64, 0.1, -0.3).unwrap()).unwrap();
    for (i, row) in c.iter().enumerate() {
        for (j, z) in row.iter().enumerate() {
            assert!(i == j || z.abs() < 16.0 * f64::EPSILON);
        }
    }
    let back = from_magic_basis(&magic_basis(&u).unwrap()).unwrap();
    assert!(common::max_diff4(&back, &u) < 16.0 * f64::EPSILON);
}
