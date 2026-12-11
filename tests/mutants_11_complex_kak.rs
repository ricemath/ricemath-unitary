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
    assert!((d.phase.abs() - core::f64::consts::PI).abs() < 1e-9, "phase {}", d.phase);
}

#[test]
fn scan() {
    let mut out = vec![];
    for k in 0..4 {
        for s in [-1.0f64, 1.0] {
            let mut m = scaled_identity(-1.0);
            // diagonal sign patterns of exact unitaries
            for i in 0..4 { if (k >> (i % 2)) & 1 == 1 && s < 0.0 { m[i][i] = Complex::new(1.0, 0.0);} }
            if let Ok(d) = kak_decompose(&m) { out.push(d.phase); }
        }
    }
    panic!("{:?}", out);
}
