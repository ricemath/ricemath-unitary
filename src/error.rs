//! The error type of every function, and the shared input checks.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error.

use core::fmt;

use crate::complex::Complex;
use crate::float::Float;
use crate::linalg::{at, defect, defect_slice};
use crate::types::MAX_DIM;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: a NaN or infinite entry or angle, a matrix that is not unitary
    /// (design point C4), a matrix that is not symmetric, a dimension of 0 or above
    /// [`MAX_DIM`](crate::MAX_DIM), or a slice of the wrong length.
    InvalidInput {
        /// The name of the argument, as in the signature of the function.
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the result does not exist (for example a two-qubit
    /// operator that is not a product of one-qubit operators), or an iteration did not
    /// converge.
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The unitarity rule of design point C4: every entry of `U^dagger U - I` has a real and an
/// imaginary part of at most `2^-10` in magnitude.
pub(crate) fn unitary_tolerance<T: Float>() -> T {
    T::from_f64(1.0 / 1024.0)
}

/// The error [`Error::InvalidInput`] of the argument `name`.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// The error [`Error::NoValue`].
pub(crate) fn no_value(reason: &'static str) -> Error {
    Error::NoValue { reason }
}

/// Checks that a real argument is finite.
pub(crate) fn check_finite<T: Float>(name: &'static str, x: T) -> Result<(), Error> {
    if x.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Gives the error [`Error::NoValue`] when a result is NaN: an overflow in the work, not a number.
pub(crate) fn no_nan<T: Float>(x: T) -> Result<T, Error> {
    if x.is_nan() {
        Err(no_value("the result overflows"))
    } else {
        Ok(x)
    }
}

/// Gives the error [`Error::NoValue`] when an entry of the result is NaN.
pub(crate) fn no_nan_matrix<T: Float, const N: usize, const M: usize>(
    m: [[Complex<T>; N]; M],
) -> Result<[[Complex<T>; N]; M], Error> {
    if m.iter().flatten().any(|z| z.re.is_nan() || z.im.is_nan()) {
        Err(no_value("the result overflows"))
    } else {
        Ok(m)
    }
}

/// Checks that every entry of an `N x N` matrix is finite.
pub(crate) fn check_entries<T: Float, const N: usize>(
    name: &'static str,
    m: &[[Complex<T>; N]; N],
) -> Result<(), Error> {
    if m.iter().flatten().all(|z| z.is_finite()) {
        Ok(())
    } else {
        Err(invalid(name, "each entry must be finite"))
    }
}

/// Checks an `N x N` matrix that must be unitary: finite entries, and the rule of
/// [`unitary_tolerance`].
pub(crate) fn check_unitary<T: Float, const N: usize>(
    name: &'static str,
    m: &[[Complex<T>; N]; N],
) -> Result<(), Error> {
    check_entries(name, m)?;
    if defect(m) <= unitary_tolerance() {
        Ok(())
    } else {
        Err(invalid(name, "must be unitary"))
    }
}

/// Checks a `4 x 4` matrix that must be symmetric: for `i > j`, the real and imaginary parts
/// of `m_ij - m_ji` are at most `2^-10` in magnitude. The functions then read only the lower
/// triangle (`crate::linalg::lower`).
pub(crate) fn check_symmetric<T: Float>(
    name: &'static str,
    m: &[[Complex<T>; 4]; 4],
) -> Result<(), Error> {
    let tol = unitary_tolerance::<T>();
    for i in 0..4 {
        for j in 0..i {
            let e = at(m, i, j) - at(m, j, i);
            if e.re.abs() > tol || e.im.abs() > tol {
                return Err(invalid(name, "must be symmetric"));
            }
        }
    }
    Ok(())
}

/// Checks that a dimension is in `1..=MAX_DIM`.
pub(crate) fn check_dim(name: &'static str, d: usize) -> Result<(), Error> {
    if (1..=MAX_DIM).contains(&d) {
        Ok(())
    } else {
        Err(invalid(name, "must be in 1 ..= MAX_DIM"))
    }
}

/// Checks that a row-major slice has exactly `d * d` finite entries.
pub(crate) fn check_slice<T: Float>(
    name: &'static str,
    d: usize,
    u: &[Complex<T>],
) -> Result<(), Error> {
    if u.len() != d * d {
        return Err(invalid(name, "has the wrong length"));
    }
    if u.iter().all(|z| z.is_finite()) {
        Ok(())
    } else {
        Err(invalid(name, "each entry must be finite"))
    }
}

/// Checks a row-major `d x d` slice that must be unitary: [`check_slice`] and the rule of
/// [`unitary_tolerance`].
pub(crate) fn check_slice_unitary<T: Float>(
    name: &'static str,
    d: usize,
    u: &[Complex<T>],
) -> Result<(), Error> {
    check_slice(name, d, u)?;
    if defect_slice(d, u) <= unitary_tolerance() {
        Ok(())
    } else {
        Err(invalid(name, "must be unitary"))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Error, check_dim, check_finite, check_slice_unitary, check_symmetric, check_unitary,
        invalid, no_value,
    };
    use crate::complex::Complex;

    fn c(re: f64, im: f64) -> Complex<f64> {
        Complex::new(re, im)
    }

    #[test]
    fn checks() {
        assert_eq!(check_finite("t", 1.0_f32), Ok(()));
        assert!(check_finite("t", f64::NAN).is_err());
        assert_eq!(check_dim("d", 1), Ok(()));
        assert_eq!(check_dim("d", 16), Ok(()));
        assert!(matches!(
            check_dim("d", 0),
            Err(Error::InvalidInput { name: "d", .. })
        ));
        assert!(check_dim("d", 17).is_err());
        assert_eq!(
            invalid("x", "y"),
            Error::InvalidInput {
                name: "x",
                reason: "y"
            }
        );
        assert_eq!(no_value("r"), Error::NoValue { reason: "r" });
    }

    #[test]
    fn unitary_and_symmetric_checks() {
        let x = [[c(0.0, 0.0), c(1.0, 0.0)], [c(1.0, 0.0), c(0.0, 0.0)]];
        assert_eq!(check_unitary("u", &x), Ok(()));
        let mut bad = x;
        bad[0][1] = c(1.01, 0.0);
        assert!(matches!(
            check_unitary("u", &bad),
            Err(Error::InvalidInput { name: "u", .. })
        ));
        bad[0][1] = c(f64::NAN, 0.0);
        assert!(check_unitary("u", &bad).is_err());
        let mut near = x;
        near[0][1] = c(1.0 + 1e-4, 0.0);
        assert_eq!(check_unitary("u", &near), Ok(()));
        let flat = [x[0][0], x[0][1], x[1][0], x[1][1]];
        assert_eq!(check_slice_unitary("u", 2, &flat), Ok(()));
        assert!(check_slice_unitary("u", 2, &flat[..3]).is_err());
        let mut m = [[c(0.0, 0.0); 4]; 4];
        for (k, row) in m.iter_mut().enumerate() {
            row[k] = c(1.0, 0.0);
        }
        m[2][0] = c(0.5, 0.0);
        assert!(check_symmetric("m", &m).is_err());
        m[0][2] = c(0.5, 0.0);
        assert_eq!(check_symmetric("m", &m), Ok(()));
    }

    #[test]
    fn symmetric_tolerance_boundary() {
        let tol = 1.0 / 1024.0;
        let eye = || {
            let mut m = [[c(0.0, 0.0); 4]; 4];
            for (k, row) in m.iter_mut().enumerate() {
                row[k] = c(1.0, 0.0);
            }
            m
        };
        // A difference exactly at the tolerance passes, in both parts.
        let mut m = eye();
        m[1][0] = c(tol, 0.0);
        assert_eq!(check_symmetric("m", &m), Ok(()));
        m[1][0] = c(0.0, tol);
        assert_eq!(check_symmetric("m", &m), Ok(()));
        // A difference above the tolerance fails, in both parts.
        m[1][0] = c(2.0 * tol, 0.0);
        assert!(check_symmetric("m", &m).is_err());
        m[1][0] = c(0.0, 2.0 * tol);
        assert!(check_symmetric("m", &m).is_err());
        m[1][0] = c(0.0, -2.0 * tol);
        assert!(check_symmetric("m", &m).is_err());
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        let e = Error::InvalidInput {
            name: "u",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input u: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
