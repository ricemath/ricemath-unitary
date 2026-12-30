//! The process fidelity, the average gate fidelity and the average gate infidelity of two
//! unitary operators.
//!
//! The specification is in spec/fidelity.yaml and the tests are in tests/fidelity.rs.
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
//!   near equality: compensate the residual products and correct the rounding of w
//!   result = ((D2 * 1/2) * (n + a)) / (n * (n + 1))
//! ```
//!
//! For unitary `u` and `v`, `D2 = 2 (d - |t|)` and the stable form equals `1 - F_avg`; it
//! keeps the relative accuracy for nearly equal operators, where `1 - F_avg` computed
//! directly loses all digits (the fixture case `near` has a tolerance relative to the value).

use crate::complex::Complex;
use crate::error::{Error, no_nan};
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
///
/// # References
///
/// - Method: `docs/methods/fidelity.md#canonical_overlap`.
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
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
///
/// # References
///
/// - Method: `docs/methods/fidelity.md#canonical_process_fidelity`.
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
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
///
/// # References
///
/// - Method: `docs/methods/fidelity.md#canonical_average_gate_infidelity`.
/// - Nielsen, M. A. (2002), A simple formula for the average gate fidelity of a quantum dynamical operation, Eq. (3), p. 1 of the arXiv PDF; formula; read through another work (nielsen2002).
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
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

/// Compensated phase-aligned residuals for near equality. Correct the radial
/// rounding error in `w`, then remove its remaining phase error using the small
/// imaginary residual overlap. All products and corrections use the caller type.
fn near_infidelity<T: Float>(
    d: usize,
    u: &[Complex<T>],
    v: &[Complex<T>],
    w: Complex<T>,
    a: T,
) -> T {
    let radial = residual_part(T::ONE, w.re, w.re, w.im, w.im) * T::HALF;
    let mut residual = [[Complex::zero(); MAX_DIM]; MAX_DIM];
    let mut phase = T::ZERO;
    for i in 0..d {
        for j in 0..d {
            let x = sat(u, i * d + j);
            let y = sat(v, i * d + j);
            let aligned = w * y;
            let r = Complex::new(
                residual_part(x.re, w.re, y.re, -w.im, y.im),
                residual_part(x.im, w.re, y.im, w.im, y.re),
            ) - aligned.scale(radial);
            phase = phase + (aligned.conj() * r).im;
            put(&mut residual, i, j, r);
        }
    }
    phase = phase / a;
    let mut sum = T::ZERO;
    for i in 0..d {
        for j in 0..d {
            let aligned = w * sat(v, i * d + j);
            let r = at(&residual, i, j) - aligned.mul_i().scale(phase);
            sum = sum + r.norm_sqr();
        }
    }
    let n = T::from_usize(d);
    ((sum * T::HALF) * (n + a)) / (n * (n + T::ONE))
}

/// Answers the question "how well does the real gate match the wanted gate?" with a score from
/// 0 to 1. You need it to rate a gate that a machine did.
///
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
/// # How it fits
///
/// [`average_gate_fidelity`] and
/// [`average_gate_infidelity`] are computed from this number.
/// Use [`phase_invariant_distance`](crate::phase_invariant_distance) when you want a distance
/// and not a score. The method is described in
/// [Fidelity](https://en.wikipedia.org/wiki/Fidelity_of_quantum_states).
///
/// # See also
///
/// - [`average_gate_fidelity`] — measure average gate agreement.
/// - [`average_gate_infidelity`] — retain accuracy for small errors.
///
/// # References
///
/// - Method: `docs/methods/fidelity.md#process_fidelity`.
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
pub fn process_fidelity<T: Float>(
    d: usize,
    u: &[Complex<T>],
    v: &[Complex<T>],
) -> Result<T, Error> {
    let (a, n) = overlap_abs(d, u, v)?;
    Ok((a / n) * (a / n))
}

/// Gives the average score of a real gate over all input states. You need it when a paper or a
/// machine report uses this score.
///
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
/// # How it fits
///
/// It is built on [`process_fidelity`]. Use
/// [`average_gate_infidelity`] when the gate is nearly perfect,
/// because 1 minus a number near 1 loses digits. The method is described in
/// [Fidelity](https://en.wikipedia.org/wiki/Fidelity_of_quantum_states).
///
/// # See also
///
/// - [`process_fidelity`] — measure process overlap.
/// - [`average_gate_infidelity`] — retain accuracy for small errors.
///
/// # References
///
/// - Method: `docs/methods/fidelity.md#average_gate_fidelity`.
/// - Nielsen, M. A. (2002), A simple formula for the average gate fidelity of a quantum dynamical operation, Eq. (3), p. 1 of the arXiv PDF; formula; read through another work (nielsen2002).
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
pub fn average_gate_fidelity<T: Float>(
    d: usize,
    u: &[Complex<T>],
    v: &[Complex<T>],
) -> Result<T, Error> {
    let (a, n) = overlap_abs(d, u, v)?;
    Ok((n * ((a / n) * (a / n)) + T::ONE) / (n + T::ONE))
}

/// Gives the size of the error of a real gate, as a number near 0 when the gate is good. You
/// need it for small errors, where a fidelity near 1 loses digits.
///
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
/// Near equality, compensated products and corrections to the rounded phase retain
/// small residuals. All arithmetic uses the caller's number type.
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
/// # How it fits
///
/// It is the small-error partner of [`average_gate_fidelity`].
/// [`process_fidelity`] gives the plain score. The method is described
/// in [Fidelity](https://en.wikipedia.org/wiki/Fidelity_of_quantum_states).
///
/// # See also
///
/// - [`average_gate_fidelity`] — measure agreement instead of error.
/// - [`phase_invariant_distance`](crate::phase_invariant_distance) — measure the phase-aligned residual norm.
///
/// # References
///
/// - Method: `docs/methods/fidelity.md#average_gate_infidelity`.
/// - Nielsen, M. A. (2002), A simple formula for the average gate fidelity of a quantum dynamical operation, Eq. (3), p. 1 of the arXiv PDF; formula; read through another work (nielsen2002).
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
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
    // Only near equality needs compensated residuals. The phase corrections
    // omit terms quadratic in their rounding-sized errors.
    if sum <= n * T::EPSILON.sqrt() && a > T::ZERO {
        return no_nan(near_infidelity(d, u, v, w, a));
    }
    no_nan(((sum * T::HALF) * (n + a)) / (n * (n + T::ONE)))
}

#[cfg(test)]
mod mutation_tests {
    use super::{product_parts, residual_part};

    // a = b = 2 - 2^-52 uses every bit of the f64 mantissa: a * b = 4 - 2^-50 + 2^-104 exactly.
    #[test]
    fn product_parts_keeps_the_exact_error_f64() {
        let a = 2.0_f64 - 2.0_f64.powi(-52);
        let want = (4.0 - 2.0_f64.powi(-50), 2.0_f64.powi(-104));
        assert_eq!(product_parts(a, a), want);
        let b = 1.0_f64 + 2.0_f64.powi(-30);
        let want = (1.0 + 2.0_f64.powi(-29), 2.0_f64.powi(-60));
        assert_eq!(product_parts(b, b), want);
    }

    // a = b = 2 - 2^-23 uses every bit of the f32 mantissa: a * b = 4 - 2^-21 + 2^-46 exactly.
    #[test]
    fn product_parts_keeps_the_exact_error_f32() {
        let a = 2.0_f32 - 2.0_f32.powi(-23);
        let want = (4.0 - 2.0_f32.powi(-21), 2.0_f32.powi(-46));
        assert_eq!(product_parts(a, a), want);
    }

    // With b = 1 + 2^-30: 1 - b^2 = -(2^-29 + 2^-60) and 2 - 2 b^2 = -(2^-28 + 2^-59), both exact.
    #[test]
    fn residual_part_adds_the_correction() {
        let b = 1.0_f64 + 2.0_f64.powi(-30);
        let one = residual_part(1.0, b, b, 0.0, 0.0);
        assert_eq!(one, -(2.0_f64.powi(-29) + 2.0_f64.powi(-60)));
        let two = residual_part(2.0, b, b, b, b);
        assert_eq!(two, -(2.0_f64.powi(-28) + 2.0_f64.powi(-59)));
    }
}

#[cfg(test)]
mod residual_tests {
    use super::residual_part;

    // Each of the two subtractions from 1 loses a tie of 2^-53. The exact result is 1 + 2^-52.
    #[test]
    fn residual_part_adds_the_errors_of_both_subtractions() {
        let t = 2.0_f64.powi(-53);
        let got = residual_part(1.0, -t, 1.0, -t, 1.0);
        assert_eq!(got.to_bits(), (1.0 + f64::EPSILON).to_bits());
    }
}

#[cfg(test)]
mod mutants_10_tests {
    use super::product_parts;

    // Full-mantissa operands from a linear congruential sequence. The exact rounding error of
    // a product is what a fused multiply-add returns, so the split product must equal it.
    #[test]
    fn product_parts_error_is_exact_for_full_mantissas() {
        let mut state: u64 = 0x2545_F491_4F6C_DD1D;
        let mut next = || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            f64::from_bits((state >> 12) | 0x3FF0_0000_0000_0000)
        };
        for _ in 0..2000 {
            let (a, b) = (next(), next());
            let (p, e) = product_parts(a, b);
            assert_eq!(p.to_bits(), (a * b).to_bits());
            assert_eq!(e.to_bits(), a.mul_add(b, -p).to_bits(), "a = {a}, b = {b}");
        }
    }

    // The same check in f32, where the exact product is held in f64.
    #[test]
    fn product_parts_error_is_exact_for_full_mantissas_f32() {
        let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut next = || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            f32::from_bits(u32::try_from(state >> 41).unwrap_or(0) & 0x007F_FFFF | 0x3F80_0000)
        };
        for _ in 0..2000 {
            let (a, b) = (next(), next());
            let (p, e) = product_parts(a, b);
            let exact = f64::from(a) * f64::from(b);
            assert_eq!(f64::from(e), exact - f64::from(p), "a = {a}, b = {b}");
        }
    }
}
