//! A small complex number type for the entries of states, matrices and operators.
//!
//! Design point C2 (`PLAN.md`). The operations are the plain formulas, in the order written
//! here; the modulus uses `hypot`. `tools/oracle/mirror.py` follows the same operations.

use core::ops::{Add, Mul, Neg, Sub};

use crate::float::Float;

/// A complex number `re + i im`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Complex<T> {
    /// The real part.
    pub re: T,
    /// The imaginary part.
    pub im: T,
}

impl<T: Float> Complex<T> {
    /// `re + i im`.
    /// # Usage
    /// Construct a value from its real and imaginary parts.
    /// # Examples
    /// ```
    /// let z = ricemath_unitary::Complex::new(2.0_f64, 3.0); assert_eq!(z.re, 2.0);
    /// ```
    /// # See also
    /// [`Self::real`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complex-new`.
    #[must_use]
    pub const fn new(re: T, im: T) -> Self {
        Self { re, im }
    }

    /// The real number `re + i 0`.
    /// # Usage
    /// Construct a value with a zero imaginary part.
    /// # Examples
    /// ```
    /// assert_eq!(ricemath_unitary::Complex::real(2.0_f64).im, 0.0);
    /// ```
    /// # See also
    /// [`Self::new`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complex-real`.
    #[must_use]
    pub fn real(re: T) -> Self {
        Self { re, im: T::ZERO }
    }

    /// 0.
    /// # Usage
    /// Construct the additive identity for the chosen scalar type.
    /// # Examples
    /// ```
    /// assert_eq!(ricemath_unitary::Complex::<f64>::zero().re, 0.0);
    /// ```
    /// # See also
    /// [`Self::one`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complex-zero`.
    #[must_use]
    pub fn zero() -> Self {
        Self::real(T::ZERO)
    }

    /// 1.
    /// # Usage
    /// Construct the multiplicative identity for the chosen scalar type.
    /// # Examples
    /// ```
    /// assert_eq!(ricemath_unitary::Complex::<f64>::one().re, 1.0);
    /// ```
    /// # See also
    /// [`Self::zero`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complex-one`.
    #[must_use]
    pub fn one() -> Self {
        Self::real(T::ONE)
    }

    /// The complex conjugate `re - i im`.
    /// # Usage
    /// Conjugate a complex value by reversing its imaginary part.
    /// # Examples
    /// ```
    /// assert_eq!(ricemath_unitary::Complex::new(2.0_f64, 3.0).conj().im, -3.0);
    /// ```
    /// # See also
    /// [`Self::norm_sqr`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complex-conj`.
    #[must_use]
    pub fn conj(self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }

    /// `re^2 + im^2`.
    /// # Usage
    /// Compute the squared modulus without taking a square root.
    /// # Examples
    /// ```
    /// assert_eq!(ricemath_unitary::Complex::new(3.0_f64, 4.0).norm_sqr(), 25.0);
    /// ```
    /// # See also
    /// [`Self::abs`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complex-norm_sqr`.
    #[must_use]
    pub fn norm_sqr(self) -> T {
        self.re * self.re + self.im * self.im
    }

    /// The modulus `|z|`, computed with `hypot`.
    /// # Usage
    /// Compute the modulus with scaling that avoids intermediate overflow.
    /// # Examples
    /// ```
    /// assert_eq!(ricemath_unitary::Complex::new(3.0_f64, 4.0).abs(), 5.0);
    /// ```
    /// # See also
    /// [`Self::norm_sqr`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complex-abs`.
    #[must_use]
    pub fn abs(self) -> T {
        self.re.hypot(self.im)
    }

    /// The product with a real number: `(re s, im s)`.
    /// # Usage
    /// Multiply both parts by a real scalar.
    /// # Examples
    /// ```
    /// assert_eq!(ricemath_unitary::Complex::new(2.0_f64, 3.0).scale(2.0).im, 6.0);
    /// ```
    /// # See also
    /// [`Self::mul_i`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complex-scale`.
    #[must_use]
    pub fn scale(self, s: T) -> Self {
        Self {
            re: self.re * s,
            im: self.im * s,
        }
    }

    /// True when both parts are finite.
    /// # Usage
    /// Check both parts before using a value in a numerical calculation.
    /// # Examples
    /// ```
    /// assert!(ricemath_unitary::Complex::new(2.0_f64, 3.0).is_finite());
    /// ```
    /// # See also
    /// [`Self::new`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complex-is_finite`.
    #[must_use]
    pub fn is_finite(self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }

    /// The argument in `[-pi, pi]`: `atan2(im + 0, re + 0)`.
    ///
    /// The additions of `+0` turn a negative zero into a positive zero, so the result does
    /// not depend on the sign of a zero part: `arg(0) = 0`, `arg(-1) = pi` (as in the
    /// oracle, which has no signed zeros).
    /// # Usage
    /// Compute the phase angle in radians, including the zero convention above.
    /// # Examples
    /// ```
    /// assert_eq!(ricemath_unitary::Complex::new(1.0_f64, 0.0).arg(), 0.0);
    /// ```
    /// # See also
    /// [`Self::cis`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complex-arg`.
    #[must_use]
    pub fn arg(self) -> T {
        (self.im + T::ZERO).atan2(self.re + T::ZERO)
    }

    /// `e^(i t) = cos t + i sin t`.
    /// # Usage
    /// Construct a unit complex value from an angle in radians.
    /// # Examples
    /// ```
    /// assert_eq!(ricemath_unitary::Complex::<f64>::cis(0.0), ricemath_unitary::Complex::one());
    /// ```
    /// # See also
    /// [`Self::arg`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complex-cis`.
    #[must_use]
    pub fn cis(t: T) -> Self {
        Self::new(t.cos(), t.sin())
    }

    /// The product with `i`: `(-im, re)` (exact).
    /// # Usage
    /// Rotate a value by pi/2 without transcendental operations.
    /// # Examples
    /// ```
    /// assert_eq!(ricemath_unitary::Complex::new(2.0_f64, 3.0).mul_i().re, -3.0);
    /// ```
    /// # See also
    /// [`Self::scale`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complex-mul_i`.
    #[must_use]
    pub fn mul_i(self) -> Self {
        Self::new(-self.im, self.re)
    }
}

impl<T: Float> Add for Complex<T> {
    type Output = Self;
    fn add(self, q: Self) -> Self {
        Self::new(self.re + q.re, self.im + q.im)
    }
}

impl<T: Float> Sub for Complex<T> {
    type Output = Self;
    fn sub(self, q: Self) -> Self {
        Self::new(self.re - q.re, self.im - q.im)
    }
}

impl<T: Float> Mul for Complex<T> {
    type Output = Self;
    /// `(p.re q.re - p.im q.im) + i (p.re q.im + p.im q.re)`.
    fn mul(self, q: Self) -> Self {
        Self::new(
            self.re * q.re - self.im * q.im,
            self.re * q.im + self.im * q.re,
        )
    }
}

impl<T: Float> Neg for Complex<T> {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.re, -self.im)
    }
}

#[cfg(test)]
mod tests {
    use super::Complex;
    use crate::float::Float;

    fn same(a: Complex<f64>, re: f64, im: f64) -> bool {
        a.re.to_bits() == re.to_bits() && a.im.to_bits() == im.to_bits()
    }

    #[test]
    fn arithmetic() {
        let p = Complex::new(1.0_f64, 2.0);
        let q = Complex::new(3.0_f64, -1.0);
        assert!(same(p + q, 4.0, 1.0));
        assert!(same(p - q, -2.0, 3.0));
        assert!(same(p * q, 5.0, 5.0));
        assert!(same(-p, -1.0, -2.0));
        assert!(same(p.conj(), 1.0, -2.0));
        assert!(same(p.scale(0.5), 0.5, 1.0));
        assert!(same(Complex::zero() + Complex::one(), 1.0, 0.0));
        assert!(same(Complex::real(2.5), 2.5, 0.0));
    }

    #[test]
    fn modulus_and_flags() {
        let z = Complex::new(3.0_f32, 4.0);
        assert!(Float::abs(z.abs() - 5.0) <= 0.0);
        assert!(Float::abs(z.norm_sqr() - 25.0) <= 0.0);
        let big = Complex::new(3e30_f32, 4e30);
        assert!(big.abs().is_finite());
        assert!(z.is_finite());
        assert!(!Complex::new(1.0_f64, f64::NAN).is_finite());
        assert_eq!(Complex::<f64>::default(), Complex::zero());
    }

    #[test]
    fn argument_and_unit_numbers() {
        let pi = <f64 as Float>::PI;
        assert_eq!(Complex::new(-1.0_f64, 0.0).arg().to_bits(), pi.to_bits());
        assert_eq!(Complex::new(-1.0_f64, -0.0).arg().to_bits(), pi.to_bits());
        assert_eq!(
            Complex::new(-0.0_f64, -0.0).arg().to_bits(),
            0.0_f64.to_bits()
        );
        assert!(Float::abs(Complex::new(0.0_f32, 2.0).arg() - <f32 as Float>::FRAC_PI_2) <= 0.0);
        let z = Complex::<f64>::cis(0.0);
        assert!(same(z, 1.0, 0.0));
        assert!(same(Complex::new(1.0, 2.0).mul_i(), -2.0, 1.0));
    }
}
