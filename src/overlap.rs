//! The unitarity defect of an operator and the trace overlap `Tr(U^dagger V)` of two
//! operators of any dimension up to [`MAX_DIM`](crate::MAX_DIM).
//!
//! The specification is in spec/overlap.yaml and the tests are in tests/overlap.rs. The
//! modules fidelity and distance call [`trace_overlap`].
//!
//! Operators are row-major slices of `d * d` [`Complex`] entries.

use crate::complex::Complex;
use crate::error::{Error, check_dim, check_slice, check_slice_unitary};
use crate::float::Float;
use crate::linalg::{defect_slice, sat};

/// Tells you how far a matrix is from a valid gate. You need it to see if a matrix is good
/// enough before you use it.
///
/// The unitarity defect of the `d x d` operator `u`: the largest real or imaginary part, in
/// magnitude, of the entries of `U^dagger U - I`, with
/// `(U^dagger U)_ij = sum_k conj(u_ki) u_kj` (`k` ascending).
///
/// The unitarity rule of every other function (design point C4) is `defect <= 2^-10`.
///
/// # Usage
///
/// Use it to see how far a matrix is from unitary, for example before a call that rejects it.
/// To compare two operators use [`trace_overlap`] or a distance function instead.
/// `d` is the matrix dimension (`1..=MAX_DIM`), not the number of qubits.
/// `u` holds `d * d` finite entries, row-major; it need not be unitary. The result has no unit.
/// Do not read it as a norm of `U^dagger U - I`: it is the largest single real or imaginary part.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"d"` for `d` outside `1..=MAX_DIM`; `"u"` for a length other than
/// `d * d` or a NaN or infinite entry.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::{Complex, unitarity_defect};
/// let half = [Complex::new(0.5_f64, 0.0), Complex::zero(), Complex::zero(), Complex::one()];
/// assert!((unitarity_defect(2, &half).unwrap() - 0.75).abs() < 1e-16);
/// ```
///
/// # How it fits
///
/// Call it before other functions when you doubt a matrix.
/// [`trace_overlap`] compares two matrices that pass this test.
/// [`special_unitary`](crate::special_unitary) can clean a matrix that is nearly unitary. The
/// method is described in [Unitary matrix](https://en.wikipedia.org/wiki/Unitary_matrix).
///
/// # See also
///
/// - [`trace_overlap`]: compares two operators that pass the unitarity rule.
/// - [`frobenius_distance`](crate::frobenius_distance): distance between two operators.
/// - [`special_unitary`](crate::special_unitary): replaces a nearly unitary matrix by its
///   special unitary polar factor.
///
/// # References
///
/// - Method: `docs/methods/overlap.md#unitarity_defect`.
pub fn unitarity_defect<T: Float>(d: usize, u: &[Complex<T>]) -> Result<T, Error> {
    check_dim("d", d)?;
    check_slice("u", d, u)?;
    Ok(defect_slice(d, u))
}

/// Gives one complex number that tells how much two gates agree. You need it as a base for the
/// other scores.
///
/// The trace overlap `Tr(U^dagger V) = sum_ij conj(u_ij) v_ij` of two unitary `d x d`
/// operators, summed in row-major order from 0.
///
/// `|Tr(U^dagger V)| = d` exactly when `V = e^(i g) U`; the fidelity and distance functions
/// are built on it.
///
/// # Usage
///
/// Use it when you need the complex number itself, with its phase. For a score or a metric
/// use a fidelity or distance function instead.
/// `d` is the dimension (`1..=MAX_DIM`), not the number of qubits.
/// `u` and `v` hold `d * d` entries, row-major, each with defect at most `2^-10`.
/// The result is not divided by `d`. The first argument is the conjugated one: do not swap them.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"d"` for `d` outside `1..=MAX_DIM`; `"u"` or `"v"` for a length
/// other than `d * d`, a NaN or infinite entry, or an operator outside the unitarity rule
/// (design point C4).
///
/// # Examples
///
/// ```
/// use ricemath_unitary::{Complex, trace_overlap};
/// let x = [Complex::zero(), Complex::one(), Complex::one(), Complex::<f64>::zero()];
/// let z = [Complex::one(), Complex::zero(), Complex::zero(), Complex::new(-1.0, 0.0)];
/// assert_eq!(trace_overlap(2, &x, &x).unwrap(), Complex::new(2.0, 0.0));
/// assert_eq!(trace_overlap(2, &x, &z).unwrap(), Complex::zero());
/// ```
///
/// # How it fits
///
/// [`process_fidelity`](crate::process_fidelity) squares its size.
/// [`phase_invariant_distance`](crate::phase_invariant_distance) uses its size.
/// [`trace_overlap_batch`](crate::trace_overlap_batch) does many pairs in one call. The method
/// is described in [Trace](https://en.wikipedia.org/wiki/Trace_(linear_algebra)).
///
/// # See also
///
/// - [`process_fidelity`](crate::process_fidelity): a phase-free score built on this overlap.
/// - [`average_gate_fidelity`](crate::average_gate_fidelity): the fidelity averaged over states.
/// - [`phase_invariant_distance`](crate::phase_invariant_distance): a distance that ignores
///   the global phase.
/// - [`unitarity_defect`]: checks one operator against the unitarity rule.
///
/// # References
///
/// - Method: `docs/methods/overlap.md#trace_overlap`.
/// - Nielsen, M. A.; Chuang, I. L. (2000), Quantum Computation and Quantum Information; see-also; not read.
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
