//! The special unitary part of a two-qubit operator, and the change to and from the magic
//! basis.
//!
//! Status: implemented in the seed (spec `spec/special.yaml`). The rows `weyl`, `invariants`
//! and `kak` call these functions.
//!
//! The magic basis `Q = P / sqrt(2)` has the columns `|00> + |11>`, `i (|01> + |10>)`,
//! `|01> - |10>` and `i (|00> - |11>)` (each over `sqrt(2)`). In it, `kron(a, b)` with `a`, `b`
//! in `SU(2)` is a real orthogonal matrix, and `canonical_gate(a, b, c)` is diagonal:
//! `diag(e^(i t0), e^(i t1), e^(i t2), e^(i t3))` with `t0 = a - b + c`, `t1 = a + b - c`,
//! `t2 = -a - b - c`, `t3 = -a + b + c`.

use crate::complex::Complex;
use crate::error::{Error, check_entries, check_unitary};
use crate::float::Float;
use crate::linalg::{det4, from_magic, polish, to_magic};
use crate::types::Mat4;

/// The special unitary part of a two-qubit operator: `(x, g)` with `u = e^(i g) x` and
/// `det x = 1`, for the unitary polar factor of `u`.
///
/// Method: `x0` = the unitary polish of `u` (design point C6: Newton-Schulz steps until the
/// defect is at most `16 eps`); `det = det4(x0)` (the Laplace expansion of `src/linalg.rs`);
/// `g = arg(det) * 1/4` in `[-pi/4, pi/4]`; `x = cis(-g) x0` (each entry).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"u"` for a NaN or infinite entry or a matrix outside the
/// unitarity rule (design point C4). [`Error::NoValue`] when the polish does not converge.
///
/// # Example
///
/// ```
/// use ricemath_unitary::Complex;
/// use ricemath_unitary::special::special_unitary;
/// // i times the identity: det = 1, so g = 0 and x = i I.
/// let mut u = [[Complex::zero(); 4]; 4];
/// for k in 0..4 {
///     u[k][k] = Complex::new(0.0_f64, 1.0);
/// }
/// let (x, g) = special_unitary(&u).unwrap();
/// assert!(g.abs() < 1e-16 && (x[0][0].im - 1.0).abs() < 1e-16);
/// ```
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

/// The operator `u` in the magic basis: `Q^dagger u Q` (the module doc defines `Q`).
///
/// Method: `(P^dagger (u P)) * 1/2` with the matrix `P = sqrt(2) Q` of entries 0, 1, -1, `i`,
/// `-i` (each product entry is a sum over `k` ascending).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"u"` for a NaN or infinite entry.
///
/// # Example
///
/// ```
/// use ricemath_unitary::special::magic_basis;
/// use ricemath_unitary::gates::canonical_gate;
/// let m = magic_basis(&canonical_gate(0.3_f64, 0.0, 0.0).unwrap()).unwrap();
/// // Diagonal: e^(i 0.3), e^(i 0.3), e^(-i 0.3), e^(-i 0.3).
/// assert!((m[2][2].im + 0.3_f64.sin()).abs() < 1e-15 && m[0][1].abs() < 1e-16);
/// ```
pub fn magic_basis<T: Float>(u: &Mat4<T>) -> Result<Mat4<T>, Error> {
    check_entries("u", u)?;
    Ok(to_magic(u))
}

/// The operator `y` of the magic basis in the computational basis: `Q y Q^dagger`.
///
/// Method: `(P (y P^dagger)) * 1/2`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"y"` for a NaN or infinite entry.
///
/// # Example
///
/// ```
/// use ricemath_unitary::special::{from_magic_basis, magic_basis};
/// use ricemath_unitary::gates::canonical_gate;
/// let can = canonical_gate(0.3_f64, 0.2, 0.1).unwrap();
/// let back = from_magic_basis(&magic_basis(&can).unwrap()).unwrap();
/// assert!((back[0][3] - can[0][3]).abs() < 1e-15);
/// ```
pub fn from_magic_basis<T: Float>(y: &Mat4<T>) -> Result<Mat4<T>, Error> {
    check_entries("y", y)?;
    Ok(from_magic(y))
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
