# Compute Euler angles of a single-qubit gate

Compute ZYZ, ZXZ or U3 Euler angles and global phase in radians from a one-qubit unitary matrix. Use `zyz_angles`, `zxz_angles` or `u3_angles` with a row-major `Mat2`.

## Extract angles and print the result

```rust
use ricemath_unitary::{u3, u3_angles, zxz_angles, zyz_angles};

let u = u3(0.5_f64, 0.25, -0.125).unwrap(); // radians
let zyz = zyz_angles(&u).unwrap();
let zxz = zxz_angles(&u).unwrap();
let angles = u3_angles(&u).unwrap();
println!("ZYZ (rad): {zyz:?}; ZXZ (rad): {zxz:?}");
println!("U3 (rad): {angles:?}");
assert!((angles.theta - 0.5).abs() <= 32.0 * f64::EPSILON);
```

ZYZ rebuilds `u = exp(i phase) Rz(phi) Ry(theta) Rz(lambda)`; ZXZ replaces `Ry` with `Rx`. U3 rebuilds `u = exp(i phase) U3(theta, phi, lambda)`. Keep the returned phase.

## Inputs

| Name | Unit | Valid range | Outside it |
|---|---|---|---|
| `u` | dimensionless | finite 2 × 2 matrix; each real and imaginary part of `u†u - I` has magnitude ≤ `2^-10` | `InvalidInput`, name `u` |

Outputs: `theta` in `[0, pi]`; `phi`, `lambda`, `phase` in `(-pi, pi]`, all radians.

## Errors

`Error::InvalidInput { name, reason }` identifies a nonfinite entry or failed unitarity check. Handle the returned `Result` in application code; the example unwraps a constructed gate.

## Accuracy

The [validation report](../validation-report.json) has 22 rows per function per type, including 2 error rows, with bound `32 eps scale` for `f32` and `f64`. Here `eps` is the type's machine epsilon and `scale = max(1, max |oracle output|, max |input|)`. This is a fixture bound.
See the [ZYZ/U3 spec](../../spec/euler_zyz.yaml) and [ZXZ spec](../../spec/euler_zxz.yaml).

## Pitfalls

Use radians, not degrees. These functions use the supplied entries without polishing.
At exactly `u10 = 0`, ZYZ chooses `phi = lambda`; at exactly `u11 = 0`, it chooses `lambda = -phi`.
Angles can jump at the branch cut; compare rebuilt gates when testing equivalent answers.
Near zero or pi, angle extraction uses `atan2`; `f32` still has less precision than `f64`.

## Related

[Build rotations and U3](build-quantum-gate-matrices.md) with `rx`, `ry`, `rz`, `u3`;
[compare the rebuilt gate](average-gate-fidelity-and-unitary-distance.md) with `phase_invariant_distance`.
