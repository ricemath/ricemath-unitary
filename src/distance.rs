//! Distances between two unitary operators: the Frobenius distance and the distance up to a
//! global phase.
//!
//! Status: planned. Row `UNITARY-DISTANCES` writes this module and its test file
//! `tests/distance.rs`, and sets `status: implemented` in `spec/distance.yaml`. Nothing else
//! is in this file yet.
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
