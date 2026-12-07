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
use crate::linalg::{at, put, sat};
use crate::types::MAX_DIM;

/// Validate both arguments before subtracting, then form sine and cosine pairs.
fn canonical_trig<T: Float>(c: [T; 3], e: [T; 3]) -> Result<[(T, T); 3], Error> {
    for (name, coordinates) in [("c", c), ("e", e)] {
        for value in coordinates {
            crate::error::check_finite(name, value)?;
        }
    }
    let [a, b, d] = c;
    let [x, y, z] = e;
    Ok([x - a, y - b, z - d].map(|v| (v.sin(), v.cos())))
}

/// Return a finite scalar or report arithmetic overflow.
fn canonical_result<T: Float>(value: T) -> Result<T, Error> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(crate::error::no_value("non-finite canonical fidelity"))
    }
}

/// Trace overlap `Tr(Can(c)^dagger Can(e))` from canonical coordinates.
/// # Usage
/// Pass finite angles in radians, using `Can(c) = exp(i(c0 XX + c1 YY + c2 ZZ))`.
/// Coordinates need not lie in the Weyl chamber. No matrix construction is needed.
/// # Errors
/// Returns [`Error::InvalidInput`] for non-finite entries, checking `"c"` before `"e"`.
/// Returns [`Error::NoValue`] if subtraction or the result is non-finite.
/// # Examples
/// ```
/// use ricemath_unitary::fidelity::canonical_overlap;
/// let z = canonical_overlap([0.0_f64; 3], [0.0; 3]).unwrap();
/// assert!((z.re - 4.0).abs() <= f64::EPSILON);
/// ```
/// # See also
/// [`canonical_process_fidelity`], [`crate::overlap::trace_overlap`].
pub fn canonical_overlap<T: Float>(c: [T; 3], e: [T; 3]) -> Result<Complex<T>, Error> {
    let [(sa, ca), (sb, cb), (sc, cc)] = canonical_trig(c, e)?;
    let four = T::from_usize(4);
    Ok(Complex::new(
        canonical_result(four * (ca * cb * cc))?,
        canonical_result(four * (sa * sb * sc))?,
    ))
}

/// Process fidelity of two canonical gates, `|Tr(Can(c)^dagger Can(e))|^2 / 16`.
/// # Usage
/// Pass finite canonical coordinates in radians. The result ignores global phase.
/// Use [`canonical_average_gate_infidelity`] to retain accuracy near equality.
/// # Errors
/// Returns [`Error::InvalidInput`] for non-finite entries, checking `"c"` before `"e"`.
/// Returns [`Error::NoValue`] for a non-finite result.
/// # Examples
/// ```
/// use ricemath_unitary::fidelity::canonical_process_fidelity;
/// let f = canonical_process_fidelity([0.0_f64; 3], [0.0; 3]).unwrap();
/// assert!((f - 1.0).abs() <= f64::EPSILON);
/// ```
/// # See also
/// [`canonical_overlap`], [`process_fidelity`].
pub fn canonical_process_fidelity<T: Float>(c: [T; 3], e: [T; 3]) -> Result<T, Error> {
    let [(sa, ca), (sb, cb), (sc, cc)] = canonical_trig(c, e)?;
    canonical_result(ca * ca * cb * cb * cc * cc + sa * sa * sb * sb * sc * sc)
}

/// Average gate infidelity of canonical gates, evaluated without subtracting from one.
/// # Usage
/// Pass finite canonical coordinates in radians. The stable sine-square expression
/// retains relative accuracy for nearly equal coordinates. The range is `0..=4/5`.
/// # Errors
/// Returns [`Error::InvalidInput`] for non-finite entries, checking `"c"` before `"e"`.
/// Returns [`Error::NoValue`] for a non-finite result.
/// # Examples
/// ```
/// use ricemath_unitary::fidelity::canonical_average_gate_infidelity;
/// let f = canonical_average_gate_infidelity([0.0_f64; 3], [1e-9, 0.0, 0.0]).unwrap();
/// assert!((f / 8e-19 - 1.0).abs() <= 1e-14);
/// ```
/// # See also
/// [`canonical_process_fidelity`], [`average_gate_infidelity`].
pub fn canonical_average_gate_infidelity<T: Float>(c: [T; 3], e: [T; 3]) -> Result<T, Error> {
    let [(sa, ca), (sb, cb), (sc, _)] = canonical_trig(c, e)?;
    let (sa2, ca2, sb2, cb2, sc2) = (sa * sa, ca * ca, sb * sb, cb * cb, sc * sc);
    let s = sa2 + ca2 * sb2 + ca2 * cb2 * sc2 - sa2 * sb2 * sc2;
    canonical_result(T::from_usize(4) * s / T::from_usize(5))
}

/// The modulus `|t|` and the dimension as a float. `trace_overlap` checks the inputs.
fn overlap_abs<T: Float>(d: usize, u: &[Complex<T>], v: &[Complex<T>]) -> Result<(T, T), Error> {
    let t = crate::overlap::trace_overlap(d, u, v)?;
    Ok((t.abs(), T::from_usize(d)))
}

/// Product and its rounding error, using only the caller's floating-point type.
/// Inputs are bounded unitary entries or a unit-modulus phase, so splitting cannot overflow.
fn product_parts<T: Float>(a: T, b: T) -> (T, T) {
    let splitter = T::from_u32((1 << T::MANTISSA_DIGITS.div_ceil(2)) + 1);
    let ca = splitter * a;
    let cb = splitter * b;
    let ah = ca - (ca - a);
    let bh = cb - (cb - b);
    let al = a - ah;
    let bl = b - bh;
    let p = a * b;
    (p, ((ah * bh - p) + ah * bl + al * bh) + al * bl)
}

/// Sum and its rounding error without assuming an ordering of the operands.
fn sum_parts<T: Float>(a: T, b: T) -> (T, T) {
    let s = a + b;
    let b_used = s - a;
    (s, (a - (s - b_used)) + (b - b_used))
}

/// Evaluate `a - b*c - e*f` retaining small residuals after cancellation.
fn residual_part<T: Float>(a: T, b: T, c: T, e: T, f: T) -> T {
    let (p, pe) = product_parts(b, c);
    let (q, qe) = product_parts(e, f);
    let (s, se) = sum_parts(a, -p);
    let (r, re) = sum_parts(s, -q);
    r + (((se - pe) - qe) + re)
}

/// Near equality, the traceless anti-Hermitian part of `U^dagger (U - w V)`
/// is the relative polar displacement with its global phase removed. Its squared
/// norm divided by `d + 1` gives infidelity to second order. Compensated residuals
/// keep the error proportional to the displacement rather than to unit entries.
fn near_infidelity<T: Float>(d: usize, u: &[Complex<T>], v: &[Complex<T>], w: Complex<T>) -> T {
    let mut residual = [[Complex::zero(); MAX_DIM]; MAX_DIM];
    for i in 0..d {
        for j in 0..d {
            let a = sat(u, i * d + j);
            let b = sat(v, i * d + j);
            put(
                &mut residual,
                i,
                j,
                Complex::new(
                    residual_part(a.re, w.re, b.re, -w.im, b.im),
                    residual_part(a.im, w.re, b.im, w.im, b.re),
                ),
            );
        }
    }
    let mut relative = [[Complex::zero(); MAX_DIM]; MAX_DIM];
    let mut trace = T::ZERO;
    for i in 0..d {
        for j in 0..d {
            let mut b = Complex::zero();
            for k in 0..d {
                b = b + sat(u, k * d + i).conj() * at(&residual, k, j);
            }
            put(&mut relative, i, j, b);
            if i == j {
                trace = trace + b.im;
            }
        }
    }
    let mean = trace / T::from_usize(d);
    let mut sum = T::ZERO;
    for i in 0..d {
        for j in 0..d {
            let mut b = (at(&relative, i, j) - at(&relative, j, i).conj()).scale(T::HALF);
            if i == j {
                b.im = b.im - mean;
            }
            sum = sum + b.norm_sqr();
        }
    }
    sum / T::from_usize(d + 1)
}

/// The process fidelity `F_pro = |t|^2 / d^2` of two unitary `d x d` operators, with
/// `t = Tr(U^dagger V)`.
///
/// # Usage
///
/// Measure dimensionless process overlap, ignoring global phase; use
/// [`average_gate_fidelity`] for the average gate score.
/// `d` is in `1..=MAX_DIM` (`MAX_DIM = 16`); `u` and `v` contain exactly `d * d`
/// finite row-major entries. Each real and imaginary component of `U^dagger U - I`
/// and `V^dagger V - I` must have magnitude at most `2^-10`.
/// Pass the matrix dimension, not the qubit count. For a small error, use
/// [`average_gate_infidelity`] rather than subtracting a fidelity.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"d"` when `d` is outside `1..=MAX_DIM`; `"u"` or `"v"` when the
/// length is not `d * d`, an entry is NaN or infinite, or the operator is outside the
/// unitarity rule.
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
/// - [`average_gate_fidelity`] — measure average gate agreement.
/// - [`average_gate_infidelity`] — retain accuracy for small errors.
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
/// [`process_fidelity`] for the process overlap instead.
/// `d` is in `1..=MAX_DIM` (`MAX_DIM = 16`); `u` and `v` contain exactly `d * d`
/// finite row-major entries. Each real and imaginary component of `U^dagger U - I`
/// and `V^dagger V - I` must have magnitude at most `2^-10`.
/// Pass the matrix dimension, not the qubit count. For nearly equal gates, use
/// [`average_gate_infidelity`] instead of `1 - F_avg`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"d"` when `d` is outside `1..=MAX_DIM`; `"u"` or `"v"` when the
/// length is not `d * d`, an entry is NaN or infinite, or the operator is outside the
/// unitarity rule.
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
/// - [`process_fidelity`] — measure process overlap.
/// - [`average_gate_infidelity`] — retain accuracy for small errors.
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
/// [`average_gate_fidelity`] for the agreement score.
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
/// - [`average_gate_fidelity`] — measure agreement instead of error.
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
    // The tangent approximation has relative truncation error O(D2). Restrict
    // it to rounding-sized defects and D2 so that error stays at caller precision.
    if sum <= n * T::EPSILON
        && crate::linalg::defect_slice(d, u) <= T::from_usize(16) * T::EPSILON
        && crate::linalg::defect_slice(d, v) <= T::from_usize(16) * T::EPSILON
    {
        return Ok(near_infidelity(d, u, v, w));
    }
    Ok(((sum * T::HALF) * (n + a)) / (n * (n + T::ONE)))
}
