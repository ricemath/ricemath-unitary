//! The float trait of the crate: the operations that the functions need, for `f32` and `f64`.
//!
//! Design point C1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + Default
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// A quiet NaN.
    const NAN: Self;
    /// Positive infinity.
    const INFINITY: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The nearest value to `pi`.
    const PI: Self;
    /// The nearest value to `pi / 2`.
    const FRAC_PI_2: Self;
    /// The nearest value to `pi / 4`.
    const FRAC_PI_4: Self;
    /// The nearest value to `2 pi`.
    const TAU: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The AVX2 kernel of [`kron`](crate::kron) for one lane, or `None` for the scalar function.
    #[doc(hidden)]
    fn kron_simd(_a: &crate::Mat2<Self>, _b: &crate::Mat2<Self>) -> Option<crate::Mat4<Self>> {
        None
    }

    /// The value nearest to `v`.
    fn from_f64(v: f64) -> Self;
    /// The value of an unsigned integer (exact for `f64`; nearest for `f32` when `v > 2^24`).
    fn from_u32(v: u32) -> Self;
    /// The value of a count (exact up to `2^24` for `f32`); infinity when `v > u32::MAX`.
    fn from_usize(v: usize) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The smaller of two values (`other` when `self` is NaN).
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// The larger of two values (`other` when `self` is NaN).
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// `sqrt(self^2 + other^2)` without overflow or underflow of the squares (libm).
    #[must_use]
    fn hypot(self, other: Self) -> Self;
    /// The sine (libm).
    #[must_use]
    fn sin(self) -> Self;
    /// The cosine (libm).
    #[must_use]
    fn cos(self) -> Self;
    /// The angle of the point `(x, y) = (other, self)` in `[-pi, pi]` (libm `atan2(self, other)`).
    #[must_use]
    fn atan2(self, other: Self) -> Self;
    /// The largest integer value not above `self` (libm).
    #[must_use]
    fn floor(self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
}

macro_rules! impl_common {
    ($t:ty, $bits:ty, $consts:ident) => {
        const ZERO: Self = 0.0;
        const ONE: Self = 1.0;
        const TWO: Self = 2.0;
        const HALF: Self = 0.5;
        const NAN: Self = <$t>::NAN;
        const INFINITY: Self = <$t>::INFINITY;
        const EPSILON: Self = <$t>::EPSILON;
        const PI: Self = core::$consts::consts::PI;
        const FRAC_PI_2: Self = core::$consts::consts::FRAC_PI_2;
        const FRAC_PI_4: Self = core::$consts::consts::FRAC_PI_4;
        const TAU: Self = core::$consts::consts::TAU;
        const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

        #[inline]
        fn from_u32(v: u32) -> Self {
            Self::from_f64(f64::from(v))
        }
        #[inline]
        fn from_usize(v: usize) -> Self {
            u32::try_from(v).map_or(Self::INFINITY, Self::from_u32)
        }
        #[inline]
        fn abs(self) -> Self {
            <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
        }
        #[inline]
        fn min(self, other: Self) -> Self {
            if self < other { self } else { other }
        }
        #[inline]
        fn max(self, other: Self) -> Self {
            if self > other { self } else { other }
        }
        #[inline]
        fn is_nan(self) -> bool {
            <$t>::is_nan(self)
        }
        #[inline]
        fn is_finite(self) -> bool {
            <$t>::is_finite(self)
        }
    };
}

macro_rules! impl_libm {
    ($sqrt:path, $hypot:path, $sin:path, $cos:path, $atan2:path, $floor:path) => {
        #[inline]
        fn sqrt(self) -> Self {
            $sqrt(self)
        }
        #[inline]
        fn hypot(self, other: Self) -> Self {
            $hypot(self, other)
        }
        #[inline]
        fn sin(self) -> Self {
            $sin(self)
        }
        #[inline]
        fn cos(self) -> Self {
            $cos(self)
        }
        #[inline]
        fn atan2(self, other: Self) -> Self {
            $atan2(self, other)
        }
        #[inline]
        fn floor(self) -> Self {
            $floor(self)
        }
    };
}

impl Float for f32 {
    impl_common!(f32, u32, f32);
    impl_libm!(
        libm::sqrtf,
        libm::hypotf,
        libm::sinf,
        libm::cosf,
        libm::atan2f,
        libm::floorf
    );

    #[inline]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the rounding of f64 to the nearest f32 is the purpose of this function"
    )]
    fn from_f64(v: f64) -> Self {
        v as f32
    }
    #[inline]
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
    #[cfg(feature = "simd")]
    fn kron_simd(a: &crate::Mat2<f32>, b: &crate::Mat2<f32>) -> Option<crate::Mat4<f32>> {
        crate::simd::kron_f32(a, b)
    }
}

impl Float for f64 {
    impl_common!(f64, u64, f64);
    impl_libm!(
        libm::sqrt,
        libm::hypot,
        libm::sin,
        libm::cos,
        libm::atan2,
        libm::floor
    );

    #[inline]
    fn from_f64(v: f64) -> Self {
        v
    }
    #[inline]
    fn to_f64(self) -> f64 {
        self
    }
    #[cfg(feature = "simd")]
    fn kron_simd(a: &crate::Mat2<f64>, b: &crate::Mat2<f64>) -> Option<crate::Mat4<f64>> {
        crate::simd::kron_f64(a, b)
    }
}

#[cfg(test)]
mod tests {
    use super::Float;

    fn same<T: Float>(a: T, b: T) -> bool {
        a.to_f64().to_bits() == b.to_f64().to_bits()
    }

    #[test]
    fn libm_functions_are_used() {
        assert!(same(Float::sqrt(4.0_f64), 2.0));
        assert!(same(Float::sqrt(9.0_f32), 3.0));
        assert!(same(Float::hypot(3.0_f64, 4.0), 5.0));
        assert!(same(Float::hypot(3e30_f32, 4e30), 5e30));
        assert!(same(Float::sin(0.0_f64), 0.0));
        assert!(same(Float::cos(0.0_f32), 1.0));
        assert!(same(Float::atan2(0.0_f64, -1.0), <f64 as Float>::PI));
        assert!(same(Float::atan2(1.0_f32, 0.0), <f32 as Float>::FRAC_PI_2));
        assert!(same(Float::floor(-0.5_f64), -1.0));
        assert!(same(Float::floor(2.5_f32), 2.0));
    }

    #[test]
    fn conversions() {
        assert!(same(<f32 as Float>::from_f64(0.5), 0.5_f32));
        assert!(same(<f64 as Float>::from_u32(7), 7.0));
        assert!(same(<f32 as Float>::from_u32(3), 3.0));
        assert!(same(<f64 as Float>::from_usize(64), 64.0));
        assert!(same(<f32 as Float>::from_usize(5), 5.0));
        assert!(same(Float::to_f64(0.5_f32), 0.5));
    }

    #[test]
    fn constants_and_flags() {
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(<f64 as Float>::INFINITY));
        assert!(Float::is_finite(<f32 as Float>::TAU));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert!(same(<f64 as Float>::TWO * <f64 as Float>::HALF, 1.0));
        assert!(same(<f64 as Float>::FRAC_PI_4 * 4.0, <f64 as Float>::PI));
        assert!(same(<f32 as Float>::FRAC_PI_2 * 4.0, <f32 as Float>::TAU));
        assert!(same(<f32 as Float>::EPSILON, f32::EPSILON));
        assert!(same(<f32 as Float>::ZERO + <f32 as Float>::ONE, 1.0));
        assert!(same(Float::abs(-2.5_f32), 2.5));
        assert!(same(Float::abs(-0.0_f64), 0.0));
        assert!(same(Float::min(1.0_f64, 2.0), 1.0));
        assert!(same(Float::max(1.0_f32, 2.0), 2.0));
    }
}
