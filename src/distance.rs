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
/// Inputs are row-major slices of `d * d` finite entries, with `d` in `1..=MAX_DIM`.
/// Both operators must satisfy the unitarity rule: the real and imaginary parts of each
/// entry of `U^dagger U - I` have magnitude at most `2^-10` (and likewise for `V`).
/// The residual squares are summed in row-major order.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"d"` for an unsupported dimension, or `"u"` or `"v"`
/// for a wrong length, a nonfinite entry, or an operator outside the unitarity rule.
/// Inputs are checked in that order.
///
/// # Example
///
/// ```
/// use ricemath_unitary::Complex;
/// let u = [Complex::one()];
/// let v = [Complex::real(-1.0_f64)];
/// let distance = ricemath_unitary::distance::frobenius_distance(1, &u, &v).unwrap();
/// assert!((distance - 2.0).abs() <= f64::EPSILON);
/// ```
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
/// With `t = Tr(U^dagger V)` and `w = conj(t) / |t|` (or `1` when `t = 0`), this
/// computes `sqrt(sum_k |u_k - w v_k|^2)` in row-major order to retain accuracy near zero.
/// Inputs are row-major slices of `d * d` finite entries, with `d` in `1..=MAX_DIM`.
/// Both operators must satisfy the unitarity rule: each real and imaginary part of
/// `U^dagger U - I` and `V^dagger V - I` has magnitude at most `2^-10`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"d"` for an unsupported dimension, or `"u"` or `"v"`
/// for a wrong length, a nonfinite entry, or an operator outside the unitarity rule.
/// Inputs are checked in that order by [`crate::overlap::trace_overlap`].
///
/// # Example
///
/// ```
/// use ricemath_unitary::Complex;
/// let u = [Complex::one()];
/// let v = [Complex::new(0.0_f64, 1.0)];
/// let distance = ricemath_unitary::distance::phase_invariant_distance(1, &u, &v).unwrap();
/// assert!(distance.abs() <= f64::EPSILON);
/// ```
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
