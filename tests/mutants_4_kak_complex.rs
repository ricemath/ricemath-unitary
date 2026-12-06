//! Tests that kill the mutants of kak, complex, linalg and symunitary.
//! The polish boundary test lives in the `#[cfg(test)]` module of `src/linalg.rs`.
use ricemath_unitary::Complex;

#[test]
fn zero_is_the_additive_identity() {
    let z = Complex::<f64>::zero();
    assert_eq!(z.re, 0.0);
    assert_eq!(z.im, 0.0);
    let x = Complex::new(1.5_f64, -2.5);
    assert_eq!(x + z, x);
    assert_ne!(z, Complex::<f64>::one());
}
