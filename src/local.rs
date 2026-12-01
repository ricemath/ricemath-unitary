//! The factors of a two-qubit operator that is a product of one-qubit operators.
//!
//! Status: implemented. Row `KRON-FACTOR` writes this module and its test file `tests/local.rs`,
//! and sets `status: implemented` in `spec/local.yaml`.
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

use crate::complex::Complex;
use crate::error::{Error, check_unitary, no_value, unitary_tolerance};
use crate::float::Float;
use crate::linalg::{at, max_part, polish, put};
use crate::types::{LocalFactors, Mat2, Mat4};

/// Factors the unitary polar factor of `u` as `exp(i phase) kron(a, b)`, with
/// `a` and `b` in `SU(2)`, within a componentwise residual of `2^-10`.
///
/// Entries must be finite, and each real and imaginary part of `u^dagger u - I`
/// must have magnitude at most `2^-10`. The first entry within `1 - 2^-8` of
/// the largest magnitude selects the blocks; principal square roots fix their signs.
///
/// # Usage
///
/// Use it to split a two-qubit gate that is known to be local (no entangling part) into its
/// one-qubit gates. For a general two-qubit gate use the KAK decomposition instead.
/// `u` is a row-major `4 x 4` unitary: finite, defect at most `2^-10`. `phase` is in radians.
/// `a` is the left factor of `kron(a, b)`; do not swap the qubit order.
/// `(-a, -b)` is an equally valid pair, so do not compare factors without allowing the sign.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] naming `"u"` for a NaN or infinite entry or a matrix
/// outside the unitarity rule.
/// Returns [`Error::NoValue`] if the polar iteration does not converge or the
/// polar factor is not a product within the residual bound (for example CNOT).
///
/// # Examples
///
/// ```
/// use ricemath_unitary::{Complex, kron, kron_factor, ry, rz};
/// let u = kron(&rz(0.3_f64)?, &ry(0.5)?)?;
/// let f = kron_factor(&u)?;
/// let product = kron(&f.a, &f.b)?;
/// let w = Complex::cis(f.phase);
/// for (row, p_row) in u.iter().zip(&product) {
///     for (x, p) in row.iter().zip(p_row) {
///         assert!((*x - w * *p).abs() < 1e-14);
///     }
/// }
/// # Ok::<(), ricemath_unitary::Error>(())
/// ```
///
/// # See also
///
/// - [`kron`](crate::kron): the inverse, which builds the product from `a` and `b`.
/// - [`kak_decompose`](crate::kak_decompose): factors any two-qubit gate, entangling or not.
/// - [`weyl_coordinates`](crate::weyl_coordinates): all zero exactly for a local gate.
pub fn kron_factor<T: Float>(u: &Mat4<T>) -> Result<LocalFactors<T>, Error> {
    check_unitary("u", u)?;
    let x = polish(u)?;
    let mx = x.iter().flatten().fold(T::ZERO, |m, z| m.max(z.abs()));
    let threshold = mx * T::from_f64(0.996_093_75);
    let (i, j) = (0..4)
        .flat_map(|i| (0..4).map(move |j| (i, j)))
        .find(|&(i, j)| at(&x, i, j).abs() >= threshold)
        .ok_or_else(|| no_value("no product pivot"))?;
    let (p, r, q, s) = (i / 2, i % 2, j / 2, j % 2);
    let mut a = [[Complex::zero(); 2]; 2];
    let mut b = a;
    for ii in 0..2 {
        for jj in 0..2 {
            put(&mut a, ii, jj, at(&x, 2 * ii + r, 2 * jj + s));
            put(&mut b, ii, jj, at(&x, 2 * p + ii, 2 * q + jj));
        }
    }
    normalize(&mut a);
    normalize(&mut b);
    let phase = (at(&x, i, j) * (at(&a, p, q) * at(&b, r, s)).conj()).arg();
    let w = Complex::cis(phase);
    let mut difference = [[Complex::zero(); 4]; 4];
    for ii in 0..4 {
        for jj in 0..4 {
            let product = at(&a, ii / 2, jj / 2) * at(&b, ii % 2, jj % 2);
            put(&mut difference, ii, jj, at(&x, ii, jj) - w * product);
        }
    }
    // max_part maps nonfinite entries from singular blocks to infinity.
    let residual = max_part(&difference);
    if residual <= unitary_tolerance() {
        Ok(LocalFactors { phase, a, b })
    } else {
        Err(no_value("not a product of one-qubit operators"))
    }
}

/// Scales a block to determinant one with the principal square root.
fn normalize<T: Float>(m: &mut Mat2<T>) {
    let dm = at(m, 0, 0) * at(m, 1, 1) - at(m, 0, 1) * at(m, 1, 0);
    let z = Complex::cis(dm.arg() * T::HALF).scale(dm.abs().sqrt());
    let inverse = z.conj().scale(T::ONE / z.norm_sqr());
    for row in m {
        for entry in row {
            *entry = *entry * inverse;
        }
    }
}
