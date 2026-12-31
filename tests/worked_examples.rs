//! Runs the Rust examples of docs/pages/examples.md and prints their results.
use ricemath_unitary::{Complex, average_gate_fidelity, canonical_gate, rx, ry, weyl_coordinates, zyz_angles};

#[test]
fn scratch_print() {
    let u = ry(0.3_f64).unwrap();
    let e = zyz_angles(&u).unwrap();
    println!("A theta {:.6} phi {:.6} lambda {:.6} phase {:.6}", e.theta, e.phi, e.lambda, e.phase);
    let target: Vec<Complex<f64>> = rx(0.30_f64).unwrap().iter().flatten().copied().collect();
    let got: Vec<Complex<f64>> = rx(0.31_f64).unwrap().iter().flatten().copied().collect();
    let f = average_gate_fidelity(2, &target, &got).unwrap();
    println!("B fidelity {:.6}", f);
    let g = canonical_gate(0.5_f64, 0.25, -0.125).unwrap();
    let c = weyl_coordinates(&g).unwrap();
    println!("C weyl {:.6} {:.6} {:.6}", c[0], c[1], c[2]);
}
