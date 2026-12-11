//! Boundary tests for the global phase range of `kak_decompose`.
use ricemath_unitary::{Complex, kak_decompose};

fn scaled_identity(re: f64) -> [[Complex<f64>; 4]; 4] {
    let mut m = [[Complex::new(0.0, 0.0); 4]; 4];
    for (i, row) in m.iter_mut().enumerate() {
        row[i] = Complex::new(re, 0.0);
    }
    m
}

#[test]
fn minus_identity_has_phase_pi_not_minus_pi() {
    let d = kak_decompose(&scaled_identity(-1.0)).unwrap();
    assert!(d.phase > -core::f64::consts::PI, "phase {}", d.phase);
    assert!(d.phase <= core::f64::consts::PI);
    assert_eq!(d.phase, core::f64::consts::PI);
    assert!(
        (d.phase.abs() - core::f64::consts::PI).abs() < 1e-9,
        "phase {}",
        d.phase
    );
}
