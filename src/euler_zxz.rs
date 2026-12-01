//! The ZXZ Euler angles of a one-qubit operator.
//!
//! Status: planned. Row `EULER-ZXZ-ANGLES` writes this module and its test file
//! `tests/euler_zxz.rs`, and sets `status: implemented` in `spec/euler_zxz.yaml`. Nothing else
//! is in this file yet.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn zxz_angles<T: Float>(u: &Mat2<T>) -> Result<EulerAngles<T>, Error>
//! ```
//!
//! Convention: `u = e^(i phase) Rz(phi) Rx(theta) Rz(lambda)` (the gates of `crate::gates`).
//! Ranges: `theta` in `[0, pi]`; `phi`, `lambda`, `phase` in `(-pi, pi]`. When `theta = 0`
//! (`u10 = 0` exactly) the method gives `phi = lambda`.
//!
//! Inputs, checked first (`crate::error::check_unitary`, name `"u"`): finite entries and the
//! unitarity rule (design point C4). The angles are functions of the entries of `u` (no
//! polish).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; `arg` is `Complex::arg`, `|z|` is `Complex::abs`, `cis` is
//! `Complex::cis`, `i z` is `Complex::mul_i` (exact); use `crate::linalg::at`, not indexing):
//!
//! ```text
//! det = u00 u11 - u01 u10                       (complex products, this order)
//! a0  = arg(det) * 1/2
//! w   = cis(-a0);  v10 = w u10;  v11 = w u11
//! theta  = 2 * atan2(|u10|, |u00|)
//! p = arg(v11), or 0 when both parts of v11 are 0
//! m = arg(i v10), or 0 when both parts of v10 are 0
//! phi = p + m;  lambda = p - m;  phase = a0
//! if phi > pi: phi = phi - 2 pi, phase = phase + pi;  if phi <= -pi: phi = phi + 2 pi, phase = phase + pi
//! the same two rules for lambda
//! if phase > pi: phase = phase - 2 pi
//! ```
//!
//! The entry `(1, 0)` of `Rz(phi) Rx(theta) Rz(lambda)` is `-i e^(i (phi - lambda)/2) sin(theta/2)`,
//! so `i v10` carries the angle `(phi - lambda)/2`. Angles near the ends of `(-pi, pi]` are
//! not in the fixtures, except where they are exact.
