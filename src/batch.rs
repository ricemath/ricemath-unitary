//! Batch functions: many inputs in one call, slices in and slices out.
//!
//! The scalar function is the definition. Lane `k` of a batch result has the same bits, or the
//! same error, as the scalar function on the inputs of lane `k`. Chunks of at most 64 lanes run
//! through the kernel of [`batch_kernel`]. Nothing is allocated.
//!
//! ```text
//! pub fn frobenius_distance_batch<T: Float>(d: usize, u: &[Complex<T>], v: &[Complex<T>], out: &mut [Result<T, Error>]) -> Result<(), BatchError>
//! pub fn trace_overlap_batch<T: Float>(d: usize, u: &[Complex<T>], v: &[Complex<T>], out: &mut [Result<Complex<T>, Error>]) -> Result<(), BatchError>
//! pub fn kron_batch<T: Float>(a: &[Mat2<T>], b: &[Mat2<T>], out: &mut [Result<Mat4<T>, Error>]) -> Result<(), BatchError>
//! pub fn batch_kernel() -> &'static str
//! ```

mod kernel;

use core::fmt;

use crate::complex::Complex;
use crate::distance::frobenius_distance;
use crate::error::{Error, check_dim};
use crate::float::Float;
use crate::gates::kron;
use crate::overlap::trace_overlap;
use crate::types::{Mat2, Mat4};

use kernel::{LANES, run_chunk};

/// A slice has the wrong length for the batch. Nothing was written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BatchError {
    /// The name of the argument, as in the signature.
    pub name: &'static str,
    /// The length that the batch needs.
    pub expected: usize,
    /// The length that the caller gave.
    pub got: usize,
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "batch length {}: need {}, got {}",
            self.name, self.expected, self.got
        )
    }
}

impl core::error::Error for BatchError {}

/// Tells you the name of the code that does the batch work. The name is "scalar", "avx2" or
/// "neon". The name never changes the numbers.
///
/// The name of the kernel that the batch functions use: `"scalar"`, or `"avx2"` with the
/// feature `simd` on a processor with AVX2, or `"neon"` on ARM64.
///
/// # Usage
///
/// Call it to log or test which kernel runs. The result never changes the numbers.
///
/// # Examples
///
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_unitary::batch_kernel()));
/// ```
///
/// # How it fits
///
/// It reports the kernel of [`frobenius_distance_batch`],
/// [`trace_overlap_batch`] and [`kron_batch`].
/// `force_scalar_kernel` (feature `simd`) turns the plain kernel on.
///
/// # See also
///
/// - [`frobenius_distance_batch`]: a batch function that uses the kernel.
///
/// # References
///
/// - Method: `docs/methods/batch.md#batch_kernel`.
#[must_use]
pub fn batch_kernel() -> &'static str {
    kernel::name()
}

/// Turns the scalar code on for the batch work, for tests. It never changes the numbers.
///
/// Forces the scalar kernel (`true`) or lets the processor check choose (`false`). A test hook:
/// the bits of a result do not depend on it.
///
/// # Usage
///
/// Call it with `true` before a test to run the scalar kernel. Call it with `false` to undo it.
///
/// # Examples
///
/// ```
/// ricemath_unitary::force_scalar_kernel(true);
/// assert_eq!(ricemath_unitary::batch_kernel(), "scalar");
/// ricemath_unitary::force_scalar_kernel(false);
/// ```
///
/// # How it fits
///
/// After the call with `true`, [`batch_kernel`] returns "scalar". The
/// batch functions are [`frobenius_distance_batch`],
/// [`trace_overlap_batch`] and [`kron_batch`].
///
/// # See also
///
/// - [`batch_kernel`]: the name of the kernel in use.
///
/// # References
///
/// - Method: `docs/methods/batch.md#force_scalar_kernel`.
#[cfg(feature = "simd")]
pub fn force_scalar_kernel(on: bool) {
    crate::simd::force_scalar(on);
}

/// Checks one slice against the lane count `n` and the lane width.
fn need<A>(name: &'static str, s: &[A], expected: usize) -> Result<(), BatchError> {
    if s.len() == expected {
        Ok(())
    } else {
        Err(BatchError {
            name,
            expected,
            got: s.len(),
        })
    }
}

/// The shared body of the two operator-pair batches. `d` outside `1..=MAX_DIM` gives the
/// scalar error in every lane.
fn pairs<T: Float, O>(
    d: usize,
    u: &[Complex<T>],
    v: &[Complex<T>],
    out: &mut [Result<O, Error>],
    f: &impl Fn(&[Complex<T>], &[Complex<T>]) -> Result<O, Error>,
) -> Result<(), BatchError> {
    if let Err(e) = check_dim("d", d) {
        for o in out.iter_mut() {
            *o = Err(e);
        }
        return Ok(());
    }
    let width = d * d;
    let total = out.len().saturating_mul(width);
    need("u", u, total)?;
    need("v", v, total)?;
    for ((x, y), o) in u
        .chunks(LANES * width)
        .zip(v.chunks(LANES * width))
        .zip(out.chunks_mut(LANES))
    {
        run_chunk(width, x, y, o, f);
    }
    Ok(())
}

/// Measures the distance between many pairs of gates in one call. You need it when you compare
/// a long list of gates with a list of target gates.
///
/// [`frobenius_distance`] for `out.len()` pairs of `d x d` operators.
///
/// # Usage
///
/// `u` and `v` hold the operators one after the other, each `d * d` entries, row-major. Lane
/// `k` of `out` gets the result for operator `k`. A bad operator spoils only its own lane. The
/// lane has the bits of the scalar function, in f64 and f32.
///
/// # Errors
///
/// [`BatchError`] `"u"` or `"v"` when the length is not `out.len() * d * d`; nothing is written.
/// A `d` outside `1..=MAX_DIM` is not a length error: each lane gets the `"d"` error of the
/// scalar function. Other errors of the scalar function are in the lane.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::{Complex, frobenius_distance_batch};
/// let u = [Complex::one(), Complex::one()];
/// let v = [Complex::real(-1.0_f64), Complex::one()];
/// let mut out = [Ok(0.0); 2];
/// frobenius_distance_batch(1, &u, &v, &mut out).unwrap();
/// assert_eq!(out, [Ok(2.0), Ok(0.0)]);
/// ```
///
/// # How it fits
///
/// It does the work of [`frobenius_distance`] for many pairs.
/// [`batch_kernel`] tells which code runs the chunks.
///
/// # See also
///
/// - [`frobenius_distance`]: the scalar function.
/// - [`trace_overlap_batch`]: the overlap for many pairs.
///
/// # References
///
/// - Same method as [`frobenius_distance`]; see its references.
pub fn frobenius_distance_batch<T: Float>(
    d: usize,
    u: &[Complex<T>],
    v: &[Complex<T>],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    pairs(d, u, v, out, &|x, y| frobenius_distance(d, x, y))
}

/// Finds the overlap number of many pairs of gates in one call. You need it when you compare a
/// long list of gates and want the phase too.
///
/// [`trace_overlap`] for `out.len()` pairs of `d x d` operators.
///
/// # Usage
///
/// The layout is the one of [`frobenius_distance_batch`]. The first operator is the conjugated
/// one, as in the scalar function.
///
/// # Errors
///
/// [`BatchError`] `"u"` or `"v"` when the length is not `out.len() * d * d`; nothing is written.
/// A `d` outside `1..=MAX_DIM` gives the `"d"` error in each lane. Other errors of the scalar
/// function are in the lane.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::{Complex, trace_overlap_batch};
/// let u = [Complex::one(), Complex::one()];
/// let mut out = [Ok(Complex::zero()); 2];
/// trace_overlap_batch(1, &u, &u, &mut out).unwrap();
/// assert_eq!(out, [Ok(Complex::<f64>::one()); 2]);
/// ```
///
/// # How it fits
///
/// It does the work of [`trace_overlap`] for many pairs.
/// [`batch_kernel`] tells which code runs the chunks.
///
/// # See also
///
/// - [`trace_overlap`]: the scalar function.
/// - [`frobenius_distance_batch`]: the distance for many pairs.
///
/// # References
///
/// - Same method as [`trace_overlap`]; see its references.
pub fn trace_overlap_batch<T: Float>(
    d: usize,
    u: &[Complex<T>],
    v: &[Complex<T>],
    out: &mut [Result<Complex<T>, Error>],
) -> Result<(), BatchError> {
    pairs(d, u, v, out, &|x, y| trace_overlap(d, x, y))
}

/// Puts many pairs of one-qubit gates side by side in one call. You need it when you build a
/// long list of two-qubit gates.
///
/// [`kron`] for `out.len()` pairs of one-qubit operators.
///
/// # Usage
///
/// `a` and `b` hold one operator for each lane of `out`. A bad operator spoils only its lane.
///
/// # Errors
///
/// [`BatchError`] `"a"` or `"b"` when the length is not `out.len()`; nothing is written. Other
/// errors of the scalar function are in the lane.
///
/// # Examples
///
/// ```
/// use ricemath_unitary::{Complex, kron, kron_batch};
/// let x = [[Complex::zero(), Complex::one()], [Complex::one(), Complex::<f64>::zero()]];
/// let mut out = [kron(&x, &x); 1];
/// kron_batch(&[x], &[x], &mut out).unwrap();
/// assert_eq!(out[0], kron(&x, &x));
/// ```
///
/// # How it fits
///
/// It does the work of [`kron`] for many pairs.
/// [`batch_kernel`] tells which code runs the chunks.
///
/// # See also
///
/// - [`kron`]: the scalar function.
///
/// # References
///
/// - Same method as [`kron`]; see its references.
pub fn kron_batch<T: Float>(
    a: &[Mat2<T>],
    b: &[Mat2<T>],
    out: &mut [Result<Mat4<T>, Error>],
) -> Result<(), BatchError> {
    need("a", a, out.len())?;
    need("b", b, out.len())?;
    for ((x, y), o) in a
        .chunks(LANES)
        .zip(b.chunks(LANES))
        .zip(out.chunks_mut(LANES))
    {
        run_chunk(1, x, y, o, &|p, q| match (p.first(), q.first()) {
            (Some(p), Some(q)) => T::kron_simd(p, q).map_or_else(|| kron(p, q), Ok),
            _ => Err(Error::NoValue {
                reason: "empty lane",
            }),
        });
    }
    Ok(())
}
