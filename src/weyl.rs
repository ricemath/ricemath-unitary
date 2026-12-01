//! The Weyl chamber coordinates of a two-qubit operator (its local equivalence class).
//!
//! Status: implemented. Row `WEYL-CHAMBER-COORDINATES` provides this module and its test
//! file `tests/weyl.rs` (spec `spec/weyl.yaml`).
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

use crate::complex::Complex;
use crate::error::Error;
use crate::float::Float;
use crate::linalg::{at, put};
use crate::types::Mat4;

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
/// # Errors
///
/// [`Error::InvalidInput`] with name `"u"` for nonfinite entries or a matrix outside
/// the unitarity rule. [`Error::NoValue`] if polishing, the eigen decomposition or
/// chamber reduction fails.
///
/// # Example
///
/// ```
/// use ricemath_unitary::Complex;
/// use ricemath_unitary::weyl::weyl_coordinates;
/// let mut identity = [[Complex::zero(); 4]; 4];
/// for (k, row) in identity.iter_mut().enumerate() {
///     row[k] = Complex::one();
/// }
/// let c = weyl_coordinates::<f64>(&identity).unwrap();
/// // The identity has coordinates (0, 0, 0), within 64 machine epsilons.
/// assert!(c.into_iter().all(|x| x.abs() <= 64.0 * f64::EPSILON));
/// ```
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
