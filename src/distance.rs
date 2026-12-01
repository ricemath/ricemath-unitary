//! Distances between two unitary operators: the Frobenius distance and the distance up to a
//! global phase.
//!
//! Status: implemented. Row `UNITARY-DISTANCES` writes this module and its test file
//! `tests/distance.rs`, and sets `status: implemented` in `spec/distance.yaml`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn frobenius_distance<T: Float>(d: usize, u: &[Complex<T>], v: &[Complex<T>]) -> Result<T, Error>
//! pub fn phase_invariant_distance<T: Float>(d: usize, u: &[Complex<T>], v: &[Complex<T>]) -> Result<T, Error>
//! ```
//!
//! Convention: `frobenius_distance = ||U - V||_F`; `phase_invariant_distance =
//! min_g ||U - e^(i g) V||_F`, reached at `e^(i g) = conj(t) / |t|`, `t = Tr(U^dagger V)`.
//! For unitary operators the second one is `sqrt(2 (d - |t|))`.
//!
//! Inputs, checked first: `d` (`crate::error::check_dim`, `"d"`), then `u` and `v`
//! (`crate::error::check_slice_unitary`, `"u"`, `"v"`: `d * d` finite entries, the unitarity
//! rule). `phase_invariant_distance` may call `crate::overlap::trace_overlap`, which makes
//! the same checks in the same order.
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::linalg::sat`, not indexing):
//!
//! ```text
//! frobenius_distance       = sqrt(sum_k |u_k - v_k|^2)        (norm_sqr, row-major order)
//! phase_invariant_distance:
//!   t = crate::overlap::trace_overlap(d, u, v)?;  a = |t| (hypot)
//!   w = conj(t) scaled by 1/a, or 1 when a = 0
//!   result = sqrt(sum_k |u_k - w v_k|^2)                       (norm_sqr, row-major order)
//! ```
//!
//! The form `sqrt(2 (d - |t|))` loses half the digits for nearly equal operators (the
//! square root of a difference of nearly equal numbers); the fixture rows of the case `near`
//! fail it.

use crate::complex::Complex;
use crate::error::{Error, check_dim, check_slice_unitary};
use crate::float::Float;
use crate::linalg::sat;

/// The Frobenius distance `||U - V||_F = sqrt(sum_k |u_k - v_k|^2)`.
///
/// # Usage
///
/// Compare operators when global phase matters; use
/// [`phase_invariant_distance`](crate::phase_invariant_distance) to ignore it.
/// `d` is in `1..=MAX_DIM` (`MAX_DIM = 16`); `u` and `v` are row-major slices of
/// exactly `d * d` finite entries. Each real and imaginary component of
/// `U^dagger U - I` and `V^dagger V - I` must have magnitude at most `2^-10`.
/// The distance is dimensionless. Pass the matrix dimension, not the qubit count;
/// a global phase difference can give a nonzero distance.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"d"` for an unsupported dimension, or `"u"` or `"v"`
/// for a wrong length, a nonfinite entry, or an operator outside the unitarity rule.
/// Inputs are checked in that order.
///
///
/// # Examples
///
/// ```
/// use ricemath_unitary::frobenius_distance;
/// use ricemath_unitary::Complex;
/// let u = [Complex::one()];
/// let v = [Complex::real(-1.0_f64)];
/// let distance = frobenius_distance(1, &u, &v).unwrap();
/// assert!((distance - 2.0).abs() <= f64::EPSILON);
/// ```
///
/// # See also
///
/// - [`phase_invariant_distance`](crate::phase_invariant_distance) — ignore global phase.
/// - [`average_gate_infidelity`](crate::average_gate_infidelity) — measure a dimensionless gate error.
pub fn frobenius_distance<T: Float>(
    d: usize,
    u: &[Complex<T>],
    v: &[Complex<T>],
) -> Result<T, Error> {
    check_dim("d", d)?;
    check_slice_unitary("u", d, u)?;
    check_slice_unitary("v", d, v)?;
    let mut sum = T::ZERO;
    for k in 0..d * d {
        sum = sum + (sat(u, k) - sat(v, k)).norm_sqr();
    }
    Ok(sum.sqrt())
}

/// The distance up to a global phase, `min_g ||U - e^(i g) V||_F`.
///
/// # Usage
///
/// Compare gates while ignoring global phase; use
/// [`frobenius_distance`](crate::frobenius_distance) when phase differences matter.
/// `d` is in `1..=MAX_DIM` (`MAX_DIM = 16`); `u` and `v` are row-major slices of
/// exactly `d * d` finite entries. Each real and imaginary component of
/// `U^dagger U - I` and `V^dagger V - I` must have magnitude at most `2^-10`.
/// The distance is dimensionless. Pass the matrix dimension, not the qubit count.
/// Residuals retain accuracy near zero; avoid substituting `sqrt(2 (d - |t|))`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"d"` for an unsupported dimension, or `"u"` or `"v"`
/// for a wrong length, a nonfinite entry, or an operator outside the unitarity rule.
/// Inputs are checked in that order by [`crate::overlap::trace_overlap`].
///
///
/// # Examples
///
/// ```
/// use ricemath_unitary::phase_invariant_distance;
/// use ricemath_unitary::Complex;
/// let u = [Complex::one()];
/// let v = [Complex::new(0.0_f64, 1.0)];
/// let distance = phase_invariant_distance(1, &u, &v).unwrap();
/// assert!(distance.abs() <= f64::EPSILON);
/// ```
///
/// # See also
///
/// - [`frobenius_distance`](crate::frobenius_distance) — retain global phase differences.
/// - [`average_gate_infidelity`](crate::average_gate_infidelity) — convert agreement into a gate error.
pub fn phase_invariant_distance<T: Float>(
    d: usize,
    u: &[Complex<T>],
    v: &[Complex<T>],
) -> Result<T, Error> {
    let t = crate::overlap::trace_overlap(d, u, v)?;
    let a = t.abs();
    let w = if a > T::ZERO {
        t.conj().scale(T::ONE / a)
    } else {
        Complex::one()
    };
    let mut sum = T::ZERO;
    for k in 0..d * d {
        sum = sum + (sat(u, k) - w * sat(v, k)).norm_sqr();
    }
    Ok(sum.sqrt())
}
