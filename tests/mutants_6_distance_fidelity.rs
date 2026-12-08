//! Tests that kill mutants of `distance`, `fidelity`, `euler_zyz`, `local`, `weyl` and `gates`.
//! The list of equivalent mutants is in `docs/mutants/6-distance-fidelity.md`.

use core::f64::consts::{FRAC_PI_4, FRAC_PI_8};
use ricemath_unitary::weyl::is_perfect_entangler;
use ricemath_unitary::{Complex, average_gate_infidelity};

/// Exact classes in the chamber `c0 <= pi/4, c1 <= c0, |c2| <= c1`.
#[test]
fn perfect_entangler_named_classes() {
    // In order: identity, CNOT, iSWAP, SWAP, SWAP on the mirror face, sqrt(SWAP), B gate,
    // sqrt(CNOT).
    let cases = [
        ([0.0, 0.0, 0.0], false),
        ([FRAC_PI_4, 0.0, 0.0], true),
        ([FRAC_PI_4, FRAC_PI_4, 0.0], true),
        ([FRAC_PI_4, FRAC_PI_4, FRAC_PI_4], false),
        ([FRAC_PI_4, FRAC_PI_4, -FRAC_PI_4], false),
        ([FRAC_PI_8, FRAC_PI_8, FRAC_PI_8], true),
        ([FRAC_PI_4, FRAC_PI_8, 0.0], true),
        ([FRAC_PI_8, 0.0, 0.0], false),
    ];
    for (c, want) in cases {
        assert_eq!(is_perfect_entangler(c), Ok(want), "{c:?}");
    }
}

/// A grid of the chamber against the polytope of perfect entanglers in these
/// coordinates: `c0 + c1 >= pi/4` and `c1 + |c2| <= pi/4`. Points near a face are skipped.
#[test]
fn perfect_entangler_grid_matches_polytope() {
    let n = 32;
    let step = FRAC_PI_4 / f64::from(n);
    for i in 0..=n {
        for j in 0..=i {
            for k in -j..=j {
                let c = [
                    f64::from(i) * step,
                    f64::from(j) * step,
                    f64::from(k) * step + step / 3.0,
                ];
                if c[2].abs() > c[1] {
                    continue;
                }
                let lower = c[0] + c[1] - FRAC_PI_4;
                let upper = FRAC_PI_4 - c[1] - c[2].abs();
                if lower.abs() < 1e-9 || upper.abs() < 1e-9 {
                    continue;
                }
                let want = lower > 0.0 && upper > 0.0;
                assert_eq!(is_perfect_entangler(c), Ok(want), "{c:?}");
            }
        }
    }
}

/// `I` against `S = diag(1, i)`: `|Tr(I^dagger S)| = sqrt 2`, so the average gate
/// infidelity is `1 - (2 + 2) / 6 = 1/3`. The gates are far apart, so the plain path runs.
#[test]
fn average_gate_infidelity_far_pair() {
    let o = Complex::<f64>::zero();
    let l = Complex::<f64>::one();
    let i = [l, o, o, l];
    let s = [l, o, o, Complex::new(0.0, 1.0)];
    let r = average_gate_infidelity(2, &i, &s).unwrap();
    assert!((r - 1.0 / 3.0).abs() <= 4.0 * f64::EPSILON, "{r}");
    let z = [l, o, o, -l];
    let r = average_gate_infidelity(2, &i, &z).unwrap();
    assert!((r - 2.0 / 3.0).abs() <= 4.0 * f64::EPSILON, "{r}");
}
