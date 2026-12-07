//! Tests for the mutants of `src/complex.rs`.
//! The one surviving mutant (`zero` to `Default::default()`) is equivalent; see
//! `docs/mutants/5-complex.md`. These tests pin the bits that make it equivalent.
use ricemath_unitary::Complex;

#[test]
fn zero_is_positive_zero_in_both_parts_f64() {
    let z = Complex::<f64>::zero();
    assert_eq!(z.re.to_bits(), 0_u64);
    assert_eq!(z.im.to_bits(), 0_u64);
    assert_eq!(z, Complex::<f64>::default());
}

#[test]
fn zero_is_positive_zero_in_both_parts_f32() {
    let z = Complex::<f32>::zero();
    assert_eq!(z.re.to_bits(), 0_u32);
    assert_eq!(z.im.to_bits(), 0_u32);
    assert_eq!(z, Complex::<f32>::default());
}

#[test]
fn zero_keeps_the_sign_of_a_negative_zero_sum() {
    // -0 + +0 is +0 in round-to-nearest, so adding zero() to (-0, -0) gives (+0, +0).
    let s = Complex::new(-0.0_f64, -0.0) + Complex::<f64>::zero();
    assert_eq!(s.re.to_bits(), 0_u64);
    assert_eq!(s.im.to_bits(), 0_u64);
}
