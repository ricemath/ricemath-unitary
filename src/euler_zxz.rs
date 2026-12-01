//! The ZXZ Euler angles of a one-qubit operator.
//!
//! Status: implemented. Row `EULER-ZXZ-ANGLES` writes this module and its test file
//! `tests/euler_zxz.rs`, and sets `status: implemented` in `spec/euler_zxz.yaml`.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn zxz_angles<T: Float>(u: &Mat2<T>) -> Result<EulerAngles<T>, Error>
//! ```
//!
//! Convention: `u = e^(i phase) Rz(phi) Rx(theta) Rz(lambda)` (the gates of `crate::gates`).
//! Ranges: `theta` in `[0, pi]`; `phi`, `lambda`, `phase` in `(-pi, pi]`. When `theta = 0`
//! (`u10 = 0` exactly) the method gives `phi = lambda`.
//!
//! Inputs, checked first (`crate::error::check_unitary`, name `"u"`): finite entries and the
//! unitarity rule (design point C4). The angles are functions of the entries of `u` (no
//! polish).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; `arg` is `Complex::arg`, `|z|` is `Complex::abs`, `cis` is
//! `Complex::cis`, `i z` is `Complex::mul_i` (exact); use `crate::linalg::at`, not indexing):
//!
//! ```text
//! det = u00 u11 - u01 u10                       (complex products, this order)
//! a0  = arg(det) * 1/2
//! w   = cis(-a0);  v10 = w u10;  v11 = w u11
//! theta  = 2 * atan2(|u10|, |u00|)
//! p = arg(v11), or 0 when both parts of v11 are 0
//! m = arg(i v10), or 0 when both parts of v10 are 0
//! phi = p + m;  lambda = p - m;  phase = a0
//! if phi > pi: phi = phi - 2 pi, phase = phase + pi;  if phi <= -pi: phi = phi + 2 pi, phase = phase + pi
//! the same two rules for lambda
//! if phase > pi: phase = phase - 2 pi
//! ```
//!
//! The entry `(1, 0)` of `Rz(phi) Rx(theta) Rz(lambda)` is `-i e^(i (phi - lambda)/2) sin(theta/2)`,
//! so `i v10` carries the angle `(phi - lambda)/2`. Angles near the ends of `(-pi, pi]` are
//! not in the fixtures, except where they are exact.

use crate::error::check_unitary;
use crate::linalg::at;
use crate::{Complex, Error, EulerAngles, Float, Mat2};

/// Extracts angles such that `u = e^(i phase) Rz(phi) Rx(theta) Rz(lambda)`.
///
/// Uses `theta = 2 atan2(|u10|, |u00|)` in `[0, pi]`; the other angles lie in
/// `(-pi, pi]`. For an exactly diagonal input, `phi = lambda`.
/// Entries must be finite and satisfy the unitarity rule: every real and imaginary
/// part of `u^dagger u - I` has magnitude at most `2^-10`. Angles are computed
/// directly from the input entries, without polishing.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `"u"` for a nonfinite entry or a
/// violation of the unitarity rule.
///
/// # Example
///
/// The identity has exactly zero angles and phase.
/// ```
/// use ricemath_unitary::Complex;
/// let u = [[Complex::one(), Complex::zero()],
///          [Complex::zero(), Complex::one()]];
/// let e = ricemath_unitary::euler_zxz::zxz_angles::<f64>(&u).unwrap();
/// for a in [e.theta, e.phi, e.lambda, e.phase] {
///     assert!(a.abs() <= 0.0);
/// }
/// ```
pub fn zxz_angles<T: Float>(u: &Mat2<T>) -> Result<EulerAngles<T>, Error> {
    check_unitary("u", u)?;
    let det = at(u, 0, 0) * at(u, 1, 1) - at(u, 0, 1) * at(u, 1, 0);
    let a0 = det.arg() * T::HALF;
    let w = Complex::cis(-a0);
    let v10 = w * at(u, 1, 0);
    let v11 = w * at(u, 1, 1);
    let theta = T::TWO * at(u, 1, 0).abs().atan2(at(u, 0, 0).abs());
    // Complex::arg maps zero (including signed zeros) to zero.
    let p = v11.arg();
    let m = v10.mul_i().arg();
    let mut phi = p + m;
    let mut lambda = p - m;
    let mut phase = a0;
    for angle in [&mut phi, &mut lambda] {
        if *angle > T::PI {
            *angle = *angle - T::TAU;
            phase = phase + T::PI;
        }
        if *angle <= -T::PI {
            *angle = *angle + T::TAU;
            phase = phase + T::PI;
        }
    }
    if phase > T::PI {
        phase = phase - T::TAU;
    }
    Ok(EulerAngles {
        theta,
        phi,
        lambda,
        phase,
    })
}
