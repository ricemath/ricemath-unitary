//! The factors of a two-qubit operator that is a product of one-qubit operators.
//!
//! The specification is in spec/local.yaml and the tests are in tests/local.rs.
//! The module kak calls `kron_factor`.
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

/// Splits a two-qubit gate that does not entangle into its two one-qubit gates. You need it to
/// find what each qubit does alone.
///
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
/// # How it fits
///
/// [`kron`](crate::kron) is the inverse. [`kak_decompose`](crate::kak_decompose) handles every
/// two-qubit gate and calls this function. [`weyl_coordinates`](crate::weyl_coordinates) tells
/// you first if the gate is a product: the three numbers are then 0. The method is described in
/// [Kronecker product](https://en.wikipedia.org/wiki/Kronecker_product).
///
/// # See also
///
/// - [`kron`](crate::kron): the inverse, which builds the product from `a` and `b`.
/// - [`kak_decompose`](crate::kak_decompose): factors any two-qubit gate, entangling or not.
/// - [`weyl_coordinates`](crate::weyl_coordinates): all zero exactly for a local gate.
///
/// # References
///
/// - Method: `docs/methods/local.md#kron_factor`.
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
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

/// Returns normalized operator Schmidt coefficients in descending order.
/// # Usage
/// `c` contains finite canonical angles in radians, with no chamber restriction.
/// The coefficients are nonnegative and their squares sum to one.
/// Expanding the three commuting Pauli factors gives, for example,
/// `lambda_II = ca cb cc + i sa sb sc` and `lambda_XX = ca sb sc + i sa cb cc`.
/// The YY and ZZ coefficients follow by permuting the axes.
/// # Errors
/// Returns [`Error::InvalidInput`] naming `"c"` for nonfinite coordinates.
/// # Examples
/// ```
/// let s = ricemath_unitary::local::operator_schmidt_from_weyl([0.0_f64; 3])?;
/// assert!((s[0] - 1.0).abs() < 1e-14);
/// # Ok::<(), ricemath_unitary::Error>(())
/// ```
/// # See also
/// [`operator_entanglement_from_weyl`], [`crate::canonical_gate`].
///
/// # References
///
/// - Method: `docs/methods/local.md#operator_schmidt_from_weyl`.
/// - Zanardi, P. (2001), Entanglement of quantum evolutions; formula; not read.
pub fn operator_schmidt_from_weyl<T: Float>(c: [T; 3]) -> Result<[T; 4], Error> {
    for v in c {
        crate::error::check_finite("c", v)?;
    }
    let [a, b, c] = c.map(|v| (v.cos() * v.cos(), v.sin() * v.sin()));
    let mut s = [
        a.0 * b.0 * c.0 + a.1 * b.1 * c.1,
        a.0 * b.1 * c.1 + a.1 * b.0 * c.0,
        a.1 * b.0 * c.1 + a.0 * b.1 * c.0,
        a.1 * b.1 * c.0 + a.0 * b.0 * c.1,
    ]
    .map(Float::sqrt);
    s.sort_unstable_by(|a, b| b.partial_cmp(a).unwrap_or(core::cmp::Ordering::Equal));
    Ok(s)
}

/// Returns operator linear entropy `1 - sum s_k^4` from canonical angles.
/// # Usage
/// Pass three finite angles in radians. The dimensionless entropy ranges from
/// zero for a product operator to `3/4` for SWAP.
/// # Errors
/// Returns [`Error::InvalidInput`] naming `"c"` for nonfinite coordinates.
/// # Examples
/// ```
/// let e = ricemath_unitary::local::operator_entanglement_from_weyl([0.0_f64; 3])?;
/// assert!(e.abs() < 1e-14);
/// # Ok::<(), ricemath_unitary::Error>(())
/// ```
/// # See also
/// [`operator_schmidt_from_weyl`], [`operator_entanglement`].
///
/// # References
///
/// - Method: `docs/methods/local.md#operator_entanglement_from_weyl`.
/// - Zanardi, P. (2001), Entanglement of quantum evolutions; formula; not read.
pub fn operator_entanglement_from_weyl<T: Float>(c: [T; 3]) -> Result<T, Error> {
    let s = operator_schmidt_from_weyl(c)?;
    Ok(T::ONE - s.into_iter().fold(T::ZERO, |sum, s| sum + s * s * s * s))
}

/// Returns operator linear entropy of the unitary polar factor of `u`.
/// # Usage
/// `u` is a finite row-major two-qubit operator with componentwise unitarity
/// defect at most `2^-10`. Reshuffling groups its two local operator indices;
/// `E = 1 - Tr((R R^dagger)^2)/16`, independent of local gates and global phase.
/// # Errors
/// Returns [`Error::InvalidInput`] naming `"u"` for nonfinite or nonunitary input,
/// or [`Error::NoValue`] if the polar iteration does not converge.
/// # Examples
/// ```
/// let u = ricemath_unitary::canonical_gate(0.0_f64, 0.0, 0.0)?;
/// assert!(ricemath_unitary::local::operator_entanglement(&u)?.abs() < 1e-14);
/// # Ok::<(), ricemath_unitary::Error>(())
/// ```
/// # See also
/// [`operator_entanglement_from_weyl`], [`crate::invariants::entangling_power`].
///
/// # References
///
/// - Method: `docs/methods/local.md#operator_entanglement`.
/// - Zanardi, P. (2001), Entanglement of quantum evolutions; formula; not read.
pub fn operator_entanglement<T: Float>(u: &Mat4<T>) -> Result<T, Error> {
    check_unitary("u", u)?;
    let x = polish(u)?;
    let mut r = [[Complex::zero(); 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            put(
                &mut r,
                i,
                j,
                at(&x, 2 * (i / 2) + j / 2, 2 * (i % 2) + j % 2),
            );
        }
    }
    let q = crate::linalg::mul(&r, &crate::linalg::adjoint(&r));
    let purity = q
        .iter()
        .flatten()
        .fold(T::ZERO, |sum, z| sum + z.norm_sqr());
    Ok(T::ONE - purity / T::from_usize(16))
}
