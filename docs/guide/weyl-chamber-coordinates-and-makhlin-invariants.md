# Compute Weyl chamber coordinates and Makhlin invariants

Compute the local equivalence class of a two-qubit gate with Weyl chamber coordinates in radians
or Makhlin invariants `[re G1, im G1, G2]`, which are dimensionless.

## Compare invariants from a gate and its coordinates

```rust
use ricemath_unitary::{
    canonical_gate, makhlin_from_weyl, makhlin_invariants, weyl_coordinates,
};

let u = canonical_gate(0.5_f64, 0.25, -0.125).unwrap(); // radians
let c = weyl_coordinates(&u).unwrap();
let g = makhlin_invariants(&u).unwrap();
let from_c = makhlin_from_weyl(c).unwrap();
println!("Weyl coordinates (rad): {c:?}; Makhlin invariants: {g:?}");
for (a, b) in g.into_iter().zip(from_c) {
    assert!((a - b).abs() <= 32.0 * f64::EPSILON);
}
```

Local one-qubit gates do not change these quantities. The convention uses
`Can(c) = exp(i (c0 XX + c1 YY + c2 ZZ))`, with `pi/4 >= c0 >= c1 >= |c2|`.
For example, CNOT has coordinates `(pi/4, 0, 0)` and invariants `(0, 0, 1)`.

## Inputs

| Name | Unit | Valid range | Outside it |
|---|---|---|---|
| `u` | dimensionless | finite row-major 4 × 4; each real and imaginary part of `u†u - I` has magnitude ≤ `2^-10` | `InvalidInput`, name `u` |
| `c` for `makhlin_from_weyl` | rad | three finite coordinates; chamber membership is not required | `InvalidInput`, name `c` |

## Errors

Handle `Error::InvalidInput { name, reason }` by checking the named matrix or coordinates.
`weyl_coordinates` can return `Error::NoValue` if an iteration fails; report or propagate it.
The example unwraps a constructed gate. Use the returned `Result` for external data.

## Accuracy

The [validation report](../validation-report.json) gives `32 eps scale` bounds in both types:
21 rows each for `weyl_coordinates` and `makhlin_invariants`, 9 for `makhlin_from_weyl`,
including error rows. `eps` is machine epsilon; `scale = max(1, max |oracle output|, max |input|)`.
See the [Weyl spec](../../spec/weyl.yaml) and [Makhlin spec](../../spec/invariants.yaml).

## Pitfalls

Coordinates describe the unitary polar factor; matrix invariants use the entries without polishing.
Rounded input can therefore make the two routes differ. Compare with tolerances, not exact equality.
At the chamber face, `c0` may exceed `pi/4` by at most `2^12 eps`; `c2` has a sign snap.
The tolerance grows with `f32` epsilon. Invariants are dimensionless, not angles in degrees.
The specs cite Zhang et al. and Makhlin with `read: none`; no source text was read.

## Related

[Get all KAK factors](kak-decomposition-of-a-two-qubit-gate.md) with `kak_decompose`;
[build `canonical_gate`](build-quantum-gate-matrices.md). `weyl_chamber` reduces magic-basis phases;
it does not accept a gate matrix.
