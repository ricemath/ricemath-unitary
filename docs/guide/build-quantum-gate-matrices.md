# Build quantum gate matrices

Build quantum rotation matrices Rx, Ry, Rz, a U3 gate, a canonical two-qubit gate or a
Kronecker (tensor) product from angles in radians. Matrix entries are dimensionless.

## Construct rotations and tensor products

```rust
use ricemath_unitary::{canonical_gate, kron, rx, ry, rz, u3};

let x = rx(0.5_f64).unwrap(); // radians
let y = ry(0.25_f64).unwrap();
let z = rz(-0.125_f64).unwrap();
let single = u3(0.5_f64, 0.25, -0.125).unwrap();
let pair = kron(&x, &y).unwrap();
let can = canonical_gate(0.5_f64, 0.25, -0.125).unwrap();
println!("Rx: {x:?}; Ry: {y:?}; Rz: {z:?}; U3: {single:?}");
println!("tensor product: {pair:?}; canonical gate: {can:?}");
assert!(rx(f64::NAN).is_err());
```

`Rk(t) = exp(-i t P/2)` for the Pauli axis `P`.
`U3(t, p, l) = exp(i (p+l)/2) Rz(p) Ry(t) Rz(l)`.
`canonical_gate(a, b, c) = exp(i (a XX + b YY + c ZZ))`.

## Inputs

| Name | Unit | Valid range | Outside it |
|---|---|---|---|
| rotation `theta`; U3 `theta`, `phi`, `lambda`; canonical `a`, `b`, `c` | rad | finite, no chamber restriction | `InvalidInput` with argument name |
| `kron` matrices `a`, `b` | dimensionless | finite 2 × 2 entries; need not be unitary | `InvalidInput`, name `a` or `b` |

Outputs are row-major `Mat2` or `Mat4`. For `kron(a, b)`, the first qubit is most significant:
basis index `2 q0 + q1`. Finite inputs alone do not guarantee a finite product if arithmetic overflows.

## Errors

Handle `Error::InvalidInput { name, reason }` by checking the named angle or matrix.
These constructors reject NaN and infinity. The example unwraps ordinary finite inputs.

## Accuracy

The [validation report](../validation-report.json) gives fixture bounds of `32 eps scale` for
all six functions in both types. Row counts per type: 10 each for `rx`, `ry`, `rz`, 9 each for
`u3`, `canonical_gate`, and 7 for `kron`, including error rows. `eps` is machine epsilon;
`scale = max(1, max |oracle output|, max |input|)`. See the [gate spec](../../spec/gates.yaml).

## Pitfalls

Do not mix degrees and radians. Canonical coordinates have a positive exponential sign;
rotations have a negative sign and a half angle. U3 includes an extra global phase.
`f32` rounds inputs before computation; using `f64` later cannot recover those bits.
A tensor product of arbitrary finite matrices need not pass a downstream unitarity check.

## Related

[Extract Euler angles](euler-angles-of-a-single-qubit-gate.md) with `zyz_angles` or `u3_angles`;
[decompose a two-qubit gate](kak-decomposition-of-a-two-qubit-gate.md) with `kak_decompose`.
