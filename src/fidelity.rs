//! The process fidelity, the average gate fidelity and the average gate infidelity of two
//! unitary operators.
//!
//! Status: implemented. Row `GATE-FIDELITIES` wrote this module and its test file
//! `tests/fidelity.rs`, and set `status: implemented` in `spec/fidelity.yaml`.
//!
//! Functions (each signature is fixed; the spec file holds the formula, the input rules,
//! the citations and the routes):
//!
//! ```text
//! pub fn process_fidelity<T: Float>(d: usize, u: &[Complex<T>], v: &[Complex<T>]) -> Result<T, Error>
//! pub fn average_gate_fidelity<T: Float>(d: usize, u: &[Complex<T>], v: &[Complex<T>]) -> Result<T, Error>
//! pub fn average_gate_infidelity<T: Float>(d: usize, u: &[Complex<T>], v: &[Complex<T>]) -> Result<T, Error>
//! ```
//!
//! Convention: `t = Tr(U^dagger V)`; `F_pro = |t|^2 / d^2`;
//! `F_avg = (d F_pro + 1) / (d + 1) = (|t|^2 / d + 1) / (d + 1)`;
//! `1 - F_avg = (d^2 - |t|^2) / (d (d + 1))`, computed in the stable form below.
//!
//! Inputs: the checks of `crate::overlap::trace_overlap` (names `"d"`, `"u"`, `"v"`: `d` in
//! `1..=MAX_DIM`, `d * d` finite entries, the unitarity rule).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::linalg::sat`, not indexing; `n = T::from_usize(d)`):
//!
//! ```text
//! t = crate::overlap::trace_overlap(d, u, v)?;  a = |t| (hypot)
//! process_fidelity      = (a / n) * (a / n)
//! average_gate_fidelity = (n * ((a / n) * (a / n)) + 1) / (n + 1)
//! average_gate_infidelity:
//!   w = conj(t) scaled by 1/a, or 1 when a = 0
//!   D2 = sum_k |u_k - w v_k|^2   (norm_sqr, row-major order k = 0 .. d*d)
//!   result = ((D2 * 1/2) * (n + a)) / (n * (n + 1))
//! ```
//!
//! For unitary `u` and `v`, `D2 = 2 (d - |t|)` and the stable form equals `1 - F_avg`; it
//! keeps the relative accuracy for nearly equal operators, where `1 - F_avg` computed
//! directly loses all digits (the fixture case `near` has a tolerance relative to the value).

use crate::complex::Complex;
use crate::error::Error;
use crate::float::Float;
use crate::linalg::sat;

/// The modulus `|t|` and the dimension as a float. `trace_overlap` checks the inputs.
fn overlap_abs<T: Float>(d: usize, u: &[Complex<T>], v: &[Complex<T>]) -> Result<(T, T), Error> {
    let t = crate::overlap::trace_overlap(d, u, v)?;
    Ok((t.abs(), T::from_usize(d)))
}

/// The process fidelity `F_pro = |t|^2 / d^2` of two unitary `d x d` operators, with
/// `t = Tr(U^dagger V)`.
///
/// # Usage
///
/// Measure dimensionless process overlap, ignoring global phase; use
/// [`average_gate_fidelity`](crate::average_gate_fidelity) for the average gate score.
/// `d` is in `1..=MAX_DIM` (`MAX_DIM = 16`); `u` and `v` contain exactly `d * d`
/// finite row-major entries. Each real and imaginary component of `U^dagger U - I`
/// and `V^dagger V - I` must have magnitude at most `2^-10`.
/// Pass the matrix dimension, not the qubit count. For a small error, use
/// [`average_gate_infidelity`](crate::average_gate_infidelity) rather than subtracting a fidelity.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"d"` when `d` is outside `1..=MAX_DIM`; `"u"` or `"v"` when the
/// length is not `d * d`, an entry is NaN or infinite, or the operator is outside the
/// unitarity rule.
///
///
/// # Examples
///
/// Pauli `X` and `Z` are orthogonal, so the process fidelity is 0.
///
/// ```
/// use ricemath_unitary::process_fidelity;
/// use ricemath_unitary::Complex;
/// let x = [Complex::zero(), Complex::one(), Complex::one(), Complex::<f64>::zero()];
/// let z = [Complex::one(), Complex::zero(), Complex::zero(), Complex::new(-1.0, 0.0)];
/// let f = process_fidelity(2, &x, &z).unwrap();
/// assert!(f.abs() <= 0.0);
/// ```
///
/// # See also
///
/// - [`average_gate_fidelity`](crate::average_gate_fidelity) — measure average gate agreement.
/// - [`average_gate_infidelity`](crate::average_gate_infidelity) — retain accuracy for small errors.
pub fn process_fidelity<T: Float>(
    d: usize,
    u: &[Complex<T>],
    v: &[Complex<T>],
) -> Result<T, Error> {
    let (a, n) = overlap_abs(d, u, v)?;
    Ok((a / n) * (a / n))
}

/// The average gate fidelity `F_avg = (d F_pro + 1) / (d + 1)` of two unitary `d x d`
/// operators, with `F_pro = |t|^2 / d^2` and `t = Tr(U^dagger V)`.
///
/// # Usage
///
/// Measure dimensionless average gate agreement, ignoring global phase; use
/// [`process_fidelity`](crate::process_fidelity) for the process overlap instead.
/// `d` is in `1..=MAX_DIM` (`MAX_DIM = 16`); `u` and `v` contain exactly `d * d`
/// finite row-major entries. Each real and imaginary component of `U^dagger U - I`
/// and `V^dagger V - I` must have magnitude at most `2^-10`.
/// Pass the matrix dimension, not the qubit count. For nearly equal gates, use
/// [`average_gate_infidelity`](crate::average_gate_infidelity) instead of `1 - F_avg`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"d"` when `d` is outside `1..=MAX_DIM`; `"u"` or `"v"` when the
/// length is not `d * d`, an entry is NaN or infinite, or the operator is outside the
/// unitarity rule.
///
///
/// # Examples
///
/// For Pauli `X` and `Z`, `|t| = 0`, so the average gate fidelity is `1/3`.
///
/// ```
/// use ricemath_unitary::average_gate_fidelity;
/// use ricemath_unitary::Complex;
/// let x = [Complex::zero(), Complex::one(), Complex::one(), Complex::<f64>::zero()];
/// let z = [Complex::one(), Complex::zero(), Complex::zero(), Complex::new(-1.0, 0.0)];
/// let f = average_gate_fidelity(2, &x, &z).unwrap();
/// assert!((f - 1.0 / 3.0).abs() <= 0.0);
/// ```
///
/// # See also
///
/// - [`process_fidelity`](crate::process_fidelity) — measure process overlap.
/// - [`average_gate_infidelity`](crate::average_gate_infidelity) — retain accuracy for small errors.
pub fn average_gate_fidelity<T: Float>(
    d: usize,
    u: &[Complex<T>],
    v: &[Complex<T>],
) -> Result<T, Error> {
    let (a, n) = overlap_abs(d, u, v)?;
    Ok((n * ((a / n) * (a / n)) + T::ONE) / (n + T::ONE))
}

/// The average gate infidelity of two unitary `d x d` operators, in the stable form
/// `(D2 / 2) * (d + |t|) / (d * (d + 1))`.
///
/// # Usage
///
/// Measure a small dimensionless gate error, ignoring global phase; use
/// [`average_gate_fidelity`](crate::average_gate_fidelity) for the agreement score.
/// `d` is in `1..=MAX_DIM` (`MAX_DIM = 16`); `u` and `v` contain exactly `d * d`
/// finite row-major entries. Each real and imaginary component of `U^dagger U - I`
/// and `V^dagger V - I` must have magnitude at most `2^-10`.
/// Pass the matrix dimension, not the qubit count. This uses phase-aligned residuals;
/// subtracting the average fidelity from one loses accuracy for nearly equal gates.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"d"` when `d` is outside `1..=MAX_DIM`; `"u"` or `"v"` when the
/// length is not `d * d`, an entry is NaN or infinite, or the operator is outside the
/// unitarity rule.
///
///
/// # Examples
///
/// For Pauli `X` and `Z`, the infidelity is `2/3`.
///
/// ```
/// use ricemath_unitary::average_gate_infidelity;
/// use ricemath_unitary::Complex;
/// let x = [Complex::zero(), Complex::one(), Complex::one(), Complex::<f64>::zero()];
/// let z = [Complex::one(), Complex::zero(), Complex::zero(), Complex::new(-1.0, 0.0)];
/// let f = average_gate_infidelity(2, &x, &z).unwrap();
/// assert!((f - 2.0 / 3.0).abs() <= 0.0);
/// ```
///
/// # See also
///
/// - [`average_gate_fidelity`](crate::average_gate_fidelity) — measure agreement instead of error.
/// - [`phase_invariant_distance`](crate::phase_invariant_distance) — measure the phase-aligned residual norm.
pub fn average_gate_infidelity<T: Float>(
    d: usize,
    u: &[Complex<T>],
    v: &[Complex<T>],
) -> Result<T, Error> {
    let t = crate::overlap::trace_overlap(d, u, v)?;
    let a = t.abs();
    let n = T::from_usize(d);
    let w = if a == T::ZERO {
        Complex::one()
    } else {
        t.conj().scale(T::ONE / a)
    };
    let mut sum = T::ZERO;
    for k in 0..d * d {
        sum = sum + (sat(u, k) - w * sat(v, k)).norm_sqr();
    }
    Ok(((sum * T::HALF) * (n + a)) / (n * (n + T::ONE)))
}
