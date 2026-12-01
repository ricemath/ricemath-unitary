//! The Makhlin local invariants of a two-qubit operator, and their values for Weyl chamber
//! coordinates.
//!
//! Status: planned. Row `MAKHLIN-LOCAL-INVARIANTS` writes this module and its test file
//! `tests/invariants.rs`, and sets `status: implemented` in `spec/invariants.yaml`. Nothing
//! else is in this file yet.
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
