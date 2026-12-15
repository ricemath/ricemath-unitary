//! Tests of `diamond_distance_one_qubit` and `is_perfect_entangler` at exact points.
//! Equivalent mutants of this row are in `docs/mutants/10-distance-fidelity.md`.

use core::f64::consts::FRAC_PI_4;
use ricemath_unitary::Complex;
use ricemath_unitary::distance::diamond_distance_one_qubit;
use ricemath_unitary::weyl::is_perfect_entangler;

/// `V = e^(i g) Rz(a) Ry(b) Rz(c)` against `I`: the eigenvalue phases of `V` are `+-t` with
/// `cos t = cos(b/2) cos((a+c)/2)`, so the distance is `2 sin t` whatever the global phase `g`.
#[test]
fn one_qubit_distance_matches_the_eigenphase_form_with_global_phase() {
    let z = Complex::<f64>::zero();
    let id = [[Complex::one(), z], [z, Complex::one()]];
    for (a, b, c) in [
        (2.0_f64, 1.0_f64, 0.5_f64),
        (3.0, 3.0, 3.0),
        (0.7, 3.1, 1.7),
    ] {
        let m = Complex::<f64>::cis;
        let (cb, sb) = ((b / 2.0).cos(), (b / 2.0).sin());
        let g = m(0.37);
        let v = [
            [
                m(-(a + c) / 2.0).scale(cb) * g,
                -(m(-(a - c) / 2.0).scale(sb)) * g,
            ],
            [
                m((a - c) / 2.0).scale(sb) * g,
                m(f64::midpoint(a, c)).scale(cb) * g,
            ],
        ];
        let ct = cb * f64::midpoint(a, c).cos();
        let want = 2.0 * (1.0 - ct * ct).sqrt();
        for got in [
            diamond_distance_one_qubit(&id, &v).unwrap(),
            diamond_distance_one_qubit(&v, &id).unwrap(),
        ] {
            assert!(
                (got - want).abs() <= 1e-14 * want,
                "{a} {b} {c}: {got} {want}"
            );
        }
    }
}

/// `W = diag(1, -1)` has eigenvalues `1` and `-1`: the arc is exactly `pi`, and the distance is 2.
#[test]
fn one_qubit_distance_of_a_half_turn_is_two() {
    let z = Complex::<f64>::zero();
    let id = [[Complex::one(), z], [z, Complex::one()]];
    let zz = [[Complex::one(), z], [z, -Complex::one()]];
    let got = diamond_distance_one_qubit(&id, &zz).unwrap();
    assert_eq!(got.to_bits(), 2.0_f64.to_bits());
}

/// CNOT and iSWAP classes are perfect entanglers; the identity and SWAP are not.
#[test]
fn perfect_entangler_at_corner_points() {
    assert!(is_perfect_entangler([FRAC_PI_4, 0.0, 0.0]).unwrap());
    assert!(is_perfect_entangler([FRAC_PI_4, FRAC_PI_4, 0.0]).unwrap());
    assert!(!is_perfect_entangler([0.0, 0.0, 0.0]).unwrap());
    assert!(!is_perfect_entangler([FRAC_PI_4, FRAC_PI_4, FRAC_PI_4]).unwrap());
    assert!(!is_perfect_entangler([FRAC_PI_4, FRAC_PI_4, -FRAC_PI_4]).unwrap());
}
