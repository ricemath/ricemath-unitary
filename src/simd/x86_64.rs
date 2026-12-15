//! AVX2 kernels. Each lane does the multiplications and the sums of the scalar code in the
//! same order. No fused multiply-add is used.

use core::arch::x86_64::{
    _mm256_add_pd, _mm256_add_ps, _mm256_mul_pd, _mm256_mul_ps, _mm256_set_pd, _mm256_set_ps,
    _mm256_set1_pd, _mm256_storeu_pd, _mm256_storeu_ps, _mm256_sub_pd, _mm256_sub_ps,
};

use crate::complex::Complex;
use crate::float::Float;
use crate::types::{Mat2, Mat4};

/// The four entries of `m` in row-major order, or `None` when one is not finite.
fn finite<T: Float>(m: &Mat2<T>) -> Option<[Complex<T>; 4]> {
    let [[a, b], [c, d]] = *m;
    [a, b, c, d]
        .iter()
        .all(|z| z.is_finite())
        .then_some([a, b, c, d])
}

/// Puts `(x, y)` at row `r`, column `c` of `m`.
fn set<T: Float>(m: &mut Mat4<T>, r: usize, c: usize, x: T, y: T) {
    if let Some(e) = m.get_mut(r).and_then(|row| row.get_mut(c)) {
        *e = Complex::new(x, y);
    }
}

/// `kron` for one lane: the four products of `a[p][q]` with the entries of `b` in one vector.
pub(super) fn kron_f64(a: &Mat2<f64>, b: &Mat2<f64>) -> Option<Mat4<f64>> {
    let (a, b) = (finite(a)?, finite(b)?);
    let mut m = [[Complex::zero(); 4]; 4];
    for (k, z) in a.iter().enumerate() {
        let (mut re, mut im) = ([0.0_f64; 4], [0.0_f64; 4]);
        // SAFETY: the caller checked that the processor has AVX2, and the arrays have 4 f64.
        unsafe { kernel_f64(z, &b, &mut re, &mut im) };
        for (j, (x, y)) in re.iter().zip(im.iter()).enumerate() {
            set(&mut m, 2 * (k / 2) + j / 2, 2 * (k % 2) + j % 2, *x, *y);
        }
    }
    Some(m)
}

/// `a * b[j]` for the four entries of `b`, as the scalar `Complex` product.
#[target_feature(enable = "avx2")]
unsafe fn kernel_f64(
    a: &Complex<f64>,
    b: &[Complex<f64>; 4],
    re: &mut [f64; 4],
    im: &mut [f64; 4],
) {
    let [b0, b1, b2, b3] = *b;
    let bre = _mm256_set_pd(b3.re, b2.re, b1.re, b0.re);
    let bim = _mm256_set_pd(b3.im, b2.im, b1.im, b0.im);
    let (ar, ai) = (_mm256_set1_pd(a.re), _mm256_set1_pd(a.im));
    let r = _mm256_sub_pd(_mm256_mul_pd(ar, bre), _mm256_mul_pd(ai, bim));
    let i = _mm256_add_pd(_mm256_mul_pd(ar, bim), _mm256_mul_pd(ai, bre));
    // SAFETY: `re` has 4 f64; the unaligned store needs no alignment.
    unsafe { _mm256_storeu_pd(re.as_mut_ptr(), r) };
    // SAFETY: `im` has 4 f64; the unaligned store needs no alignment.
    unsafe { _mm256_storeu_pd(im.as_mut_ptr(), i) };
}

/// `kron` for one lane in f32: eight lanes, the two entries `a[p][0]` and `a[p][1]` in one vector.
pub(super) fn kron_f32(a: &Mat2<f32>, b: &Mat2<f32>) -> Option<Mat4<f32>> {
    let (a, b) = (finite(a)?, finite(b)?);
    let mut m = [[Complex::zero(); 4]; 4];
    for p in 0..2 {
        let (mut re, mut im) = ([0.0_f32; 8], [0.0_f32; 8]);
        let pair = [a.get(2 * p).copied()?, a.get(2 * p + 1).copied()?];
        // SAFETY: the caller checked that the processor has AVX2, and the arrays have 8 f32.
        unsafe { kernel_f32(&pair, &b, &mut re, &mut im) };
        for (j, (x, y)) in re.iter().zip(im.iter()).enumerate() {
            set(&mut m, 2 * p + (j / 2) % 2, 2 * (j / 4) + j % 2, *x, *y);
        }
    }
    Some(m)
}

/// `a[q] * b[j]` for `q` in 0..2 and the four entries of `b`, as the scalar `Complex` product.
#[target_feature(enable = "avx2")]
unsafe fn kernel_f32(
    a: &[Complex<f32>; 2],
    b: &[Complex<f32>; 4],
    re: &mut [f32; 8],
    im: &mut [f32; 8],
) {
    let [b0, b1, b2, b3] = *b;
    let [a0, a1] = *a;
    let bre = _mm256_set_ps(b3.re, b2.re, b1.re, b0.re, b3.re, b2.re, b1.re, b0.re);
    let bim = _mm256_set_ps(b3.im, b2.im, b1.im, b0.im, b3.im, b2.im, b1.im, b0.im);
    let ar = _mm256_set_ps(a1.re, a1.re, a1.re, a1.re, a0.re, a0.re, a0.re, a0.re);
    let ai = _mm256_set_ps(a1.im, a1.im, a1.im, a1.im, a0.im, a0.im, a0.im, a0.im);
    let r = _mm256_sub_ps(_mm256_mul_ps(ar, bre), _mm256_mul_ps(ai, bim));
    let i = _mm256_add_ps(_mm256_mul_ps(ar, bim), _mm256_mul_ps(ai, bre));
    // SAFETY: `re` has 8 f32; the unaligned store needs no alignment.
    unsafe { _mm256_storeu_ps(re.as_mut_ptr(), r) };
    // SAFETY: `im` has 8 f32; the unaligned store needs no alignment.
    unsafe { _mm256_storeu_ps(im.as_mut_ptr(), i) };
}
