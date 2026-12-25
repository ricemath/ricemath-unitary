//! Distances between two unitary operators: the Frobenius distance and the distance up to a
//! global phase.
//!
//! The specification is in spec/distance.yaml and the tests are in tests/distance.rs.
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
use crate::error::{Error, check_dim, check_slice_unitary, check_unitary, invalid};
use crate::float::Float;
use crate::linalg::{at, put, sat};
use crate::types::Mat2;

/// Tells you how far apart two gates are, as a plain distance. A global phase counts as a
/// difference. You need it when the phase matters.
///
/// The Frobenius distance `||U - V||_F = sqrt(sum_k |u_k - v_k|^2)`.
///
/// # Usage
///
/// Compare operators when global phase matters; use
/// [`phase_invariant_distance`] to ignore it.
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
/// # How it fits
///
/// Use [`phase_invariant_distance`] when a global phase must
/// not count. [`trace_overlap`](crate::trace_overlap) gives the phase difference.
/// [`frobenius_distance_batch`](crate::frobenius_distance_batch) does many pairs in one call.
/// The method is described in [Frobenius
/// norm](https://en.wikipedia.org/wiki/Matrix_norm#Frobenius_norm).
///
/// # See also
///
/// - [`phase_invariant_distance`] — ignore global phase.
/// - [`average_gate_infidelity`](crate::average_gate_infidelity) — measure a dimensionless gate error.
///
/// # References
///
/// - Method: `docs/methods/distance.md#frobenius_distance`.
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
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

/// Tells you how far apart two gates are, and it ignores the global phase. You need it when two
/// gates that differ only by a global phase are the same for you.
///
/// The distance up to a global phase, `min_g ||U - e^(i g) V||_F`.
///
/// # Usage
///
/// Compare gates while ignoring global phase; use
/// [`frobenius_distance`] when phase differences matter.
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
/// # How it fits
///
/// It is the distance partner of [`frobenius_distance`] for the case
/// that a global phase does not matter. [`process_fidelity`](crate::process_fidelity) is the
/// score form. The method is described in [Matrix
/// norm](https://en.wikipedia.org/wiki/Matrix_norm).
///
/// # See also
///
/// - [`frobenius_distance`] — retain global phase differences.
/// - [`average_gate_infidelity`](crate::average_gate_infidelity) — convert agreement into a gate error.
///
/// # References
///
/// - Method: `docs/methods/distance.md#phase_invariant_distance`.
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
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

/// The diamond-norm distance of two unitary channels from the eigenphases of `W = U^dagger V`.
///
/// # Usage
///
/// `phases` holds 1 to 16 finite eigenphases of `W`, in radians. The phases are reduced
/// modulo `2 pi` and sorted in a fixed buffer. With `g` the largest circular gap, the arc
/// `a = 2 pi - g` holds the phases; the result is `2 sin(a / 2)` when `a < pi`, else `2`
/// (the convex hull of the eigenvalues then holds the origin). The result is in `[0, 2]`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"phases"` for a length outside `1..=16` or a nonfinite phase.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::distance::diamond_distance_from_phases;
/// let d = diamond_distance_from_phases(&[0.0_f64, 1.0]).unwrap();
/// assert!((d - 2.0 * 0.5_f64.sin()).abs() <= 1e-15);
/// ```
///
/// # See also
///
/// - [`diamond_distance_one_qubit`] — the same distance for two `2 x 2` operators.
///
/// # References
///
/// - Method: `docs/methods/distance.md#diamond_distance_from_phases`.
/// - Watrous, J. (2018), The Theory of Quantum Information; formula; not read.
pub fn diamond_distance_from_phases<T: Float>(phases: &[T]) -> Result<T, Error> {
    if phases.is_empty() || phases.len() > 16 || phases.iter().any(|p| !p.is_finite()) {
        return Err(invalid("phases", "need 1 to 16 finite phases"));
    }
    let mut buf = [T::ZERO; 16];
    let n = phases.len();
    for (slot, p) in buf.iter_mut().zip(phases) {
        let mut r = *p - T::TAU * (*p / T::TAU).floor();
        if r >= T::TAU || r < T::ZERO {
            r = T::ZERO;
        }
        *slot = r;
    }
    if let Some(used) = buf.get_mut(..n) {
        used.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
    }
    let first = buf.first().copied().unwrap_or(T::ZERO);
    let last = buf.get(n - 1).copied().unwrap_or(T::ZERO);
    let mut gap = first + T::TAU - last;
    for k in 1..n {
        let hi = buf.get(k).copied().unwrap_or(T::ZERO);
        let lo = buf.get(k - 1).copied().unwrap_or(T::ZERO);
        gap = gap.max(hi - lo);
    }
    let arc = T::TAU - gap;
    if arc < T::PI {
        Ok(T::TWO * (arc * T::HALF).sin())
    } else {
        Ok(T::TWO)
    }
}

/// The diamond-norm distance of two one-qubit unitary channels.
///
/// # Usage
///
/// `u` and `v` are `2 x 2` unitary matrices (the unitarity rule of the crate). The
/// eigenvalues of `W = U^dagger V` come from its trace and determinant, and their phases
/// go to [`diamond_distance_from_phases`]. Global phase of `u` or `v` does not change the
/// channel, and does not change the result.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"u"` or `"v"` for a nonfinite entry or a matrix outside
/// the unitarity rule, checked in that order.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::distance::diamond_distance_one_qubit;
/// use ricemath_unitary::Complex;
/// let i = [[Complex::one(), Complex::zero()], [Complex::zero(), Complex::one()]];
/// let i: [[Complex<f64>; 2]; 2] = i;
/// assert!(diamond_distance_one_qubit(&i, &i).unwrap().abs() <= 1e-15);
/// ```
///
/// # See also
///
/// - [`diamond_distance_from_phases`] — the phase form.
///
/// # References
///
/// - Method: `docs/methods/distance.md#diamond_distance_one_qubit`.
/// - Watrous, J. (2018), The Theory of Quantum Information; formula; not read.
pub fn diamond_distance_one_qubit<T: Float>(u: &Mat2<T>, v: &Mat2<T>) -> Result<T, Error> {
    check_unitary("u", u)?;
    check_unitary("v", v)?;
    let mut w = [[Complex::<T>::zero(); 2]; 2];
    for i in 0..2 {
        for j in 0..2 {
            let mut s = Complex::<T>::zero();
            for k in 0..2 {
                s = s + at(u, k, i).conj() * at(v, k, j);
            }
            put(&mut w, i, j, s);
        }
    }
    let tr = at(&w, 0, 0) + at(&w, 1, 1);
    let det = at(&w, 0, 0) * at(&w, 1, 1) - at(&w, 0, 1) * at(&w, 1, 0);
    let h = tr.scale(T::HALF);
    // (a - d)^2 / 4 + b c equals h^2 - det without the cancellation near W = I.
    let q = (at(&w, 0, 0) - at(&w, 1, 1)).scale(T::HALF);
    let disc = q * q + at(&w, 0, 1) * at(&w, 1, 0);
    let r = disc.abs();
    let mut s = if r > T::ZERO {
        Complex::cis(disc.arg() * T::HALF).scale(r.sqrt())
    } else {
        Complex::zero()
    };
    // Choose the sign of the root that adds to h, so the sum does not cancel.
    if (h.conj() * s).re < T::ZERO {
        s = -s;
    }
    let l1 = h + s;
    let n1 = l1.norm_sqr();
    let l2 = if n1 > T::ZERO {
        (det * l1.conj()).scale(T::ONE / n1)
    } else {
        h - s
    };
    diamond_distance_from_phases(&[l1.arg(), l2.arg()])
}
