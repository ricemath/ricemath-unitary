# Methods: batch

The batch functions give, for lane `k`, the same bits or the same error as the scalar function on the
inputs of lane `k`. The scalar function is the definition.

## Batch kernel
`batch_kernel()` returns the name of the kernel that the batch functions use now: `"scalar"`, `"avx2"`
or `"neon"`. It reads the choice made by the processor check of the kernel module (and, with the
feature `simd`, the override of `force_scalar_kernel`). It does not change a result bit.

## Batch force scalar kernel
`force_scalar_kernel(on)` (feature `simd`) sets a flag in the `simd` module. With `true` the scalar
kernel runs; with `false` the processor check chooses again. It is a test hook: the bits of a result
do not depend on it.

## Batch frobenius distance
Same method as `frobenius_distance` (see `docs/methods/distance.md`). The call checks `d` first. If `d`
is not valid, every output lane gets that error and the call returns `Ok`. Else `u` and `v` must have
`out.len() * d * d` entries each (error `BatchError` otherwise). The lanes run in chunks of at most 64
lanes through the kernel; each lane calls the scalar function.

## Batch kron
Same method as `kron` (see `docs/methods/gates.md`). `a` and `b` must have `out.len()` entries each
(error `BatchError` otherwise). Chunks of at most 64 lanes; a lane uses the SIMD product when the
float type has one, else the scalar `kron`. An empty lane gives `Error::NoValue`.
