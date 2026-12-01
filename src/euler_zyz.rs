//! The ZYZ Euler angles and the `U3` angles of a one-qubit operator.
//!
//! Status: planned. Row `EULER-ZYZ-AND-U3-ANGLES` writes this module and its test file
//! `tests/euler_zyz.rs`, and sets `status: implemented` in `spec/euler_zyz.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn zyz_angles<T: Float>(u: &Mat2<T>) -> Result<EulerAngles<T>, Error>
//! pub fn u3_angles<T: Float>(u: &Mat2<T>) -> Result<EulerAngles<T>, Error>
//! ```
//!
//! Convention: `zyz_angles` gives `u = e^(i phase) Rz(phi) Ry(theta) Rz(lambda)`;
//! `u3_angles` gives `u = e^(i phase) U3(theta, phi, lambda)` (the gates of `crate::gates`).
//! Ranges: `theta` in `[0, pi]`; `phi`, `lambda`, `phase` in `(-pi, pi]`. When `theta = 0`
//! (`u10 = 0` exactly) the method gives `phi = lambda`; when `u11 = 0` exactly it gives
//! `lambda = -phi`.
//!
//! Inputs, checked first (`crate::error::check_unitary`, name `"u"`): finite entries and the
//! unitarity rule (design point C4). The angles are functions of the entries of `u` (no
//! polish), so a `u` that is unitary only up to rounding has well defined angles.
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; `arg` is `Complex::arg`, which maps a signed zero to `+0`;
//! `|z|` is `Complex::abs` (hypot); `cis` is `Complex::cis`; use `crate::linalg::at`, not
//! indexing):
//!
//! ```text
//! det = u00 u11 - u01 u10                       (complex products, this order)
//! a0  = arg(det) * 1/2
//! w   = cis(-a0);  v10 = w u10;  v11 = w u11
//! theta  = 2 * atan2(|u10|, |u00|)
//! p = arg(v11), or 0 when both parts of v11 are 0
//! m = arg(v10), or 0 when both parts of v10 are 0
//! phi = p + m;  lambda = p - m;  phase = a0
//! if phi > pi: phi = phi - 2 pi, phase = phase + pi;  if phi <= -pi: phi = phi + 2 pi, phase = phase + pi
//! the same two rules for lambda
//! if phase > pi: phase = phase - 2 pi
//! u3_angles: the same theta, phi, lambda; phase = phase - (phi + lambda) * 1/2, then
//!            if > pi: - 2 pi; if <= -pi: + 2 pi
//! ```
//!
//! The naive `theta = 2 acos(|u00|)` loses half the digits near `theta = 0`; the fixture rows
//! of the case `small` fail it. Angles near the ends of `(-pi, pi]` are not in the fixtures
//! (the result jumps by `2 pi` there), except where they are exact.
