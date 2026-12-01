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
    Ok(extract_zxz(u))
}

fn extract_zxz<T: Float>(u: &Mat2<T>) -> EulerAngles<T> {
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
    EulerAngles {
        theta,
        phi,
        lambda,
        phase,
    }
}

/// Extracts `u = e^(i phase) Rx(phi) Ry(theta) Rx(lambda)`.
///
/// Conjugates to ZXZ with `W = (I + i(X+Y+Z))/2`: X maps to Z,
/// Y to X, Z to Y, all with positive signs. Conjugation preserves global phase.
/// See [`xzx_angles`] for ranges and the free-angle convention.
///
/// # Errors
/// Returns [`Error::InvalidInput`] named `"u"` for nonfinite entries or a C4 violation.
///
/// # Examples
/// ```
/// let u = ricemath_unitary::gates::rx(0.8_f64).unwrap();
/// let e = ricemath_unitary::euler_zxz::xyx_angles(&u).unwrap();
/// assert!(e.theta.abs() < 1e-15);
/// ```
pub fn xyx_angles<T: Float>(u: &Mat2<T>) -> Result<EulerAngles<T>, Error> {
    other_angles(u, 0)
}

/// Extracts `u = e^(i phase) Rx(phi) Rz(theta) Rx(lambda)`.
///
/// Conjugates with the Hadamard `W = (X+Z)/sqrt(2)`: X maps to Z,
/// Z to X, Y to -Y. Global phase is unchanged; no angle sign changes are needed.
/// `theta` lies in `[0, pi]`; other angles lie in `(-pi, pi]`.
/// Extraction uses the rotated entries directly, without polishing. At exactly
/// zero rotated off-diagonal entry, `phi = lambda`; at exactly zero rotated
/// diagonal entry, `phi = -lambda`, modulo wrapping with the phase adjustment
/// of [`zxz_angles`]. Near a pole the free angles may be discontinuous.
///
/// # Errors
/// Returns [`Error::InvalidInput`] named `"u"` for nonfinite entries or a C4 violation.
/// The original input is checked before conjugation.
///
/// # Examples
/// ```
/// let u = ricemath_unitary::gates::rx(0.8_f64).unwrap();
/// let e = ricemath_unitary::euler_zxz::xzx_angles(&u).unwrap();
/// assert!((e.phi - 0.4).abs() < 1e-15);
/// ```
pub fn xzx_angles<T: Float>(u: &Mat2<T>) -> Result<EulerAngles<T>, Error> {
    other_angles(u, 1)
}

/// Extracts `u = e^(i phase) Ry(phi) Rz(theta) Ry(lambda)`.
///
/// Conjugates to ZXZ with `W = (I - i(X+Y+Z))/2`: Y maps to Z,
/// Z to X, X to Y, all with positive signs. Global phase is unchanged.
/// See [`xzx_angles`] for ranges and the free-angle convention.
///
/// # Errors
/// Returns [`Error::InvalidInput`] named `"u"` for nonfinite entries or a C4 violation.
///
/// # Examples
/// ```
/// let u = ricemath_unitary::gates::ry(0.8_f64).unwrap();
/// let e = ricemath_unitary::euler_zxz::yzy_angles(&u).unwrap();
/// assert!((e.lambda - 0.4).abs() < 1e-15);
/// ```
pub fn yzy_angles<T: Float>(u: &Mat2<T>) -> Result<EulerAngles<T>, Error> {
    other_angles(u, 2)
}

fn other_angles<T: Float>(u: &Mat2<T>, basis: u8) -> Result<EulerAngles<T>, Error> {
    check_unitary("u", u)?;
    let (a, b, c, d) = (at(u, 0, 0), at(u, 0, 1), at(u, 1, 0), at(u, 1, 1));
    // u = t I + x X + y Y + z Z; conjugation permutes the Pauli coefficients.
    let t = (a + d).scale(T::HALF);
    let x = (b + c).scale(T::HALF);
    let y = (b - c).mul_i().scale(T::HALF);
    let z = (a - d).scale(T::HALF);
    let (outer, middle, third) = match basis {
        0 => (x, y, z),
        1 => (x, z, -y),
        _ => (y, z, x),
    };
    Ok(extract_zxz(&[
        [t + outer, middle - third.mul_i()],
        [middle + third.mul_i(), t - outer],
    ]))
}
