//! The process fidelity, the average gate fidelity and the average gate infidelity of two
//! unitary operators.
//!
//! Status: planned. Row `GATE-FIDELITIES` writes this module and its test file
//! `tests/fidelity.rs`, and sets `status: implemented` in `spec/fidelity.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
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
