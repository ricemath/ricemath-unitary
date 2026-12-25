# Methods: complex

The type `Complex<T>` holds `re` and `im` of the float type `T`. Each function below is a definition
or a simple helper of this repository. No function of this file checks its input and none returns an
error: a non-finite part gives a non-finite result by the rules of the float type.

## Complex new
Builds `z = re + i im` from the two parts. One step: store the parts. Valid for every pair of floats.

## Complex real
Builds `z = re + i 0`. One step: store `re` and the zero of `T`.

## Complex zero
The additive identity `0 + i 0`.

## Complex one
The multiplicative identity `1 + i 0`.

## Complex conj
Definition: `conj(re + i im) = re - i im`. One step: negate `im`. The result is exact.

## Complex norm_sqr
Definition: `|z|^2 = re^2 + im^2`. The code computes `re*re + im*im` (two products and one sum, in
this order). The result can overflow for parts above about `sqrt(max)`; use `abs` then.

## Complex abs
Definition: `|z| = sqrt(re^2 + im^2)`. The code calls `hypot(re, im)` of the `Float` trait, which
scales internally so that the intermediate square does not overflow or underflow.

## Complex scale
Definition: `s z = (s re) + i (s im)` for a real `s`. Two products.

## Complex is_finite
True when `re` and `im` are both finite (neither infinite nor NaN). Two tests, joined by `and`.

## Complex arg
Definition: the argument of `z` in `[-pi, pi]`, `atan2(im, re)`. The code calls `atan2(im + 0, re + 0)`.
Adding `+0` turns a negative zero into a positive zero (`-0 + 0 = +0`), so the sign of a zero part
does not change the result: `arg(0) = 0` and `arg(-1) = pi`. This zero rule is a convention of this
repository (the oracle has no signed zeros).

## Complex cis
Definition (Euler's formula): `e^(i t) = cos t + i sin t`, `t` in radians. The code builds
`(cos t, sin t)` with the `cos` and `sin` of the `Float` trait (libm).

## Complex mul_i
Definition: `i (re + i im) = -im + i re`. The code swaps the parts and negates the new real part. No
rounding: the result is exact.
