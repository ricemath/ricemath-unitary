//! Exact boundaries and phase conventions for the first mutation group.
#[cfg(test)]
mod common;

use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};
use ricemath_unitary::weyl::is_perfect_entangler;
use ricemath_unitary::{ChamberMove, Complex, u3_angles, weyl_chamber, zyz_angles};

#[test]
fn determinant_tolerance_is_inclusive() {
    let boundary = 1.0_f64 / 512.0;
    for sign in [-1.0, 1.0] {
        assert!(weyl_chamber([sign * boundary, 0.0, 0.0, 0.0]).is_ok());
        assert!(
            weyl_chamber([sign * f64::from_bits(boundary.to_bits() + 1), 0.0, 0.0, 0.0]).is_err()
        );
    }
}

#[test]
fn zero_coordinate_does_not_snap() {
    let r = weyl_chamber([FRAC_PI_2, FRAC_PI_2, -FRAC_PI_2, -FRAC_PI_2]).unwrap();
    assert_eq!(r.count, 0);
    assert!(r.moves.iter().all(|m| *m == ChamberMove::None));
}

#[test]
fn exact_quarter_turn_matrices_keep_principal_phases() {
    // Signed permutation matrices are exactly unitary; no trigonometric rounding.
    let roots = [
        Complex::one(),
        Complex::new(0.0, 1.0),
        Complex::real(-1.0),
        Complex::new(0.0, -1.0),
    ];
    for a in roots {
        for b in roots {
            for u in [
                [[a, Complex::zero()], [Complex::zero(), b]],
                [[Complex::zero(), a], [b, Complex::zero()]],
            ] {
                for e in [zyz_angles(&u).unwrap(), u3_angles(&u).unwrap()] {
                    assert!(e.phase > -PI && e.phase <= PI, "{u:?}: {e:?}");
                }
                let e = u3_angles(&u).unwrap();
                let rebuilt = ricemath_unitary::u3(e.theta, e.phi, e.lambda).unwrap();
                for (x, y) in u.iter().flatten().zip(rebuilt.iter().flatten()) {
                    assert!(
                        (*x - Complex::cis(e.phase) * *y).abs() < 2e-15,
                        "{u:?}: {e:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn entangler_faces_and_wrapped_spectra() {
    // Chamber criterion: a+b >= pi/4 and b+|c| <= pi/4.
    for (c, expected) in [
        ([FRAC_PI_4, FRAC_PI_4, -FRAC_PI_4], false),
        ([FRAC_PI_4, FRAC_PI_4, FRAC_PI_4], false),
        ([FRAC_PI_4, FRAC_PI_4, 0.0], true),
        ([FRAC_PI_4, 0.0, 0.0], true),
        ([0.5, 0.25, -0.2], false),
        ([0.6, 0.3, -0.1], true),
        ([0.6, 0.5, -0.4], false),
    ] {
        assert_eq!(is_perfect_entangler(c), Ok(expected), "{c:?}");
    }
}

#[test]
fn entangler_chamber_grid_matches_planar_faces() {
    for a in 0..=8 {
        for b in 0..=a {
            for c in -b..=b {
                let unit = FRAC_PI_4 / 8.0;
                let coordinates = [
                    f64::from(a) * unit,
                    f64::from(b) * unit,
                    f64::from(c) * unit,
                ];
                let expected = a + b >= 8 && b + i32::abs(c) <= 8;
                assert_eq!(
                    is_perfect_entangler(coordinates),
                    Ok(expected),
                    "{coordinates:?}"
                );
            }
        }
    }
}
