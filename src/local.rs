//! The factors of a two-qubit operator that is a product of one-qubit operators.
//!
//! Status: planned. Row `KRON-FACTOR` writes this module and its test file `tests/local.rs`,
//! and sets `status: implemented` in `spec/local.yaml`. Nothing else is in this file yet.
//! The row `KAK-DECOMPOSITION` calls `kron_factor` (written by this row).
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn kron_factor<T: Float>(u: &Mat4<T>) -> Result<LocalFactors<T>, Error>
//! ```
//!
//! Convention: `u = e^(i phase) kron(a, b)` with `a`, `b` in `SU(2)` (`crate::types::LocalFactors`);
//! the pair `(-a, -b)` gives the same product, and the method picks one by the principal
//! square root.
//!
//! Inputs, checked first (`crate::error::check_unitary`, name `"u"`). The factors are those
//! of the unitary polar factor `x` of `u` (`crate::linalg::polish`).
//!
//! Method (the tolerance factors of the fixture rows were measured for it,
//! `tools/oracle/mirror.py`; use `crate::linalg::{at, polish}`, not indexing):
//!
//! ```text
//! x  = crate::linalg::polish(u)?
//! mx = the largest |x_ij| (Complex::abs);  (i, j) = the first entry in row-major order
//!      with |x_ij| >= mx * 0.99609375  (that is 1 - 2^-8)
//! p = i / 2, r = i % 2, q = j / 2, s = j % 2
//! A[p'][q'] = x[2p' + r][2q' + s];  B[r'][s'] = x[2p + r'][2q + s']
//! for M in A, B:  dm = M00 M11 - M01 M10;  z = sqrt(|dm|) cis(arg(dm) * 1/2);
//!                 M = each entry times (conj(z) scaled by 1 / |z|^2)
//! phase = arg(x_ij * conj(A[p][q] * B[r][s]))
//! residual = the largest real or imaginary part, in magnitude, of x - cis(phase) kron(A, B)
//! unless residual <= 2^-10 (false for NaN, which a singular block gives):
//!     Error::NoValue (not a product of one-qubit operators)
//! ```
//!
//! The fixture rows compare `[|a00|, |a01|, |b00|, |b01|]` (these do not depend on the sign
//! choice) and the tests check `u = e^(i phase) kron(a, b)` and `det a = det b = 1`.
