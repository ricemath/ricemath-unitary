//! The unitarity defect of an operator and the trace overlap `Tr(U^dagger V)` of two
//! operators of any dimension up to [`MAX_DIM`](crate::MAX_DIM).
//!
//! Status: implemented in the seed (spec `spec/overlap.yaml`). The rows `fidelity` and
//! `distance` call [`trace_overlap`].
//!
//! Operators are row-major slices of `d * d` [`Complex`] entries.

use crate::complex::Complex;
use crate::error::{Error, check_dim, check_slice, check_slice_unitary};
use crate::float::Float;
use crate::linalg::{defect_slice, sat};

/// The unitarity defect of the `d x d` operator `u`: the largest real or imaginary part, in
/// magnitude, of the entries of `U^dagger U - I`, with
/// `(U^dagger U)_ij = sum_k conj(u_ki) u_kj` (`k` ascending).
///
/// The unitarity rule of every other function (design point C4) is `defect <= 2^-10`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"d"` for `d` outside `1..=MAX_DIM`; `"u"` for a length other than
/// `d * d` or a NaN or infinite entry.
///
/// # Example
///
/// ```
/// use ricemath_unitary::Complex;
/// use ricemath_unitary::overlap::unitarity_defect;
/// let half = [Complex::new(0.5_f64, 0.0), Complex::zero(), Complex::zero(), Complex::one()];
/// assert!((unitarity_defect(2, &half).unwrap() - 0.75).abs() < 1e-16);
/// ```
pub fn unitarity_defect<T: Float>(d: usize, u: &[Complex<T>]) -> Result<T, Error> {
    check_dim("d", d)?;
    check_slice("u", d, u)?;
    Ok(defect_slice(d, u))
}

/// The trace overlap `Tr(U^dagger V) = sum_ij conj(u_ij) v_ij` of two unitary `d x d`
/// operators, summed in row-major order from 0.
///
/// `|Tr(U^dagger V)| = d` exactly when `V = e^(i g) U`; the fidelity and distance functions
/// are built on it.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"d"` for `d` outside `1..=MAX_DIM`; `"u"` or `"v"` for a length
/// other than `d * d`, a NaN or infinite entry, or an operator outside the unitarity rule
/// (design point C4).
///
/// # Example
///
/// ```
/// use ricemath_unitary::Complex;
/// use ricemath_unitary::overlap::trace_overlap;
/// let x = [Complex::zero(), Complex::one(), Complex::one(), Complex::<f64>::zero()];
/// let z = [Complex::one(), Complex::zero(), Complex::zero(), Complex::new(-1.0, 0.0)];
/// assert_eq!(trace_overlap(2, &x, &x).unwrap(), Complex::new(2.0, 0.0));
/// assert_eq!(trace_overlap(2, &x, &z).unwrap(), Complex::zero());
/// ```
pub fn trace_overlap<T: Float>(
    d: usize,
    u: &[Complex<T>],
    v: &[Complex<T>],
) -> Result<Complex<T>, Error> {
    check_dim("d", d)?;
    check_slice_unitary("u", d, u)?;
    check_slice_unitary("v", d, v)?;
    let mut t = Complex::zero();
    for k in 0..d * d {
        t = t + sat(u, k).conj() * sat(v, k);
    }
    Ok(t)
}

#[cfg(test)]
mod tests {
    use super::{trace_overlap, unitarity_defect};
    use crate::complex::Complex;
    use crate::error::Error;

    #[test]
    fn overlap_and_defect() {
        let s = [
            Complex::one(),
            Complex::zero(),
            Complex::zero(),
            Complex::new(0.0_f32, 1.0),
        ];
        assert_eq!(trace_overlap(2, &s, &s).unwrap(), Complex::new(2.0, 0.0));
        assert!(unitarity_defect(2, &s).unwrap() <= 0.0);
        assert!(matches!(
            trace_overlap(0, &s, &s),
            Err(Error::InvalidInput { name: "d", .. })
        ));
        let mut bad = s;
        bad[0] = Complex::new(2.0, 0.0);
        assert!(matches!(
            trace_overlap(2, &s, &bad),
            Err(Error::InvalidInput { name: "v", .. })
        ));
        assert!(matches!(
            unitarity_defect(2, &s[..3]),
            Err(Error::InvalidInput { name: "u", .. })
        ));
    }
}
