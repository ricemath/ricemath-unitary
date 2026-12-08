//! Tests that kill mutants of `euler_zyz`, `fidelity` and `weyl`.
//! The other listed mutants are in `docs/mutants/8-distance-fidelity.md`.

use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};
use ricemath_unitary::euler_zyz::zsx_angles;
use ricemath_unitary::weyl::is_perfect_entangler;
use ricemath_unitary::{Complex, average_gate_infidelity};

/// `I` against a diagonal of `ones` entries 1 and then entries `i`. With `t` the trace, the
/// exact infidelity is `(d^2 - |t|^2) / (d (d + 1))`. These pairs are far apart, and the
/// result is the correctly rounded rational.
#[test]
fn far_pairs_give_the_correctly_rounded_infidelity() {
    let o = Complex::<f64>::zero();
    let l = Complex::<f64>::one();
    // (d, ones, exact value): |t|^2 is 4 + 16 and 9 + 16.
    for (d, ones, want) in [(6, 2, 8.0 / 21.0), (7, 3, 3.0 / 7.0)] {
        let mut u = vec![o; d * d];
        let mut v = u.clone();
        for k in 0..d {
            u[k * (d + 1)] = l;
            v[k * (d + 1)] = if k < ones { l } else { Complex::new(0.0, 1.0) };
        }
        let got = average_gate_infidelity(d, &u, &v).unwrap();
        assert_eq!(got.to_bits(), f64::to_bits(want), "d = {d}: {got}");
    }
}

/// `diag(e^(3 i pi/2), e^(i pi/2))` is `Rz(pi)`. Its U3 phase is `-pi/2`, `phi = lambda = pi/2`,
/// and one outer angle wraps, so the global phase is `3 pi/2`, that is `-pi/2`.
#[test]
fn zsx_phase_of_rz_pi_is_exact() {
    let o = Complex::<f64>::zero();
    let u = [
        [Complex::cis(18.0 * PI / 12.0), o],
        [o, Complex::cis(6.0 * PI / 12.0)],
    ];
    let a = zsx_angles(&u).unwrap();
    assert_eq!(a[3].to_bits(), (-FRAC_PI_2).to_bits(), "{a:?}");
}

/// For `c = (c0, 0, 0)` above `pi/4` the eigenvalue angles are `+-2 c0`, each twice, and the
/// largest gap is `4 c0`. At `c0 = pi/4 + 8 eps` that is `pi + 32 eps`, over the `16 eps` limit.
#[test]
fn perfect_entangler_gap_limit_just_past_cnot() {
    assert_eq!(is_perfect_entangler([FRAC_PI_4, 0.0, 0.0]), Ok(true));
    let c0 = FRAC_PI_4 + 8.0 * f64::EPSILON;
    assert_eq!(is_perfect_entangler([c0, 0.0, 0.0]), Ok(false));
}
