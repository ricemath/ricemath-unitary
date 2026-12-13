//! Boundary tests for `kron_factor`, `diamond_distance_one_qubit` and `is_perfect_entangler`.
//! The mutants that no test can tell from the real code are in `docs/mutants/12-distance-fidelity.md`.

use core::f64::consts::{FRAC_PI_4, PI};
use ricemath_unitary::distance::{diamond_distance_from_phases, diamond_distance_one_qubit};
use ricemath_unitary::weyl::is_perfect_entangler;
use ricemath_unitary::{Complex, kron, kron_factor, rx, ry, rz};

/// A product of rotations factors back: `a x b` rebuilt from the factors and the phase equals `u`.
#[test]
fn kron_factor_rebuilds_a_product_of_rotations() {
    let a = rz(0.9_f64).unwrap();
    let b = ry(2.2_f64).unwrap();
    let u = kron(&a, &b).unwrap();
    let f = kron_factor(&u).unwrap();
    let r = kron(&f.a, &f.b).unwrap();
    let ph = Complex::<f64>::cis(f.phase);
    for i in 0..4 {
        for j in 0..4 {
            let d = r[i][j] * ph - u[i][j];
            assert!(d.abs() <= 1e-13, "{i} {j}: {d:?}");
        }
    }
}

/// Eigenphases `0` and `pi` are exactly half a turn apart: the distance is exactly 2.
/// Eigenphases `0` and `2 pi` are the same point: the distance is exactly 0.
#[test]
fn phase_distance_at_the_half_turn_and_the_full_turn() {
    let two = diamond_distance_from_phases(&[0.0_f64, PI]).unwrap();
    assert_eq!(two.to_bits(), 2.0_f64.to_bits());
    let zero = diamond_distance_from_phases(&[0.0_f64, 2.0 * PI]).unwrap();
    assert_eq!(zero.to_bits(), 0.0_f64.to_bits());
}

/// The distance of `Rx(t)` from the identity is `2 |sin(t/4)|`, and it is symmetric in the order.
#[test]
fn one_qubit_distance_of_an_x_rotation() {
    let z = Complex::<f64>::zero();
    let id = [[Complex::one(), z], [z, Complex::one()]];
    for t in [0.5_f64, 1.5, 3.0, 5.0] {
        let v = rx(t).unwrap();
        // Eigenphases of Rx(t) are +-t/2, so the arc is t (t < pi) or 2 pi - t.
        let arc = if t < PI { t } else { 2.0 * PI - t };
        let want = 2.0 * (arc / 2.0).sin();
        for got in [
            diamond_distance_one_qubit(&id, &v).unwrap(),
            diamond_distance_one_qubit(&v, &id).unwrap(),
        ] {
            assert!((got - want).abs() <= 1e-14, "{t}: {got} {want}");
        }
    }
}

/// Points on the border of the perfect-entangler region and just outside it.
#[test]
fn perfect_entangler_border() {
    assert!(is_perfect_entangler([FRAC_PI_4, FRAC_PI_4, 0.0]).unwrap());
    assert!(!is_perfect_entangler([FRAC_PI_4, FRAC_PI_4, FRAC_PI_4]).unwrap());
    assert!(!is_perfect_entangler([0.1_f64, 0.0, 0.0]).unwrap());
}
