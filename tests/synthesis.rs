//! Three-CNOT synthesis: independent oracle replay and circuit rebuild properties.
#[cfg(test)]
mod common;
use ricemath_unitary::gates::canonical_gate;
use ricemath_unitary::kak::{synthesize, three_cnot_angles, three_cnot_circuit};

#[test]
fn canonical_circuit_rebuilds() {
    let c = [0.6_f64, 0.3, -0.2];
    let circuit = three_cnot_circuit(three_cnot_angles(c).unwrap()).unwrap();
    let want = canonical_gate(c[0], c[1], c[2]).unwrap();
    assert!(ricemath_unitary::phase_invariant_distance(4, &circuit.concat(), &want.concat()).unwrap() < 1e-13);
    let result = synthesize(&want).unwrap();
    assert!(common::max_diff4(&result, &want) < 1e-13);
}
