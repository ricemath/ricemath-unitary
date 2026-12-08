//! Boundary tests at the places of the mutants of `src/chamber.rs`, `src/complex.rs`,
//! `src/kak.rs` and `src/symunitary.rs` that the other tests did not catch. Each of those
//! mutants is equivalent (see `docs/mutants/7-kak-chamber.md`); these tests pin the
//! observable result at the boundary that the changed comparison or operator touches, so a
//! later change that is not equivalent is seen. The reference values are exact mathematics.

use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};
use ricemath_unitary::gates::{canonical_gate, kron};
use ricemath_unitary::kak::kak_decompose;
use ricemath_unitary::symunitary::symmetric_unitary_eigen;
use ricemath_unitary::{ChamberMove, Complex, Mat4, weyl_chamber};

fn diag(w: [Complex<f64>; 4]) -> Mat4<f64> {
    let mut m = [[Complex::zero(); 4]; 4];
    for (k, (row, x)) in m.iter_mut().zip(w).enumerate() {
        if let Some(e) = row.get_mut(k) {
            *e = x;
        }
    }
    m
}

fn mul(a: &Mat4<f64>, b: &Mat4<f64>) -> Mat4<f64> {
    let mut m = [[Complex::zero(); 4]; 4];
    for (i, row) in m.iter_mut().enumerate() {
        for (j, e) in row.iter_mut().enumerate() {
            for k in 0..4 {
                *e = *e + a[i][k] * b[k][j];
            }
        }
    }
    m
}

/// The largest entry modulus of `u - e^(i phase) kron(a0, a1) Can(c) kron(b0, b1)`.
fn rebuild_error(u: &Mat4<f64>) -> f64 {
    let d = kak_decompose(u).unwrap();
    assert!(d.phase > -PI && d.phase <= PI, "phase {}", d.phase);
    let can = canonical_gate(d.c[0], d.c[1], d.c[2]).unwrap();
    let left = kron(&d.a0, &d.a1).unwrap();
    let right = kron(&d.b0, &d.b1).unwrap();
    let p = mul(&mul(&left, &can), &right);
    let w = Complex::cis(d.phase);
    let mut worst = 0.0_f64;
    for (urow, prow) in u.iter().zip(&p) {
        for (x, y) in urow.iter().zip(prow) {
            worst = worst.max((*x - w * *y).abs());
        }
    }
    worst
}

/// `src/chamber.rs` `shift`, `x > pi/4`: a raw coordinate exactly `pi/4` stays `pi/4`
/// with no `Shift` step (the CNOT class on the face of the chamber).
#[test]
fn raw_coordinate_exactly_on_the_face_keeps_its_bits_and_takes_no_shift() {
    let r = weyl_chamber([FRAC_PI_2, FRAC_PI_2, -FRAC_PI_2, -FRAC_PI_2]).unwrap();
    assert_eq!(r.raw[0].to_bits(), FRAC_PI_4.to_bits());
    assert_eq!(r.c[0].to_bits(), FRAC_PI_4.to_bits());
    assert_eq!(r.c[1], 0.0);
    assert_eq!(r.c[2], 0.0);
    let shifts = r
        .moves
        .iter()
        .take(r.count)
        .filter(|m| matches!(m, ChamberMove::Shift { .. }))
        .count();
    assert_eq!(shifts, 0);
}

/// `src/complex.rs` `Complex::zero`: both parts are `+0.0` (not `-0.0`), and equal to
/// the `Default` value.
#[test]
fn complex_zero_is_positive_zero_in_both_parts() {
    let z = Complex::<f64>::zero();
    assert_eq!(z.re.to_bits(), 0.0_f64.to_bits());
    assert_eq!(z.im.to_bits(), 0.0_f64.to_bits());
    assert_eq!(z, Complex::<f64>::default());
    let y = Complex::<f32>::zero();
    assert_eq!(y.re.to_bits(), 0.0_f32.to_bits());
    assert_eq!(y.im.to_bits(), 0.0_f32.to_bits());
}

/// `src/symunitary.rs` determinant fix: one column swap of the sort gives a determinant
/// of -1 before the fix; after it, column 0 is negated and the determinant is 1.
#[test]
fn one_sort_swap_negates_the_first_column() {
    let m = diag([
        Complex::cis(1.0),
        Complex::one(),
        Complex::cis(2.0),
        Complex::cis(3.0),
    ]);
    let e = symmetric_unitary_eigen(&m).unwrap();
    assert_eq!(e.phases[0], 0.0);
    assert!((e.phases[1] - 1.0).abs() < 1e-15);
    let expected = [
        [0.0, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    assert_eq!(e.o, expected);
}

/// `src/kak.rs` `factor`, the phase wrap: `-I` and `i I` (determinant 1) and a gate with
/// negative coordinates (Flip steps) rebuild, with the phase in `(-pi, pi]`.
#[test]
fn kak_phase_wrap_rebuilds_scalar_and_flipped_gates() {
    let minus = diag([Complex::real(-1.0); 4]);
    assert!(rebuild_error(&minus) < 1e-14);
    let i = diag([Complex::new(0.0, 1.0); 4]);
    assert!(rebuild_error(&i) < 1e-14);
    let flipped = canonical_gate(-0.3, -0.2, 0.1).unwrap();
    assert!(rebuild_error(&flipped) < 1e-13);
    let shifted = canonical_gate(1.4, -0.9, 2.2).unwrap();
    assert!(rebuild_error(&shifted) < 1e-13);
}
