//! The Makhlin local invariants of a two-qubit operator, and their values for Weyl chamber
//! coordinates.
//!
//! The specification is in spec/invariants.yaml and the tests are in tests/invariants.rs.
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
use crate::error::{Error, check_finite, check_unitary, no_nan};
use crate::float::Float;
use crate::linalg::{at, det4, put, to_magic};
use crate::types::Mat4;

/// Gives three numbers that are the same for two gates when one-qubit gates around them are the
/// only difference. You need it to test if two two-qubit gates are of the same kind.
///
/// Returns the Makhlin invariants `[re G1, im G1, G2]` of `u`.
///
/// # Usage
///
/// Compare two-qubit gates up to local operations; use
/// [`makhlin_from_weyl`] when coordinates are already available.
/// `u` is a finite row-major `4 x 4` matrix; each real and imaginary component
/// of `u^dagger u - I` must have magnitude at most `2^-10`.
/// The dimensionless result is `[re G1, im G1, G2]`, not three Weyl angles.
/// The invariants use the supplied entries without polishing; use
/// [`kak_decompose`](crate::kak_decompose) when local factors are needed.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `"u"` for a nonfinite entry or
/// a matrix outside the unitarity rule.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::{Complex, makhlin_invariants};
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
///
/// # How it fits
///
/// [`makhlin_from_weyl`] gives the same numbers from coordinates.
/// [`weyl_coordinates`](crate::weyl_coordinates) answers the same question with three angles.
/// Use [`kak_decompose`](crate::kak_decompose) when you also need the one-qubit gates. The
/// method is described in [KAK decomposition](https://en.wikipedia.org/wiki/Cartan_decomposition).
///
/// # See also
///
/// - [`makhlin_from_weyl`] — compute the same invariants from coordinates.
/// - [`weyl_coordinates`](crate::weyl_coordinates) — describe the gate by chamber coordinates.
/// - [`kak_decompose`](crate::kak_decompose) — recover local factors as well.
///
/// # References
///
/// - Method: `docs/methods/invariants.md#makhlin_invariants`.
/// - Zhang, J.; Vala, J.; Whaley, K. B.; Sastry, S. (2003), Geometric theory of nonlocal two-qubit operations, Eqs. (28), (30), p. 8 of the arXiv PDF; formula; read through another work (zhang2003).
/// - Makhlin, Y. (2002), Nonlocal properties of two-qubit gates and mixed states, and the optimization of quantum computations; see-also; not read.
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

/// Turns the three Weyl coordinates of a gate into its three Makhlin numbers. You need it when
/// you have the coordinates and not the matrix.
///
/// Returns `[re G1, im G1, G2]` from finite Weyl coordinates `c`.
///
/// # Usage
///
/// Compute local invariants from canonical coordinates without constructing a matrix;
/// use [`makhlin_invariants`] when starting from a two-qubit operator.
/// `c` contains three finite coordinates in radians, in canonical-gate order.
/// Coordinates need not lie in the Weyl chamber. These are canonical angles, not
/// ordinary rotation half angles. The dimensionless output is `[re G1, im G1, G2]`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `"c"` if any coordinate is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::makhlin_from_weyl;
/// let g = makhlin_from_weyl([0.0_f64; 3])?;
/// for (got, want) in g.into_iter().zip([1.0, 0.0, 3.0]) {
///     assert!((got - want).abs() <= f64::EPSILON);
/// }
/// # Ok::<(), ricemath_unitary::Error>(())
/// ```
///
/// # How it fits
///
/// Use it when you hold coordinates from [`weyl_coordinates`](crate::weyl_coordinates) and no
/// matrix. [`makhlin_invariants`] takes the matrix instead. The
/// method is described in [KAK decomposition](https://en.wikipedia.org/wiki/Cartan_decomposition).
///
/// # See also
///
/// - [`makhlin_invariants`] — compute the same invariants from a matrix.
/// - [`canonical_gate`](crate::canonical_gate) — build the corresponding matrix.
/// - [`weyl_chamber`](crate::weyl_chamber) — reduce eigenvalue phases to chamber coordinates.
///
/// # References
///
/// - Method: `docs/methods/invariants.md#makhlin_from_weyl`.
/// - Zhang, J.; Vala, J.; Whaley, K. B.; Sastry, S. (2003), Geometric theory of nonlocal two-qubit operations, Eqs. (28), (30), p. 8 of the arXiv PDF; formula; read through another work (zhang2003).
/// - Makhlin, Y. (2002), Nonlocal properties of two-qubit gates and mixed states, and the optimization of quantum computations; see-also; not read.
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
    Ok([no_nan(g1.re)?, no_nan(g1.im)?, no_nan(g2)?])
}

/// Returns the entangling power from finite Weyl coordinates, without cancellation near zero.
///
/// Coordinates are canonical-gate angles in radians and need not lie in the Weyl chamber.
/// The dimensionless linear-entropy measure ranges from zero to `2/9` for unitary gates.
/// Uses `s_i = sin(2 c_i)^2` and `(2/9)(sum s_i - sum s_i s_j)`.
///
/// # Usage
///
/// Compute the entangling power when canonical coordinates `c` are already known,
/// without building a matrix. Use [`entangling_power`] when starting from a matrix.
///
/// # Errors
/// Returns [`Error::InvalidInput`] named `c` for nonfinite coordinates.
///
/// # See also
///
/// - [`entangling_power`] — compute the same measure from a matrix.
/// - [`makhlin_from_weyl`] — local invariants from the same coordinates.
///
/// # Examples
/// ```
/// let p =ricemath_unitary::invariants::entangling_power_from_weyl([0.0_f64; 3])?;
/// assert!(p.abs() <= f64::EPSILON);
/// # Ok::<(), ricemath_unitary::Error>(())
/// ```
///
/// # References
///
/// - Method: `docs/methods/invariants.md#entangling_power_from_weyl`.
/// - Zanardi, P. (2001), Entanglement of quantum evolutions; formula; not read.
/// - Balakrishnan, S.; Sankaranarayanan, R. (2010), Entangling power and local invariants of two-qubit gates; formula; not read.
pub fn entangling_power_from_weyl<T: Float>(c: [T; 3]) -> Result<T, Error> {
    for x in c {
        check_finite("c", x)?;
    }
    let [a, b, d] = c.map(|x| {
        let s = (T::TWO * x).sin();
        s * s
    });
    no_nan(T::from_f64(2.0 / 9.0) * ((a + b + d) - (a * b + b * d + d * a)))
}

/// Returns `(2/9)(1 - |G1|)` from the Makhlin invariants of the supplied entries.
///
/// The dimensionless linear-entropy measure ranges from zero to `2/9` for unitary gates.
/// Like [`makhlin_invariants`], this uses the supplied entries without polishing them;
/// accepted rounded matrices can give a result slightly outside the unitary range.
///
/// # Usage
///
/// Measure how strongly a two-qubit gate `u` entangles product states; `u` is a
/// finite row-major `4 x 4` matrix. Use [`entangling_power_from_weyl`] for coordinates.
///
/// # Errors
/// Returns [`Error::InvalidInput`] named `u` for inputs outside unitarity rule C4,
/// including nonfinite entries.
///
/// # See also
///
/// - [`entangling_power_from_weyl`] — compute the same measure from coordinates.
/// - [`makhlin_invariants`] — the invariants this measure is built from.
///
/// # Examples
/// ```
/// let u = ricemath_unitary::canonical_gate(0.0_f64, 0.0, 0.0)?;
/// assert!(ricemath_unitary::invariants::entangling_power(&u)?.abs() < 1e-14);
/// # Ok::<(), ricemath_unitary::Error>(())
/// ```
///
/// # References
///
/// - Method: `docs/methods/invariants.md#entangling_power`.
/// - Zanardi, P. (2001), Entanglement of quantum evolutions; formula; not read.
/// - Balakrishnan, S.; Sankaranarayanan, R. (2010), Entangling power and local invariants of two-qubit gates; formula; not read.
pub fn entangling_power<T: Float>(u: &Mat4<T>) -> Result<T, Error> {
    let [re, im, _] = makhlin_invariants(u)?;
    Ok(T::from_f64(2.0 / 9.0) * (T::ONE - re.hypot(im)))
}

/// Tests whether the maximum absolute difference of the three Makhlin invariants is at most `tol`.
///
/// Local equivalence ignores global phase and single-qubit operations before and after
/// a gate. `tol` is an absolute tolerance on the dimensionless invariants; zero requires
/// exact agreement of the computed values.
///
/// # Usage
///
/// Decide whether two two-qubit gates differ only by local operations and global phase.
/// `u` and `v` are unitary row-major `4 x 4` matrices; `tol` is the absolute tolerance.
///
/// # Errors
/// Checks `u`, then `v` against unitarity rule C4, then requires finite, nonnegative `tol`.
/// Returns [`Error::InvalidInput`] with the offending argument name.
///
/// # See also
///
/// - [`makhlin_invariants`] — compute the invariants that this function compares.
/// - [`entangling_power`] — a scalar measure that local equivalence preserves.
///
/// # Examples
/// ```
/// let u = ricemath_unitary::canonical_gate(0.2_f64, 0.1, 0.0)?;
/// assert!(ricemath_unitary::invariants::locally_equivalent(&u, &u, 0.0)?);
/// # Ok::<(), ricemath_unitary::Error>(())
/// ```
///
/// # References
///
/// - Method: `docs/methods/invariants.md#locally_equivalent`.
/// - Zhang, J.; Vala, J.; Whaley, K. B.; Sastry, S. (2003), Geometric theory of nonlocal two-qubit operations, Eqs. (28), (30), p. 8 of the arXiv PDF; formula; read through another work (zhang2003).
/// - Makhlin, Y. (2002), Nonlocal properties of two-qubit gates and mixed states, and the optimization of quantum computations; see-also; not read.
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
