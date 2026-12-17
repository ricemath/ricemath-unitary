//! The scalar lane kernel: the part of a batch function that SIMD kernels will replace.
//!
//! A kernel runs one chunk of at most [`LANES`] lanes. Each lane calls the scalar function, so
//! its bits and its error are those of the scalar function.

/// The most lanes in one chunk.
pub(crate) const LANES: usize = 64;

/// The name of the kernel in use.
pub(crate) fn name() -> &'static str {
    #[cfg(feature = "simd")]
    if crate::simd::avx2() {
        return "avx2";
    }
    #[cfg(feature = "simd")]
    if crate::simd::neon() {
        return "neon";
    }
    "scalar"
}

/// Runs `f` on each lane of one chunk. A lane is `width` items of `a` and `width` items of `b`.
pub(crate) fn run_chunk<A, O>(
    width: usize,
    a: &[A],
    b: &[A],
    out: &mut [O],
    f: &impl Fn(&[A], &[A]) -> O,
) {
    for ((x, y), o) in a
        .chunks(width)
        .zip(b.chunks(width))
        .zip(out.iter_mut().take(LANES))
    {
        *o = f(x, y);
    }
}
