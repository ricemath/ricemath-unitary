//! The ZYZ Euler angles and the `U3` angles of a one-qubit operator.
//!
//! Status: implemented (spec `spec/euler_zyz.yaml`). Row `EULER-ZYZ-AND-U3-ANGLES`.
//!
//! Signatures (kept exactly; the spec file holds the formula, the input rules, the
//! citations and the routes):
//!
//! ```text
//! pub fn zyz_angles<T: Float>(u: &Mat2<T>) -> Result<EulerAngles<T>, Error>
//! pub fn u3_angles<T: Float>(u: &Mat2<T>) -> Result<EulerAngles<T>, Error>
//! ```
//!
//! Convention: `zyz_angles` gives `u = e^(i phase) Rz(phi) Ry(theta) Rz(lambda)`;
//! `u3_angles` gives `u = e^(i phase) U3(theta, phi, lambda)` (the gates of `crate::gates`).
//! Ranges: `theta` in `[0, pi]`; `phi`, `lambda`, `phase` in `(-pi, pi]`. When `theta = 0`
//! (`u10 = 0` exactly) the method gives `phi = lambda`; when `u11 = 0` exactly it gives
//! `lambda = -phi`.
//!
//! Inputs, checked first (`crate::error::check_unitary`, name `"u"`): finite entries and the
//! unitarity rule (design point C4). The angles are functions of the entries of `u` (no
//! polish), so a `u` that is unitary only up to rounding has well defined angles.
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; `arg` is `Complex::arg`, which maps a signed zero to `+0`;
//! `|z|` is `Complex::abs` (hypot); `cis` is `Complex::cis`; use `crate::linalg::at`, not
//! indexing):
//!
//! ```text
//! det = u00 u11 - u01 u10                       (complex products, this order)
//! a0  = arg(det) * 1/2
//! w   = cis(-a0);  v10 = w u10;  v11 = w u11
//! theta  = 2 * atan2(|u10|, |u00|)
//! p = arg(v11), or 0 when both parts of v11 are 0
//! m = arg(v10), or 0 when both parts of v10 are 0
//! phi = p + m;  lambda = p - m;  phase = a0
//! if phi > pi: phi = phi - 2 pi, phase = phase + pi;  if phi <= -pi: phi = phi + 2 pi, phase = phase + pi
//! the same two rules for lambda
//! if phase > pi: phase = phase - 2 pi
//! u3_angles: the same theta, phi, lambda; phase = phase - (phi + lambda) * 1/2, then
//!            if > pi: - 2 pi; if <= -pi: + 2 pi
//! ```
//!
//! The naive `theta = 2 acos(|u00|)` loses half the digits near `theta = 0`; the fixture rows
//! of the case `small` fail it. Angles near the ends of `(-pi, pi]` are not in the fixtures
//! (the result jumps by `2 pi` there), except where they are exact.

use crate::complex::Complex;
use crate::error::{Error, check_unitary};
use crate::float::Float;
use crate::linalg::at;
use crate::types::{EulerAngles, Mat2};

/// `arg(z)`, or 0 when both parts are 0.
fn arg_or_zero<T: Float>(z: Complex<T>) -> T {
    if z.re == T::ZERO && z.im == T::ZERO {
        T::ZERO
    } else {
        z.arg()
    }
}

/// The outer-angle rule: subtract or add `2 pi`, and add `pi` to `phase` when that happens.
///
/// The second test sees the updated angle, as in the module doc.
fn wrap_outer<T: Float>(mut angle: T, phase: &mut T) -> T {
    if angle > T::PI {
        angle = angle - T::TAU;
        *phase = *phase + T::PI;
    }
    if angle <= -T::PI {
        angle = angle + T::TAU;
        *phase = *phase + T::PI;
    }
    angle
}

/// The ZYZ Euler angles of a one-qubit operator:
/// `u = e^(i phase) Rz(phi) Ry(theta) Rz(lambda)`, with the gates of `crate::gates`.
///
/// # Usage
///
/// Extract a Z-Y-Z rotation sequence; use [`u3_angles`](crate::u3_angles) for U3.
/// `u` is a row-major one-qubit matrix with finite entries; each real and imaginary
/// component of `u^dagger u - I` must have magnitude at most `2^-10`.
/// Output angles are radians: `theta` in `[0, pi]`, the others in `(-pi, pi]`.
/// Exactly zero `u10` gives `phi = lambda`; exactly zero `u11` gives `lambda = -phi`.
/// The supplied matrix is not polished. Keep the returned global phase when rebuilding.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"u"` for a NaN or infinite entry, or a matrix outside the
/// unitarity rule.
///
///
/// # Examples
///
/// ```
/// use ricemath_unitary::zyz_angles;
/// use ricemath_unitary::{Complex, Mat2};
/// // The identity. Every angle is 0.
/// let u: Mat2<f64> = [
///     [Complex::one(), Complex::zero()],
///     [Complex::zero(), Complex::one()],
/// ];
/// let e = zyz_angles(&u).unwrap();
/// assert!(e.theta.abs() <= 0.0 && e.phi.abs() <= 0.0);
/// assert!(e.lambda.abs() <= 0.0 && e.phase.abs() <= 0.0);
/// ```
///
/// # See also
///
/// - [`zxz_angles`](crate::zxz_angles) — extract a Z-X-Z sequence.
/// - [`u3_angles`](crate::u3_angles) — extract U3 parameters with a different phase.
/// - [`ry`](crate::ry) — build the middle Y rotation.
pub fn zyz_angles<T: Float>(u: &Mat2<T>) -> Result<EulerAngles<T>, Error> {
    check_unitary("u", u)?;
    let det = at(u, 0, 0) * at(u, 1, 1) - at(u, 0, 1) * at(u, 1, 0);
    let a0 = det.arg() * T::HALF;
    let w = Complex::cis(-a0);
    let v10 = w * at(u, 1, 0);
    let v11 = w * at(u, 1, 1);
    let theta = T::TWO * at(u, 1, 0).abs().atan2(at(u, 0, 0).abs());
    let p = arg_or_zero(v11);
    let m = arg_or_zero(v10);
    let mut phase = a0;
    let phi = wrap_outer(p + m, &mut phase);
    let lambda = wrap_outer(p - m, &mut phase);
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

/// The `U3` angles of a one-qubit operator:
/// `u = e^(i phase) U3(theta, phi, lambda)`, with the gate of `crate::gates`.
///
/// # Usage
///
/// Extract parameters for [`u3`](crate::u3); use [`zyz_angles`](crate::zyz_angles)
/// for a product of Z-Y-Z rotations, whose global phase differs.
/// `u` is a row-major one-qubit matrix with finite entries; each real and imaginary
/// component of `u^dagger u - I` must have magnitude at most `2^-10`.
/// Output angles are radians: `theta` in `[0, pi]`, the others in `(-pi, pi]`.
/// The ZYZ pole conventions apply: zero `u10` gives `phi = lambda`, zero `u11`
/// gives `lambda = -phi`. Keep `phase`; the supplied matrix is not polished.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"u"` for a NaN or infinite entry, or a matrix outside the
/// unitarity rule.
///
///
/// # Examples
///
/// ```
/// use ricemath_unitary::u3_angles;
/// use ricemath_unitary::{Complex, Mat2};
/// // `U3(0, 0, 0)` is the identity, so every angle is 0.
/// let u: Mat2<f64> = [
///     [Complex::one(), Complex::zero()],
///     [Complex::zero(), Complex::one()],
/// ];
/// let e = u3_angles(&u).unwrap();
/// assert!(e.theta.abs() <= 0.0 && e.phi.abs() <= 0.0);
/// assert!(e.lambda.abs() <= 0.0 && e.phase.abs() <= 0.0);
/// ```
///
/// # See also
///
/// - [`u3`](crate::u3) — rebuild the gate apart from global phase.
/// - [`zyz_angles`](crate::zyz_angles) — extract a Z-Y-Z sequence.
/// - [`zxz_angles`](crate::zxz_angles) — extract a Z-X-Z sequence.
pub fn u3_angles<T: Float>(u: &Mat2<T>) -> Result<EulerAngles<T>, Error> {
    let mut e = zyz_angles(u)?;
    e.phase = e.phase - (e.phi + e.lambda) * T::HALF;
    if e.phase > T::PI {
        e.phase = e.phase - T::TAU;
    }
    if e.phase <= -T::PI {
        e.phase = e.phase + T::TAU;
    }
    Ok(e)
}
