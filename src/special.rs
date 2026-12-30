//! The special unitary part of a two-qubit operator, and the change to and from the magic
//! basis.
//!
//! The specification is in spec/special.yaml and the tests are in tests/special.rs. The
//! modules weyl, invariants and kak call these functions.
//!
//! The magic basis `Q = P / sqrt(2)` has the columns `|00> + |11>`, `i (|01> + |10>)`,
//! `|01> - |10>` and `i (|00> - |11>)` (each over `sqrt(2)`). In it, `kron(a, b)` with `a`, `b`
//! in `SU(2)` is a real orthogonal matrix, and `canonical_gate(a, b, c)` is diagonal:
//! `diag(e^(i t0), e^(i t1), e^(i t2), e^(i t3))` with `t0 = a - b + c`, `t1 = a + b - c`,
//! `t2 = -a - b - c`, `t3 = -a + b + c`.

use crate::complex::Complex;
use crate::error::{Error, check_entries, check_unitary, no_nan_matrix};
use crate::float::Float;
use crate::linalg::{det4, from_magic, polish, to_magic};
use crate::types::Mat4;

/// Removes the global phase of a two-qubit gate, so that its determinant is 1. You need it
/// before work that needs this form. It also cleans a gate that has small rounding errors.
///
/// The special unitary part of a two-qubit operator: `(x, g)` with `u = e^(i g) x` and
/// `det x = 1`, for the unitary polar factor of `u`.
///
/// Method: `x0` = the unitary polish of `u` (design point C6: Newton-Schulz steps until the
/// defect is at most `16 eps`); `det = det4(x0)` (the Laplace expansion of `src/linalg.rs`);
/// `g = arg(det) * 1/4` in `[-pi/4, pi/4]`; `x = cis(-g) x0` (each entry).
///
/// # Usage
///
/// Use it to remove the global phase before work that needs `det = 1`. To only change the
/// basis use [`magic_basis`]; for the local equivalence class use the Weyl coordinates.
/// `u` is a row-major `4 x 4` matrix: finite, defect at most `2^-10`. `g` is in radians.
/// `g` is only fixed up to the choice of fourth root: it lies in `[-pi/4, pi/4]`, so do not
/// expect to get back a phase you applied outside that range.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"u"` for a NaN or infinite entry or a matrix outside the
/// unitarity rule (design point C4). [`Error::NoValue`] when the polish does not converge.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::{Complex, special_unitary};
/// // i times the identity: det = 1, so g = 0 and x = i I.
/// let mut u = [[Complex::zero(); 4]; 4];
/// for k in 0..4 {
///     u[k][k] = Complex::new(0.0_f64, 1.0);
/// }
/// let (x, g) = special_unitary(&u).unwrap();
/// assert!(g.abs() < 1e-16 && (x[0][0].im - 1.0).abs() < 1e-16);
/// ```
///
/// # How it fits
///
/// [`magic_basis`] is the usual next step.
/// [`weyl_coordinates`](crate::weyl_coordinates) and [`kak_decompose`](crate::kak_decompose)
/// call this function. [`unitarity_defect`](crate::unitarity_defect) tells how far a matrix is
/// from unitary. The method is described in [Polar
/// decomposition](https://en.wikipedia.org/wiki/Polar_decomposition).
///
/// # See also
///
/// - [`magic_basis`]: the usual next step, a change of basis.
/// - [`weyl_coordinates`](crate::weyl_coordinates): the local class, which uses this function.
/// - [`unitarity_defect`](crate::unitarity_defect): tells how far an input is from unitary.
///
/// # References
///
/// - Method: `docs/methods/special.md#special_unitary`.
/// - Higham, N. J. (2008), Functions of Matrices; algorithm; not read.
pub fn special_unitary<T: Float>(u: &Mat4<T>) -> Result<(Mat4<T>, T), Error> {
    check_unitary("u", u)?;
    let mut x = polish(u)?;
    let g = det4(&x).arg() * T::from_f64(0.25);
    let w = Complex::cis(-g);
    for row in &mut x {
        for z in row.iter_mut() {
            *z = w * *z;
        }
    }
    Ok((x, g))
}

/// Writes a two-qubit gate in the magic basis. You need it when you study how much a gate
/// entangles the qubits.
///
/// The operator `u` in the magic basis: `Q^dagger u Q` (the module doc defines `Q`).
///
/// Method: `(P^dagger (u P)) * 1/2` with the matrix `P = sqrt(2) Q` of entries 0, 1, -1, `i`,
/// `-i` (each product entry is a sum over `k` ascending).
///
/// # Usage
///
/// Use it to move a computational-basis operator to the magic basis, where local `SU(2)`
/// pairs are real orthogonal; go back with [`from_magic_basis`].
/// `u` is a row-major `4 x 4` matrix of finite entries; unitarity is not checked.
/// It does not remove the global phase: call [`special_unitary`] first when you need that.
/// Do not pass an operator that is already in the magic basis.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"u"` for a NaN or infinite entry.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::{canonical_gate, magic_basis};
/// let m = magic_basis(&canonical_gate(0.3_f64, 0.0, 0.0).unwrap()).unwrap();
/// // Diagonal: e^(i 0.3), e^(i 0.3), e^(-i 0.3), e^(-i 0.3).
/// assert!((m[2][2].im + 0.3_f64.sin()).abs() < 1e-15 && m[0][1].abs() < 1e-16);
/// ```
///
/// # How it fits
///
/// Call [`special_unitary`] first if you need determinant 1.
/// [`from_magic_basis`] undoes this step.
/// [`symmetric_unitary_eigen`](crate::symmetric_unitary_eigen) works on the product of the
/// result with its transpose. The method is described in [Bell
/// state](https://en.wikipedia.org/wiki/Bell_state).
///
/// # See also
///
/// - [`from_magic_basis`]: the inverse change of basis.
/// - [`special_unitary`]: removes the global phase first.
/// - [`symmetric_unitary_eigen`](crate::symmetric_unitary_eigen): decomposes `y^T y` of the
///   result.
///
/// # References
///
/// - Method: `docs/methods/special.md#magic_basis`.
/// - Zhang, J.; Vala, J.; Whaley, K. B.; Sastry, S. (2003), Geometric theory of nonlocal two-qubit operations; see-also; not read.
pub fn magic_basis<T: Float>(u: &Mat4<T>) -> Result<Mat4<T>, Error> {
    check_entries("u", u)?;
    no_nan_matrix(to_magic(u))
}

/// Takes a gate that is written in the magic basis and gives it back in the usual basis. You
/// need it to undo `magic_basis`.
///
/// The operator `y` of the magic basis in the computational basis: `Q y Q^dagger`.
///
/// Method: `(P (y P^dagger)) * 1/2`.
///
/// # Usage
///
/// Use it to bring a magic-basis operator back to the computational basis; for the forward
/// direction use [`magic_basis`].
/// `y` is a row-major `4 x 4` matrix of finite entries; unitarity is not checked.
/// Do not pass a computational-basis operator: the call succeeds but the result is wrong.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"y"` for a NaN or infinite entry.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::{canonical_gate, from_magic_basis, magic_basis};
/// let can = canonical_gate(0.3_f64, 0.2, 0.1).unwrap();
/// let back = from_magic_basis(&magic_basis(&can).unwrap()).unwrap();
/// assert!((back[0][3] - can[0][3]).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Use it after work that you did in the magic basis, for example to turn the result of a
/// decomposition back into a gate. [`kak_decompose`](crate::kak_decompose) uses it to build the
/// one-qubit gates. The method is described in [Bell
/// state](https://en.wikipedia.org/wiki/Bell_state).
///
/// # See also
///
/// - [`magic_basis`]: the inverse change of basis.
/// - [`canonical_gate`](crate::canonical_gate): a gate that is diagonal in the magic basis.
///
/// # References
///
/// - Method: `docs/methods/special.md#from_magic_basis`.
/// - Zhang, J.; Vala, J.; Whaley, K. B.; Sastry, S. (2003), Geometric theory of nonlocal two-qubit operations; see-also; not read.
pub fn from_magic_basis<T: Float>(y: &Mat4<T>) -> Result<Mat4<T>, Error> {
    check_entries("y", y)?;
    no_nan_matrix(from_magic(y))
}

#[cfg(test)]
mod tests {
    use super::{from_magic_basis, magic_basis, special_unitary};
    use crate::complex::Complex;
    use crate::error::Error;
    use crate::float::Float;
    use crate::linalg::{det4, identity, put};
    use crate::types::Mat4;

    #[test]
    fn determinant_one_and_phase() {
        let mut u: Mat4<f64> = identity();
        put(&mut u, 3, 3, Complex::new(-1.0, 0.0));
        let (x, g) = special_unitary(&u).unwrap();
        assert!(Float::abs(g - core::f64::consts::FRAC_PI_4) < 1e-16);
        assert!((det4(&x) - Complex::one()).abs() < 1e-15);
        put(&mut u, 0, 0, Complex::new(2.0, 0.0));
        assert!(matches!(
            special_unitary(&u),
            Err(Error::InvalidInput { name: "u", .. })
        ));
    }

    #[test]
    fn magic_round_trip() {
        let mut u: Mat4<f32> = identity();
        put(&mut u, 1, 2, Complex::new(0.0, 1.0));
        let y = magic_basis(&u).unwrap();
        assert_eq!(from_magic_basis(&y).unwrap(), u);
        put(&mut u, 0, 0, Complex::new(f32::NAN, 0.0));
        assert!(magic_basis(&u).is_err());
    }
}
