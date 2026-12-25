//! ZXZ, XYX, XZX and YZY Euler angles, computed without polishing.
//! C4 is checked on the original input first. ZXZ uses `2 atan2(|u10|, |u00|)`;
//! outer angles come from phase-adjusted `u11` and `i u10`, with phase from
//! half the determinant argument. Wrapping an outer angle adds pi to the phase.

use crate::error::check_unitary;
use crate::linalg::at;
use crate::{Complex, Error, EulerAngles, Float, Mat2};

/// Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. You
/// need it when a machine can do only these turns.
///
/// Extracts angles such that `u = e^(i phase) Rz(phi) Rx(theta) Rz(lambda)`.
///
/// # Usage
///
/// Extract a Z-X-Z rotation sequence; use [`zyz_angles`](crate::zyz_angles) for Z-Y-Z.
/// `u` is a row-major one-qubit matrix with finite entries; each real and imaginary
/// component of `u^dagger u - I` must have magnitude at most `2^-10`.
/// Output angles are radians: `theta` in `[0, pi]`, the others in `(-pi, pi]`.
/// Exactly diagonal inputs give `phi = lambda`; free angles can jump near poles.
/// The supplied matrix is not polished. Keep the returned global phase when rebuilding.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `"u"` for nonfinite entries or a matrix
/// outside the unitarity rule stated above.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::{rx, zxz_angles};
/// let u = rx(0.8_f64).unwrap();
/// let e = zxz_angles(&u).unwrap();
/// assert!((e.theta - 0.8).abs() <= 64.0 * f64::EPSILON);
/// ```
///
/// # How it fits
///
/// [`rz`](crate::rz) and [`rx`](crate::rx) rebuild the gate from the angles.
/// [`zyz_angles`](crate::zyz_angles) is the form with a Y middle turn. The method is described
/// in [Euler angles](https://en.wikipedia.org/wiki/Euler_angles).
///
/// # See also
///
/// - [`zyz_angles`](crate::zyz_angles) — extract a Z-Y-Z sequence.
/// - [`u3_angles`](crate::u3_angles) — extract U3 parameters.
/// - [`rx`](crate::rx) — build the middle X rotation.
///
/// # References
///
/// - Method: `docs/methods/euler_zxz.md#zxz_angles`.
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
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
/// # Usage
/// Pass a one-qubit matrix to extract angles for an X-Y-X pulse sequence.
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
///
/// # See also
/// [`xzx_angles`].
///
/// # References
///
/// - Method: `docs/methods/euler_zxz.md#xyx_angles`.
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
pub fn xyx_angles<T: Float>(u: &Mat2<T>) -> Result<EulerAngles<T>, Error> {
    other_angles(u, 0)
}

/// Extracts `u = e^(i phase) Rx(phi) Rz(theta) Rx(lambda)`.
///
/// Hadamard conjugation `W = (X+Z)/sqrt(2)` maps X to Z, Z to X, Y to -Y.
/// No phase or angle sign change is needed. Without polishing, `theta` is in
/// `[0, pi]`, others in `(-pi, pi]`. Exactly zero rotated `u10` gives `phi = lambda`;
/// zero rotated `u11` gives `phi = -lambda`, modulo wrapping and phase adjustment
/// as in [`zxz_angles`]. Free angles may jump near poles.
///
/// # Usage
/// Pass a one-qubit matrix to extract angles for an X-Z-X pulse sequence.
///
/// # Errors
/// Returns [`Error::InvalidInput`] named `"u"` for nonfinite entries or a C4 violation.
///
/// # Examples
/// ```
/// let u = ricemath_unitary::gates::rx(0.8_f64).unwrap();
/// let e = ricemath_unitary::euler_zxz::xzx_angles(&u).unwrap();
/// assert!((e.phi - 0.4).abs() < 1e-15);
/// ```
///
/// # See also
/// [`zxz_angles`].
///
/// # References
///
/// - Method: `docs/methods/euler_zxz.md#xzx_angles`.
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
pub fn xzx_angles<T: Float>(u: &Mat2<T>) -> Result<EulerAngles<T>, Error> {
    other_angles(u, 1)
}

/// Extracts `u = e^(i phase) Ry(phi) Rz(theta) Ry(lambda)`.
///
/// Conjugates to ZXZ with `W = (I - i(X+Y+Z))/2`: Y maps to Z,
/// Z to X, X to Y, all with positive signs. Global phase is unchanged.
/// See [`xzx_angles`] for ranges and the free-angle convention.
///
/// # Usage
/// Pass a one-qubit matrix to extract angles for a Y-Z-Y pulse sequence.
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
///
/// # See also
/// [`xyx_angles`].
///
/// # References
///
/// - Method: `docs/methods/euler_zxz.md#yzy_angles`.
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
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

#[cfg(test)]
mod tests {
    use super::extract_zxz;
    use crate::{Complex, Float};

    fn c(re: f64, im: f64) -> Complex<f64> {
        Complex::new(re, im)
    }

    // The angle phi is pi to the last bit and must not be wrapped.
    #[test]
    fn phi_exactly_pi_is_kept() {
        let x = 0.001_f64;
        let y = Float::sqrt(1.0 - x * x);
        let mut endpoints = 0;
        for alpha in [
            0.1_f64, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.1, 1.2, 1.3, 1.4, 1.5,
        ] {
            let w = Complex::cis(-alpha);
            let u = [
                [w * c(x, 0.0), w * c(0.0, -y)],
                [w * c(0.0, y), w * c(-x, 0.0)],
            ];
            let e = extract_zxz(&u);
            if e.phi.to_bits() != core::f64::consts::PI.to_bits() {
                continue;
            }
            endpoints += 1;
            let expected_phase = core::f64::consts::FRAC_PI_2 - alpha;
            assert!(
                Float::abs(e.phase - expected_phase) <= 2.0 * f64::EPSILON,
                "alpha={alpha}"
            );
        }
        assert!(endpoints > 0);
    }

    // Exact entries with det 1: phi wraps once, so the phase is exactly pi and is not wrapped.
    #[test]
    fn phase_exactly_pi_is_kept() {
        let u = [[c(-0.5, -0.5), c(-0.5, 0.5)], [c(0.5, 0.5), c(-0.5, 0.5)]];
        let e = extract_zxz(&u);
        assert_eq!(e.phase.to_bits(), core::f64::consts::PI.to_bits());
        assert!(Float::abs(e.phi + core::f64::consts::FRAC_PI_2) < 1e-15);
        assert_eq!(e.lambda.to_bits(), 0.0_f64.to_bits());
    }
}
