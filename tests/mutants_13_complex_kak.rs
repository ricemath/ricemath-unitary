//! Boundary tests for the complex zero value.
use ricemath_unitary::Complex;

#[test]
fn zero_has_zero_parts() {
    let z = Complex::<f64>::zero();
    assert_eq!(z.re.to_bits(), 0.0f64.to_bits());
    assert_eq!(z.im.to_bits(), 0.0f64.to_bits());
}
