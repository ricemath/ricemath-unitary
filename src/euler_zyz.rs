//! The ZYZ Euler angles and the `U3` angles of a one-qubit operator.
//!
//! The specification is in `spec/euler_zyz.yaml` and the tests are in `tests/euler_zyz.rs`.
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

/// Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. You
/// need it when a machine can do only these turns.
///
/// The ZYZ Euler angles of a one-qubit operator:
/// `u = e^(i phase) Rz(phi) Ry(theta) Rz(lambda)`, with the gates of `crate::gates`.
///
/// # Usage
///
/// Extract a Z-Y-Z rotation sequence; use [`u3_angles`] for U3.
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
/// # Examples
///
/// ```
/// use ricemath_unitary::{ry, zyz_angles};
/// let u = ry(0.3_f64).unwrap();
/// let e = zyz_angles(&u).unwrap();
/// assert!((e.theta - 0.3).abs() <= 64.0 * f64::EPSILON);
/// assert!(e.phi.abs() <= 64.0 * f64::EPSILON);
/// assert!(e.lambda.abs() <= 64.0 * f64::EPSILON);
/// ```
///
/// # How it fits
///
/// [`rz`](crate::rz) and [`ry`](crate::ry) rebuild the gate from the angles; keep the phase.
/// [`u3_angles`] gives the same angles with a different phase.
/// [`zxz_angles`](crate::zxz_angles) is the form with an X middle turn. The method is described
/// in [Euler angles](https://en.wikipedia.org/wiki/Euler_angles).
///
/// # See also
///
/// - [`zxz_angles`](crate::zxz_angles) — extract a Z-X-Z sequence.
/// - [`u3_angles`] — extract U3 parameters with a different phase.
/// - [`ry`](crate::ry) — build the middle Y rotation.
///
/// # References
///
/// - Method: `docs/methods/euler_zyz.md#zyz_angles`.
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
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

/// Gives the three angles that you need for the `u3` gate to make the same gate. You need it
/// when a machine takes gates as `u3`.
///
/// The `U3` angles of a one-qubit operator:
/// `u = e^(i phase) U3(theta, phi, lambda)`, with the gate of `crate::gates`.
///
/// # Usage
///
/// Extract parameters for [`u3`](crate::u3); use [`zyz_angles`]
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
/// # Examples
///
/// ```
/// use ricemath_unitary::{u3, u3_angles};
/// let u = u3(0.7_f64, 0.2, -0.4).unwrap();
/// let e = u3_angles(&u).unwrap();
/// assert!((e.theta - 0.7).abs() <= 64.0 * f64::EPSILON);
/// assert!((e.phi - 0.2).abs() <= 64.0 * f64::EPSILON);
/// assert!((e.lambda + 0.4).abs() <= 64.0 * f64::EPSILON);
/// assert!(e.phase.abs() <= 64.0 * f64::EPSILON);
/// ```
///
/// # How it fits
///
/// [`u3`](crate::u3) rebuilds the gate from the first three numbers.
/// [`zyz_angles`] is the same split with the Z-Y-Z phase. The method is
/// described in [Euler angles](https://en.wikipedia.org/wiki/Euler_angles).
///
/// # See also
///
/// - [`u3`](crate::u3) — rebuild the gate apart from global phase.
/// - [`zyz_angles`] — extract a Z-Y-Z sequence.
/// - [`zxz_angles`](crate::zxz_angles) — extract a Z-X-Z sequence.
///
/// # References
///
/// - Method: `docs/methods/euler_zyz.md#u3_angles`.
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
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
/// Extracts `[a2, a1, a0, phase]` for `u = e^(i phase) Rz(a2) SX Rz(a1) SX Rz(a0)`.
///
/// # Usage
/// Pass a finite one-qubit matrix satisfying C4. Angles are in `(-pi, pi]`.
/// `SX = ((1+i, 1-i), (1-i, 1+i))/2 = e^(i pi/4) Rx(pi/2)`.
/// For U3 angles `(theta, phi, lambda, g)`, use `(phi+pi, theta+pi, lambda)`.
/// Multiplying the five factors gives `-i Rz(phi) Ry(theta) Rz(lambda)`;
/// since `U3 = e^(i(phi+lambda)/2) Rz(phi) Ry(theta) Rz(lambda)`,
/// the phase is `g + (phi+lambda)/2 + pi/2`. Each Rz angle wrap adds pi.
/// A middle angle rounded to `-pi` is moved to an interior value.
/// The input is not polished; free angles follow [`u3_angles`] at the poles.
///
/// # Errors
/// Returns [`Error::InvalidInput`] named `"u"` for nonfinite entries or a C4 violation.
///
/// # Examples
/// ```
/// let u = ricemath_unitary::gates::u3(0.8_f64, 0.2, -0.4).unwrap();
/// let a = ricemath_unitary::euler_zyz::zsx_angles(&u).unwrap();
/// assert!((a[1] - (0.8 - core::f64::consts::PI)).abs() < 1e-14);
/// ```
///
/// # See also
/// [`psx_angles`] for phase gates instead of Rz gates.
///
/// # References
///
/// - Method: `docs/methods/euler_zyz.md#zsx_angles`.
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
pub fn zsx_angles<T: Float>(u: &Mat2<T>) -> Result<[T; 4], Error> {
    sx_angles(u, false)
}

/// Extracts `[a2, a1, a0, phase]` for `u = e^(i phase) P(a2) SX P(a1) SX P(a0)`.
///
/// # Usage
/// Pass a finite one-qubit matrix satisfying C4; `P(x) = diag(1, e^(ix))`.
/// All angles are in `(-pi, pi]`, with the pole convention of [`u3_angles`].
/// Starting from [`zsx_angles`], `P(x) = e^(ix/2) Rz(x)` subtracts half the
/// sum of the three unwrapped angles from the global phase. This gives
/// `u3_phase - (theta+pi)/2`. Phase gates are periodic, so their wraps add no phase.
/// The input is not polished.
///
/// # Errors
/// Returns [`Error::InvalidInput`] named `"u"` for nonfinite entries or a C4 violation.
///
/// # Examples
/// ```
/// let u = ricemath_unitary::gates::u3(0.8_f64, 0.2, -0.4).unwrap();
/// let a = ricemath_unitary::euler_zyz::psx_angles(&u).unwrap();
/// assert!((a[3] + (0.8 + core::f64::consts::PI)/2.0).abs() < 1e-14);
/// ```
///
/// # See also
/// [`zsx_angles`] for Rz gates and the definition of SX.
///
/// # References
///
/// - Method: `docs/methods/euler_zyz.md#psx_angles`.
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
pub fn psx_angles<T: Float>(u: &Mat2<T>) -> Result<[T; 4], Error> {
    sx_angles(u, true)
}

fn sx_angles<T: Float>(u: &Mat2<T>, phase_gates: bool) -> Result<[T; 4], Error> {
    // u3_angles checks C4 on the original input before extracting any angles.
    let e = u3_angles(u)?;
    let mut phase = if phase_gates {
        e.phase - (e.theta + T::PI) * T::HALF
    } else {
        e.phase + (e.phi + e.lambda) * T::HALF + T::FRAC_PI_2
    };
    let mut wrap_phase = T::ZERO;
    let a2 = wrap_outer(e.phi + T::PI, &mut wrap_phase);
    let a1 = sx_shift(e.theta, &mut wrap_phase);
    if !phase_gates {
        phase = phase + wrap_phase;
    }
    while phase > T::PI {
        phase = phase - T::TAU;
    }
    while phase <= -T::PI {
        phase = phase + T::TAU;
    }
    Ok([a2, a1, e.lambda, phase])
}

// Decide the wrap before adding pi, which can erase a tiny positive angle.
fn sx_shift<T: Float>(angle: T, phase: &mut T) -> T {
    if angle > T::ZERO {
        *phase = *phase + T::PI;
        // Keep the rounded result inside the open lower endpoint.
        (angle - T::PI).max(-T::PI + T::EPSILON * T::PI)
    } else {
        angle + T::PI
    }
}

#[cfg(test)]
mod mutation_tests {
    use super::{arg_or_zero, wrap_outer};
    use crate::{Complex, Float};

    #[test]
    fn negative_real_argument_and_outer_endpoints() {
        let pi = core::f64::consts::PI;
        assert_eq!(arg_or_zero(Complex::real(-1.0_f64)).to_bits(), pi.to_bits());
        let mut phase = 0.0;
        assert_eq!(wrap_outer(pi, &mut phase).to_bits(), pi.to_bits());
        assert_eq!(phase.to_bits(), 0.0_f64.to_bits());
        let angle = wrap_outer(1.5 * pi, &mut phase);
        assert!(Float::abs(angle + pi * 0.5) < 1e-15);
        assert_eq!(phase.to_bits(), pi.to_bits());
    }
}

#[cfg(test)]
mod shift_tests {
    use super::sx_shift;

    #[test]
    fn a_positive_angle_adds_pi_to_the_phase() {
        let pi = core::f64::consts::PI;
        let mut phase = 0.0;
        let angle = sx_shift(pi, &mut phase);
        assert_eq!(angle.to_bits(), 0.0_f64.to_bits());
        assert_eq!(phase.to_bits(), pi.to_bits());
    }
}
