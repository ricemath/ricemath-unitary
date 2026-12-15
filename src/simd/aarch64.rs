//! NEON kernels. Products and sums follow the scalar complex product in the same order.
//! Separate multiply and add instructions preserve rounding; no fused multiply-add is used.

use core::arch::aarch64::{
    vaddq_f32, vaddq_f64, vdupq_n_f32, vdupq_n_f64, vld1q_f32, vld1q_f64, vmulq_f32, vmulq_f64,
    vst1q_f32, vst1q_f64, vsubq_f32, vsubq_f64,
};

use crate::complex::Complex;
use crate::float::Float;
use crate::linalg::put;
use crate::types::{Mat2, Mat4};

/// The entries in row-major order, or `None` if a scalar input check must run.
fn finite<T: Float>(m: &Mat2<T>) -> Option<[Complex<T>; 4]> {
    let [[a, b], [c, d]] = *m;
    [a, b, c, d]
        .iter()
        .all(|z| z.is_finite())
        .then_some([a, b, c, d])
}

/// One Kronecker product, with two f64 products per vector.
pub(super) fn kron_f64(a: &Mat2<f64>, b: &Mat2<f64>) -> Option<Mat4<f64>> {
    let (a, b) = (finite(a)?, finite(b)?);
    let mut m = [[Complex::zero(); 4]; 4];
    for (k, z) in a.iter().enumerate() {
        for (r, row) in b.chunks_exact(2).enumerate() {
            let [b0, b1] = row else { return None };
            let bre = [b0.re, b1.re];
            let bim = [b0.im, b1.im];
            let (mut re, mut im) = ([0.0; 2], [0.0; 2]);
            // SAFETY: NEON is present on ARM64. All buffers contain two f64 entries.
            unsafe { product_f64(z, &bre, &bim, &mut re, &mut im) };
            for (s, (x, y)) in re.iter().zip(im.iter()).enumerate() {
                put(
                    &mut m,
                    2 * (k / 2) + r,
                    2 * (k % 2) + s,
                    Complex::new(*x, *y),
                );
            }
        }
    }
    Some(m)
}

/// Two scalar complex products with separate rounding for each operation.
#[target_feature(enable = "neon")]
unsafe fn product_f64(
    a: &Complex<f64>,
    bre: &[f64; 2],
    bim: &[f64; 2],
    re: &mut [f64; 2],
    im: &mut [f64; 2],
) {
    // SAFETY: each input has two f64 entries. These loads accept unaligned pointers.
    let br = unsafe { vld1q_f64(bre.as_ptr()) };
    // SAFETY: `bim` has two f64 entries, and no alignment is required.
    let bi = unsafe { vld1q_f64(bim.as_ptr()) };
    let (ar, ai) = (vdupq_n_f64(a.re), vdupq_n_f64(a.im));
    let r = vsubq_f64(vmulq_f64(ar, br), vmulq_f64(ai, bi));
    let i = vaddq_f64(vmulq_f64(ar, bi), vmulq_f64(ai, br));
    // SAFETY: `re` has two f64 entries, and no alignment is required.
    unsafe { vst1q_f64(re.as_mut_ptr(), r) };
    // SAFETY: `im` has two f64 entries, and no alignment is required.
    unsafe { vst1q_f64(im.as_mut_ptr(), i) };
}

/// One Kronecker product, with four f32 products per vector.
pub(super) fn kron_f32(a: &Mat2<f32>, b: &Mat2<f32>) -> Option<Mat4<f32>> {
    let (a, b) = (finite(a)?, finite(b)?);
    let [b0, b1, b2, b3] = b;
    let bre = [b0.re, b1.re, b2.re, b3.re];
    let bim = [b0.im, b1.im, b2.im, b3.im];
    let mut m = [[Complex::zero(); 4]; 4];
    for (k, z) in a.iter().enumerate() {
        let (mut re, mut im) = ([0.0; 4], [0.0; 4]);
        // SAFETY: NEON is present on ARM64. All buffers contain four f32 entries.
        unsafe { product_f32(z, &bre, &bim, &mut re, &mut im) };
        for (j, (x, y)) in re.iter().zip(im.iter()).enumerate() {
            put(
                &mut m,
                2 * (k / 2) + j / 2,
                2 * (k % 2) + j % 2,
                Complex::new(*x, *y),
            );
        }
    }
    Some(m)
}

/// Four scalar complex products with separate rounding for each operation.
#[target_feature(enable = "neon")]
unsafe fn product_f32(
    a: &Complex<f32>,
    bre: &[f32; 4],
    bim: &[f32; 4],
    re: &mut [f32; 4],
    im: &mut [f32; 4],
) {
    // SAFETY: `bre` has four f32 entries, and no alignment is required.
    let br = unsafe { vld1q_f32(bre.as_ptr()) };
    // SAFETY: `bim` has four f32 entries, and no alignment is required.
    let bi = unsafe { vld1q_f32(bim.as_ptr()) };
    let (ar, ai) = (vdupq_n_f32(a.re), vdupq_n_f32(a.im));
    let r = vsubq_f32(vmulq_f32(ar, br), vmulq_f32(ai, bi));
    let i = vaddq_f32(vmulq_f32(ar, bi), vmulq_f32(ai, br));
    // SAFETY: `re` has four f32 entries, and no alignment is required.
    unsafe { vst1q_f32(re.as_mut_ptr(), r) };
    // SAFETY: `im` has four f32 entries, and no alignment is required.
    unsafe { vst1q_f32(im.as_mut_ptr(), i) };
}
