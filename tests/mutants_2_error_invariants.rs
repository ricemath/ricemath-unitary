//! Exact algebraic checks for mutation regressions in local gates and invariants.
#[cfg(test)]
mod common;

use ricemath_unitary::{Complex, kron_factor, makhlin_from_weyl, makhlin_invariants};

#[test]
fn invariant_sums_preserve_identity() {
    // Identity has trace four in the magic basis: G1 = 1 and G2 = 3.
    let identity = core::array::from_fn(|i| {
        core::array::from_fn(|j| Complex::real(if i == j { 1.0_f64 } else { 0.0 }))
    });
    for got in [
        makhlin_invariants(&identity).unwrap(),
        makhlin_from_weyl([0.0_f64; 3]).unwrap(),
    ] {
        // The identity has positive-zero Im(G1); negating an accumulated sum flips its bits.
        assert_eq!(got[1].to_bits(), 0.0_f64.to_bits());
        for (value, expected) in got.into_iter().zip([1.0, 0.0, 3.0]) {
            assert!((value - expected).abs() <= 32.0 * f64::EPSILON);
        }
    }
}

#[test]
fn product_with_off_diagonal_pivot_rebuilds() {
    // X tensor I has its first nonzero entry in column two, testing q = j / 2.
    let z = Complex::<f64>::zero();
    let o = Complex::one();
    let u = [[z, z, o, z], [z, z, z, o], [o, z, z, z], [z, o, z, z]];
    let f = kron_factor(&u).unwrap();
    let phase = Complex::cis(f.phase);
    for (i, row) in u.iter().enumerate() {
        for (j, expected) in row.iter().enumerate() {
            let got = phase * f.a[i / 2][j / 2] * f.b[i % 2][j % 2];
            assert!((got - *expected).abs() <= 16.0 * f64::EPSILON);
        }
    }
}
