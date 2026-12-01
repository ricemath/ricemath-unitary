# Compute the KAK decomposition of a two-qubit gate

Compute a KAK (Cartan) decomposition of a two-qubit unitary into four local SU(2) gates,
a canonical gate and a global phase. Coordinates and phase are in radians.

## Extract local gates and canonical coordinates

```rust
use ricemath_unitary::{canonical_gate, kak_decompose};

let u = canonical_gate(0.5_f64, 0.25, -0.125).unwrap(); // radians
let k = kak_decompose(&u).unwrap();
println!("coordinates (rad): {:?}; phase (rad): {}", k.c, k.phase);
println!("left local gates: {:?}, {:?}", k.a0, k.a1);
println!("right local gates: {:?}, {:?}", k.b0, k.b1);
for (got, want) in k.c.into_iter().zip([0.5, 0.25, -0.125]) {
    assert!((got - want).abs() <= 32.0 * f64::EPSILON);
}
```

The result satisfies `u = exp(i phase) kron(a0, a1) Can(c0, c1, c2) kron(b0, b1)`
for exactly unitary inputs. Each local gate has determinant 1. Matrix products act right to left.
This uses the magic-basis method recorded with Tucci, Vatan and Williams, and Zhang et al.
in the [KAK spec](../../spec/kak.yaml); those source texts are marked `read: none`.

## Inputs

| Name | Unit | Valid range | Outside it |
|---|---|---|---|
| `u` | dimensionless | finite row-major 4 × 4; each real and imaginary part of `u†u - I` has magnitude ≤ `2^-10` | `InvalidInput`, name `u` |

The basis index is `2 q0 + q1`. Output `phase` is in `(-pi, pi]`;
`pi/4 >= c0 >= c1 >= |c2|`, with the chamber face tolerance described below.

## Errors

Handle `Error::InvalidInput { name, reason }` by checking the matrix entries and unitarity.
`Error::NoValue { reason }` means polishing or a later decomposition step failed; propagate
or report that failure instead of using partial factors. The example unwraps a constructed gate.

## Accuracy

The [validation report](../validation-report.json) compares coordinates `c`: 21 rows per type,
including 2 error rows; bound `32 eps scale` in both types. `eps` is machine epsilon and
`scale = max(1, max |oracle output|, max |input|)`. This bound does not compare local factors.
The [KAK property tests](../../tests/kak.rs) rebuild `u` within `256 eps + 2 defect(u)`.

## Pitfalls

Rounded input is decomposed through its unitary polar factor. Local factors need not be unique.
On the chamber face, `c0` can exceed `pi/4` by at most `2^12 eps`; the sign of `c2` is snapped.
This tolerance is larger in `f32`. Do not infer a factor error from different valid local gates.
KAK returns factors, not a synthesized circuit or a minimal CNOT count.

## Related

[Build `canonical_gate` and `kron`](build-quantum-gate-matrices.md);
[compute only Weyl coordinates or Makhlin invariants](weyl-chamber-coordinates-and-makhlin-invariants.md)
with `weyl_coordinates`, `makhlin_invariants`, or factor a product gate with `kron_factor`.
