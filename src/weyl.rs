//! The Weyl chamber coordinates of a two-qubit operator (its local equivalence class).
//!
//! The specification is in spec/weyl.yaml and the tests are in tests/weyl.rs.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn weyl_coordinates<T: Float>(u: &Mat4<T>) -> Result<[T; 3], Error>
//! ```
//!
//! Convention: `c = [c0, c1, c2]` with `u = e^(i g) k1 Can(c0, c1, c2) k2`, `k1`, `k2` products
//! of one-qubit operators, `Can(a, b, c) = exp(i (a XX + b YY + c ZZ))`, and
//! `pi/4 >= c0 >= c1 >= |c2|` (design point C8: `c0` can be above `pi/4` by at most
//! `2^12 eps`). Examples: identity `(0, 0, 0)`; CNOT and CZ `(pi/4, 0, 0)`; iSWAP
//! `(pi/4, pi/4, 0)`; SWAP `(pi/4, pi/4, pi/4)`; sqrt(SWAP) `(pi/8, pi/8, pi/8)`.
//!
//! Inputs: the checks of `crate::special::special_unitary` (name `"u"`: finite entries and
//! the unitarity rule). The coordinates are those of the unitary polar factor of `u`.
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; call the seed functions, do not write them again):
//!
//! ```text
//! (x, _) = crate::special::special_unitary(u)?          (polish, det(x) = 1)
//! y  = crate::special::magic_basis(&x)?                  (Q^dagger x Q)
//! m  = y^T y:  m_ij = sum_k y_ki y_kj  (k ascending; complex products)
//! e  = crate::symunitary::symmetric_unitary_eigen(&m)    (an error here: Error::NoValue)
//! r  = crate::chamber::weyl_chamber(e.phases)            (an error here: Error::NoValue)
//! return r.c
//! ```
//!
//! The coordinates are Lipschitz in `u` (the phases of a unitary matrix are well
//! conditioned); the snap rule of `chamber` makes the sign of `c2` stable on the face
//! `c0 = pi/4`.
//! Also: the CNOT count and the perfect-entangler test (`spec/weyl_class.yaml`).

use crate::complex::Complex;
use crate::error::{Error, check_finite, invalid};
use crate::float::Float;
use crate::linalg::{at, mul, put};
use crate::types::Mat4;

/// Tells where a two-qubit gate is in the Weyl chamber. You need it to know how much the gate
/// entangles the qubits, or to see if two gates are the same up to one-qubit gates.
///
/// The local equivalence coordinates `c` of a two-qubit operator:
/// `u = e^(i g) k1 exp(i (c0 XX + c1 YY + c2 ZZ)) k2`, with local `k1`, `k2`.
///
/// Returns `pi/4 >= c0 >= c1 >= |c2|`, allowing the chamber face tolerance of
/// `4096 eps` on `c0`. Coordinates come from the eigenphases of `y^T y`, where
/// `y` is the special unitary polar factor in the magic basis.
/// Input entries must be finite and satisfy the unitarity rule (defect at most
/// `2^-10` per real and imaginary component). Accepted rounded inputs are polished
/// to their unitary polar factor before extracting coordinates.
///
/// # Usage
///
/// Use it to find which two-qubit gates are equal up to one-qubit gates and a global phase.
/// If you also need the one-qubit gates, use the KAK decomposition instead.
/// `u` is a row-major `4 x 4` unitary: finite, defect at most `2^-10`.
/// The result is in radians for `exp(i (c0 XX + c1 YY + c2 ZZ))`, with no factor of 1/2 and
/// not in units of pi. `c2` can be negative. Compare coordinates with a tolerance.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"u"` for nonfinite entries or a matrix outside
/// the unitarity rule. [`Error::NoValue`] if polishing, the eigen decomposition or
/// chamber reduction fails.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::{Complex, weyl_coordinates};
/// let mut identity = [[Complex::zero(); 4]; 4];
/// for (k, row) in identity.iter_mut().enumerate() {
///     row[k] = Complex::one();
/// }
/// let c = weyl_coordinates::<f64>(&identity).unwrap();
/// // The identity has coordinates (0, 0, 0), within 64 machine epsilons.
/// assert!(c.into_iter().all(|x| x.abs() <= 64.0 * f64::EPSILON));
/// ```
///
/// # How it fits
///
/// [`kak_decompose`](crate::kak_decompose) gives these numbers and the one-qubit gates.
/// [`makhlin_invariants`](crate::makhlin_invariants) is another test for the same question.
/// [`canonical_gate`](crate::canonical_gate) builds a gate from the numbers. The method is
/// described in [KAK decomposition](https://en.wikipedia.org/wiki/Cartan_decomposition).
///
/// # See also
///
/// - [`kak_decompose`](crate::kak_decompose): the coordinates plus the local gates.
/// - [`makhlin_invariants`](crate::makhlin_invariants): the same class as polynomial invariants.
/// - [`canonical_gate`](crate::canonical_gate): builds the gate from coordinates.
/// - [`cnot_count`]: the number of CNOT gates that the class needs.
///
/// # References
///
/// - Method: `docs/methods/weyl.md#weyl_coordinates`.
/// - Zhang, J.; Vala, J.; Whaley, K. B.; Sastry, S. (2003), Geometric theory of nonlocal two-qubit operations; formula; not read.
/// - Tucci, R. R. (2005), An introduction to Cartan's KAK decomposition for QC programmers; algorithm; not read.
pub fn weyl_coordinates<T: Float>(u: &Mat4<T>) -> Result<[T; 3], Error> {
    let (x, _) = crate::special::special_unitary(u)?;
    let y = crate::special::magic_basis(&x)?;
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
    let e = crate::symunitary::symmetric_unitary_eigen(&m).map_err(|_| Error::NoValue {
        reason: "Weyl symmetric unitary eigen decomposition failed",
    })?;
    let r = crate::chamber::weyl_chamber(e.phases).map_err(|_| Error::NoValue {
        reason: "Weyl chamber reduction failed",
    })?;
    Ok(r.c)
}

/// Weyl coordinates of `u SWAP`, the mirror of `u` under qubit relabeling.
///
/// SWAP and `u SWAP` have the same local equivalence class because
/// `Can(c) SWAP Can(c) = SWAP`; either multiplication order gives the same class.
/// Input follows [`weyl_coordinates`], including its finite and unitarity checks.
///
/// # Usage
/// Use when a compiler relabels two qubits and needs the resulting nonlocal class.
///
/// # Errors
/// Returns the input and convergence errors of [`weyl_coordinates`].
///
/// # Examples
/// ```
/// use ricemath_unitary::{Complex, weyl::mirror_weyl_coordinates};
/// let mut u = [[Complex::zero(); 4]; 4];
/// for k in 0..4 { u[k][k] = Complex::one(); }
/// let c = mirror_weyl_coordinates::<f64>(&u).unwrap();
/// assert!((c[0] - core::f64::consts::FRAC_PI_4).abs() < 1e-12);
/// ```
///
/// # See also
/// [`mirror_from_weyl`], [`weyl_coordinates`].
///
/// # References
///
/// - Method: `docs/methods/weyl.md#mirror_weyl_coordinates`.
/// - Zhang, J.; Vala, J.; Whaley, K. B.; Sastry, S. (2003), Geometric theory of nonlocal two-qubit operations; see-also; not read.
pub fn mirror_weyl_coordinates<T: Float>(u: &Mat4<T>) -> Result<[T; 3], Error> {
    let mut swap = [[Complex::zero(); 4]; 4];
    put(&mut swap, 0, 0, Complex::one());
    put(&mut swap, 1, 2, Complex::one());
    put(&mut swap, 2, 1, Complex::one());
    put(&mut swap, 3, 3, Complex::one());
    weyl_coordinates(&mul(u, &swap))
}

/// Coordinates of the mirror gate `Can(c) SWAP`.
///
/// Coordinates must be finite and in the Weyl chamber, following [`weyl_coordinates`].
///
/// # Usage
/// Use when the canonical gate coordinates are known and the qubits are swapped.
///
/// # Errors
/// Returns [`Error::InvalidInput`] with name `"c"` for coordinates outside the chamber.
///
/// # Examples
/// ```
/// use ricemath_unitary::weyl::mirror_from_weyl;
/// let q = core::f64::consts::FRAC_PI_4;
/// let c = mirror_from_weyl([0.0, 0.0, 0.0]).unwrap();
/// assert!((c[0] - q).abs() < 1e-12);
/// ```
///
/// # See also
/// [`mirror_weyl_coordinates`], [`weyl_coordinates`].
///
/// # References
///
/// - Method: `docs/methods/weyl.md#mirror_from_weyl`.
/// - Zhang, J.; Vala, J.; Whaley, K. B.; Sastry, S. (2003), Geometric theory of nonlocal two-qubit operations; see-also; not read.
pub fn mirror_from_weyl<T: Float>(c: [T; 3]) -> Result<[T; 3], Error> {
    check_chamber(c)?;
    let can = crate::gates::canonical_gate(c[0], c[1], c[2])?;
    mirror_weyl_coordinates(&can)
}

/// Checks `c`: finite and `pi/4 >= c0 >= c1 >= |c2|`, each comparison within `4096 eps`.
fn check_chamber<T: Float>(c: [T; 3]) -> Result<(), Error> {
    let [c0, c1, c2] = c;
    c.into_iter().try_for_each(|x| check_finite("c", x))?;
    let e = T::from_f64(4096.0) * T::EPSILON;
    if c0 <= T::FRAC_PI_4 + e && c1 <= c0 + e && c2.abs() <= c1 + e {
        Ok(())
    } else {
        Err(invalid("c", "must be inside the Weyl chamber"))
    }
}

/// The minimal number of CNOT gates (with any one-qubit gates) of the class `c`.
///
/// 0 when every `|c_i| <= tol`; else 1 when `|c0 - pi/4|, |c1|, |c2| <= tol`; else 2 when
/// `|c2| <= tol`; else 3. Computed coordinates have rounding errors: use a positive `tol`.
///
/// # Usage
/// Pass chamber coordinates and a nonnegative tolerance to estimate CNOT cost.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"c"` when `c` is not finite or is outside the chamber by more
/// than `4096 eps`; then `"tol"` when `tol` is not finite or is negative.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::weyl::cnot_count_from_weyl;
/// assert_eq!(cnot_count_from_weyl([0.5, 0.3, 0.0], 1e-9), Ok(2));
/// ```
///
/// # See also
/// [`cnot_count`].
///
/// # References
///
/// - Method: `docs/methods/weyl.md#cnot_count_from_weyl`.
/// - Vatan, F.; Williams, C. (2004), Optimal quantum circuits for general two-qubit gates; formula; not read.
/// - Zhang, J.; Vala, J.; Whaley, K. B.; Sastry, S. (2003), Geometric theory of nonlocal two-qubit operations; see-also; not read.
pub fn cnot_count_from_weyl<T: Float>(c: [T; 3], tol: T) -> Result<u32, Error> {
    check_chamber(c)?;
    check_finite("tol", tol)?;
    if tol < T::ZERO {
        return Err(invalid("tol", "must not be negative"));
    }
    let [c0, c1, c2] = c;
    let small = |x: T| x.abs() <= tol;
    Ok(if small(c0) && small(c1) && small(c2) {
        0
    } else if small(c0 - T::FRAC_PI_4) && small(c1) && small(c2) {
        1
    } else if small(c2) {
        2
    } else {
        3
    })
}

/// [`cnot_count_from_weyl`] of the [`weyl_coordinates`] of the two-qubit operator `u`.
///
/// # Usage
/// Pass a two-qubit unitary and a nonnegative coordinate tolerance.
///
/// # Errors
///
/// Those of [`weyl_coordinates`] (`"u"`), then [`Error::InvalidInput`] `"tol"`.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::{gates::canonical_gate, weyl::cnot_count};
/// let u = canonical_gate(0.5, 0.3, 0.1).unwrap();
/// assert_eq!(cnot_count::<f64>(&u, 1e-9), Ok(3));
/// ```
///
/// # See also
/// [`cnot_count_from_weyl`].
///
/// # References
///
/// - Method: `docs/methods/weyl.md#cnot_count`.
pub fn cnot_count<T: Float>(u: &Mat4<T>, tol: T) -> Result<u32, Error> {
    cnot_count_from_weyl(weyl_coordinates(u)?, tol)
}

/// Whether the class `c` is a perfect entangler: 0 is in the convex hull of the eigenvalues
/// `e^(2 i l_k)` of `U_B^T U_B` of `Can(c)`, `l = (c0 - c1 + c2, c0 + c1 - c2,
/// -c0 - c1 - c2, -c0 + c1 + c2)`. That is: the largest gap of the sorted angles is at most
/// `pi` (plus `16 eps` for rounding, so that CNOT and iSWAP, on a face, are included).
///
/// # Usage
/// Pass chamber coordinates to test whether the class can maximally entangle a product state.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"c"` as in [`cnot_count_from_weyl`].
///
/// # Examples
///
/// ```
/// use ricemath_unitary::weyl::is_perfect_entangler;
/// assert_eq!(is_perfect_entangler([0.0_f64; 3]), Ok(false)); // identity
/// ```
///
/// # See also
/// [`weyl_coordinates`].
///
/// # References
///
/// - Method: `docs/methods/weyl.md#is_perfect_entangler`.
/// - Zhang, J.; Vala, J.; Whaley, K. B.; Sastry, S. (2003), Geometric theory of nonlocal two-qubit operations, Theorem 1, p. 10 of the arXiv PDF; formula; read through another work (zhang2003).
pub fn is_perfect_entangler<T: Float>(c: [T; 3]) -> Result<bool, Error> {
    check_chamber(c)?;
    let [c0, c1, c2] = c;
    let angle = |l: T| {
        let t = T::TWO * l;
        if t > T::PI {
            t - T::TAU
        } else if t <= -T::PI {
            t + T::TAU
        } else {
            t
        }
    };
    let order = |x: T, y: T| if x <= y { (x, y) } else { (y, x) };
    let (a, b) = order(angle(c0 - c1 + c2), angle(c0 + c1 - c2));
    let (d, e) = order(angle(-c0 - c1 - c2), angle(-c0 + c1 + c2));
    let (first, p) = order(a, d);
    let (q, last) = order(b, e);
    let (second, third) = order(p, q);
    let limit = T::PI + T::from_f64(16.0) * T::EPSILON;
    Ok(second - first <= limit
        && third - second <= limit
        && last - third <= limit
        && first - last + T::TAU <= limit)
}
