//! The Weyl chamber coordinates of a two-qubit operator (its local equivalence class).
//!
//! Status: planned. Row `WEYL-CHAMBER-COORDINATES` writes this module and its test file
//! `tests/weyl.rs`, and sets `status: implemented` in `spec/weyl.yaml`. Nothing else is in
//! this file yet.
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
