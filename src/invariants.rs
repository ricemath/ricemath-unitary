//! The Makhlin local invariants of a two-qubit operator, and their values for Weyl chamber
//! coordinates.
//!
//! Status: implemented. Row `MAKHLIN-LOCAL-INVARIANTS` writes this module and its test file
//! `tests/invariants.rs`, and sets `status: implemented` in `spec/invariants.yaml`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn makhlin_invariants<T: Float>(u: &Mat4<T>) -> Result<[T; 3], Error>
//! pub fn makhlin_from_weyl<T: Float>(c: [T; 3]) -> Result<[T; 3], Error>
//! ```
//!
//! Convention: the result is `[re G1, im G1, G2]` with, for `m = U_B^T U_B` (`U_B` the
//! operator in the magic basis), `G1 = tr(m)^2 / (16 det u)` and
//! `G2 = re((tr(m)^2 - tr(m^2)) / (4 det u))`. Two operators are locally equivalent exactly
//! when their invariants are equal. Examples: identity `(1, 0, 3)`; CNOT `(0, 0, 1)`; SWAP
//! `(-1, 0, -3)`.
//!
//! Inputs, checked first: `makhlin_invariants`: `crate::error::check_unitary` (name `"u"`);
//! the invariants are functions of the entries of `u` (no polish). `makhlin_from_weyl`:
//! `crate::error::check_finite` for each coordinate (name `"c"`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::linalg::{at, det4, to_magic}`, not indexing):
//!
//! ```text
//! makhlin_invariants:
//!   y = crate::linalg::to_magic(u);  m_ij = sum_k y_ki y_kj (k ascending)
//!   tr = sum_k m_kk;  tr2 = sum_i sum_j m_ij m_ji  (row-major order)
//!   det = crate::linalg::det4(u);  q = conj(det) scaled by 1 / |det|^2  (|det|^2 = norm_sqr)
//!   s = tr tr
//!   G1 = (s q) scaled by 1/16;  G2 = re(((s - tr2) q) scaled by 1/4)
//! makhlin_from_weyl:
//!   t = (c0 - c1 + c2, c0 + c1 - c2, -c0 - c1 - c2, -c0 + c1 + c2)   (left to right)
//!   s1 = sum_k cis(2 t_k);  s2 = sum_k cis(4 t_k)                     (k ascending)
//!   G1 = (s1 s1) scaled by 1/16;  G2 = re(s1 s1 - s2) * 1/4
//! ```
//!
//! For `u = canonical_gate(c0, c1, c2)` both functions give the same values (route P).

use crate::complex::Complex;
use crate::error::{Error, check_finite, check_unitary};
use crate::float::Float;
use crate::linalg::{at, det4, put, to_magic};
use crate::types::Mat4;

/// Returns the Makhlin invariants `[re G1, im G1, G2]` of `u`.
///
/// With `m = U_B^T U_B` in the magic basis, `G1 = tr(m)^2 / (16 det u)` and
/// `G2 = re((tr(m)^2 - tr(m^2)) / (4 det u))`. The entries must be finite and
/// every real and imaginary part of `u^dagger u - I` must be at most `2^-10`
/// in magnitude. The invariants use the supplied entries without polishing.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `"u"` for a nonfinite entry or
/// a matrix outside the unitarity rule.
///
/// # Example
///
/// ```
/// use ricemath_unitary::{Complex, invariants::makhlin_invariants};
/// let mut identity = [[Complex::zero(); 4]; 4];
/// for (i, row) in identity.iter_mut().enumerate() {
///     row[i] = Complex::one();
/// }
/// let g = makhlin_invariants::<f64>(&identity)?;
/// for (got, want) in g.into_iter().zip([1.0, 0.0, 3.0]) {
///     assert!((got - want).abs() <= 64.0 * f64::EPSILON);
/// }
/// # Ok::<(), ricemath_unitary::Error>(())
/// ```
pub fn makhlin_invariants<T: Float>(u: &Mat4<T>) -> Result<[T; 3], Error> {
    check_unitary("u", u)?;
    let y = to_magic(u);
    let mut m = [[Complex::zero(); 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            let mut entry = Complex::zero();
            for k in 0..4 {
                entry = entry + at(&y, k, i) * at(&y, k, j);
            }
            put(&mut m, i, j, entry);
        }
    }
    let mut tr = Complex::zero();
    for k in 0..4 {
        tr = tr + at(&m, k, k);
    }
    let mut tr2 = Complex::zero();
    for i in 0..4 {
        for j in 0..4 {
            tr2 = tr2 + at(&m, i, j) * at(&m, j, i);
        }
    }
    let det = det4(u);
    let q = det.conj().scale(T::ONE / det.norm_sqr());
    let s = tr * tr;
    let g1 = (s * q).scale(T::from_f64(1.0 / 16.0));
    let g2 = ((s - tr2) * q).scale(T::from_f64(1.0 / 4.0));
    Ok([g1.re, g1.im, g2.re])
}

/// Returns `[re G1, im G1, G2]` from finite Weyl coordinates `c`.
///
/// Let `t = (c0-c1+c2, c0+c1-c2, -c0-c1-c2, -c0+c1+c2)`,
/// `s1 = sum exp(2 i t)` and `s2 = sum exp(4 i t)`. Then
/// `G1 = s1^2 / 16` and `G2 = re(s1^2 - s2) / 4`.
/// Coordinates need not lie in the Weyl chamber.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `"c"` if any coordinate is nonfinite.
///
/// # Example
///
/// ```
/// let g = ricemath_unitary::invariants::makhlin_from_weyl([0.0_f64; 3])?;
/// for (got, want) in g.into_iter().zip([1.0, 0.0, 3.0]) {
///     assert!((got - want).abs() <= f64::EPSILON);
/// }
/// # Ok::<(), ricemath_unitary::Error>(())
/// ```
pub fn makhlin_from_weyl<T: Float>(c: [T; 3]) -> Result<[T; 3], Error> {
    for coordinate in c {
        check_finite("c", coordinate)?;
    }
    let [c0, c1, c2] = c;
    let t = [c0 - c1 + c2, c0 + c1 - c2, -c0 - c1 - c2, -c0 + c1 + c2];
    let mut s1 = Complex::zero();
    let mut s2 = Complex::zero();
    for phase in t {
        s1 = s1 + Complex::cis(T::TWO * phase);
        s2 = s2 + Complex::cis(T::from_usize(4) * phase);
    }
    let s = s1 * s1;
    let g1 = s.scale(T::from_f64(1.0 / 16.0));
    let g2 = (s - s2).re * T::from_f64(1.0 / 4.0);
    Ok([g1.re, g1.im, g2])
}

/// Returns the entangling power from finite Weyl coordinates, without cancellation near zero.
///
/// # Errors
/// Returns [`Error::InvalidInput`] named `c` for nonfinite coordinates.
///
/// # Examples
/// ```
/// let p = ricemath_unitary::invariants::entangling_power_from_weyl([0.0_f64; 3])?;
/// assert!(p.abs() <= f64::EPSILON);
/// # Ok::<(), ricemath_unitary::Error>(())
/// ```
pub fn entangling_power_from_weyl<T: Float>(c: [T; 3]) -> Result<T, Error> {
    for x in c {
        check_finite("c", x)?;
    }
    let [a, b, d] = c.map(|x| {
        let s = (T::TWO * x).sin();
        s * s
    });
    Ok(T::from_f64(2.0 / 9.0) * ((a + b + d) - (a * b + b * d + d * a)))
}

/// Returns `(2/9)(1 - |G1|)` from the Makhlin invariants of the supplied entries.
///
/// # Errors
/// Returns [`Error::InvalidInput`] named `u` for inputs outside unitarity rule C4,
/// including nonfinite entries.
///
/// # Examples
/// ```
/// let u = ricemath_unitary::canonical_gate(0.0_f64, 0.0, 0.0)?;
/// assert!(ricemath_unitary::invariants::entangling_power(&u)?.abs() < 1e-14);
/// # Ok::<(), ricemath_unitary::Error>(())
/// ```
pub fn entangling_power<T: Float>(u: &Mat4<T>) -> Result<T, Error> {
    let [re, im, _] = makhlin_invariants(u)?;
    Ok(T::from_f64(2.0 / 9.0) * (T::ONE - re.hypot(im)))
}

/// Tests whether the maximum absolute difference of the three Makhlin invariants is at most `tol`.
///
/// # Errors
/// Checks `u`, then `v` against unitarity rule C4, then requires finite, nonnegative `tol`.
/// Returns [`Error::InvalidInput`] with the offending argument name.
///
/// # Examples
/// ```
/// let u = ricemath_unitary::canonical_gate(0.2_f64, 0.1, 0.0)?;
/// assert!(ricemath_unitary::invariants::locally_equivalent(&u, &u, 0.0)?);
/// # Ok::<(), ricemath_unitary::Error>(())
/// ```
pub fn locally_equivalent<T: Float>(u: &Mat4<T>, v: &Mat4<T>, tol: T) -> Result<bool, Error> {
    check_unitary("u", u)?;
    check_unitary("v", v)?;
    check_finite("tol", tol)?;
    if tol < T::ZERO {
        return Err(crate::error::invalid("tol", "must be nonnegative"));
    }
    let a = makhlin_invariants(u)?;
    let b = makhlin_invariants(v)?;
    Ok(a.into_iter().zip(b).all(|(x, y)| (x - y).abs() <= tol))
}
