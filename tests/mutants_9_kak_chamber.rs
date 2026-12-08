//! The global phase of `kak_decompose`, bit for bit, on gates whose phase is exactly a
//! known multiple of `pi`. The phase is a sum of three terms; the term of the left local
//! factor is 0 only up to rounding, so a wrong sign on it moves the last bits of the sum
//! (`docs/mutants/9-kak-chamber.md`).

use core::f64::consts::{FRAC_PI_2, FRAC_PI_4};
use ricemath_unitary::kak::kak_decompose;
use ricemath_unitary::{Complex, Mat4};

/// The matrix with the entry `w` in column `col` of each row `(col, w)`.
fn monomial(rows: [(usize, Complex<f64>); 4]) -> Mat4<f64> {
    let mut m = [[Complex::zero(); 4]; 4];
    for (row, (col, w)) in m.iter_mut().zip(rows) {
        if let Some(e) = row.get_mut(col) {
            *e = w;
        }
    }
    m
}

#[test]
fn controlled_s_like_phase_is_pi_over_8_to_the_bit() {
    // diag(1, 1, i, 1) has determinant i, so a fourth root of it is e^(i pi/8).
    let (l, i) = (Complex::one(), Complex::new(0.0, 1.0));
    let u = monomial([(0, l), (1, l), (2, i), (3, l)]);
    let d = kak_decompose(&u).unwrap();
    assert_eq!(d.phase.to_bits(), (FRAC_PI_4 * 0.5).to_bits());
}

#[test]
fn controlled_rotation_phase_is_minus_pi_over_2_to_the_bit() {
    // Determinant 1: the whole phase comes from the two local factors.
    let l = Complex::one();
    let u = monomial([(0, l), (1, l), (3, -l), (2, l)]);
    let d = kak_decompose(&u).unwrap();
    assert_eq!(d.phase.to_bits(), (-FRAC_PI_2).to_bits());
}
