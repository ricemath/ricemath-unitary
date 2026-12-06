//! Tests that kill the mutants of kak, complex, linalg and symunitary.
use ricemath_unitary::{kak_decompose, Complex};

fn cis(t: f64) -> Complex<f64> {
    Complex::cis(t)
}

// Global phase and local diagonal gates around a CNOT.
fn gate(g: f64, a: f64, b: f64, c: f64, d: f64) -> [[Complex<f64>; 4]; 4] {
    let z = Complex::<f64>::zero();
    let pa = [cis(a), cis(b)];
    let pb = [cis(c), cis(d)];
    let cnot = [0usize, 1, 3, 2];
    let mut m = [[z; 4]; 4];
    for col in 0..4 {
        m[cnot[col]][col] = cis(g) * pa[col >> 1] * pb[col & 1];
    }
    m
}

#[test]
fn probe() {
    for (g, a, b, c, d) in [(0.3, 0.1, 0.9, 1.3, -0.4), (-2.0, 3.0, 0.2, 0.0, 1.0), (3.0, 3.0, 3.0, 3.0, 3.0)] {
        let u = gate(g, a, b, c, d);
        let k = kak_decompose(&u).unwrap();
        println!("PROBE {:?}", k.phase);
    }
}
