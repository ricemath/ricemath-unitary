//! SIMD kernels of the batch functions, behind the feature `simd`.
//!
//! The scalar function is the definition. Each kernel does the operations of the scalar code in
//! the same order, with no fused multiply-add, so a lane has the bits of the scalar function.
//! A kernel gives `None` when it does not apply; the caller then runs the scalar function.

use core::sync::atomic::{AtomicBool, Ordering};

use crate::types::{Mat2, Mat4};

#[cfg(target_arch = "aarch64")]
mod aarch64;
#[cfg(target_arch = "x86_64")]
mod x86_64;

static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

/// Forces the scalar kernel (`true`) or lets the processor check choose (`false`).
pub(crate) fn force_scalar(on: bool) {
    FORCE_SCALAR.store(on, Ordering::Relaxed);
}

/// True when the AVX2 kernels run: the processor has AVX2 and the scalar kernel is not forced.
pub(crate) fn avx2() -> bool {
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    {
        !FORCE_SCALAR.load(Ordering::Relaxed) && std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(all(target_arch = "x86_64", feature = "std")))]
    {
        false
    }
}

/// True when ARM64 NEON kernels are enabled and the scalar kernel is not forced.
pub(crate) fn neon() -> bool {
    cfg!(target_arch = "aarch64") && !FORCE_SCALAR.load(Ordering::Relaxed)
}

/// The SIMD `kron` of one lane in f64, or `None` for the scalar function.
pub(crate) fn kron_f64(a: &Mat2<f64>, b: &Mat2<f64>) -> Option<Mat4<f64>> {
    #[cfg(target_arch = "x86_64")]
    if avx2() {
        return x86_64::kron_f64(a, b);
    }
    #[cfg(target_arch = "aarch64")]
    if neon() {
        return aarch64::kron_f64(a, b);
    }
    let _ = (a, b);
    None
}

/// The SIMD `kron` of one lane in f32, or `None` for the scalar function.
pub(crate) fn kron_f32(a: &Mat2<f32>, b: &Mat2<f32>) -> Option<Mat4<f32>> {
    #[cfg(target_arch = "x86_64")]
    if avx2() {
        return x86_64::kron_f32(a, b);
    }
    #[cfg(target_arch = "aarch64")]
    if neon() {
        return aarch64::kron_f32(a, b);
    }
    let _ = (a, b);
    None
}
