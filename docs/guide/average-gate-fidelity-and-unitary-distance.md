# Compute average gate fidelity and unitary distance

Compute process (entanglement) fidelity, average gate fidelity, average gate infidelity, Frobenius distance or distance up to global phase between unitary operators. All are dimensionless.

## Compare a target gate with an implemented gate

```rust
use ricemath_unitary::{
    average_gate_fidelity, average_gate_infidelity, frobenius_distance,
    phase_invariant_distance, process_fidelity, ry,
};

let target = ry(0.5_f64).unwrap(); // radians
let actual = ry(0.25_f64).unwrap();
let u = target.as_flattened(); // row-major slice
let v = actual.as_flattened();
let process = process_fidelity(2, u, v).unwrap();
let average = average_gate_fidelity(2, u, v).unwrap();
let infidelity = average_gate_infidelity(2, u, v).unwrap();
let distance = frobenius_distance(2, u, v).unwrap();
let phase_free = phase_invariant_distance(2, u, v).unwrap();
println!("process: {process}; average: {average}; infidelity: {infidelity}");
println!("Frobenius: {distance}; phase invariant: {phase_free}");
assert!((average + infidelity - 1.0).abs() <= 32.0 * f64::EPSILON);
```

With `t = Tr(U†V)`, process fidelity is `|t|²/d²`, and average fidelity is `(d F_pro + 1)/(d + 1)`, the Nielsen formula cited in the [fidelity spec](../../spec/fidelity.yaml). Frobenius distance is `||U - V||_F`; phase-invariant distance minimizes it over global phase.

## Inputs

| Name | Unit | Valid range | Outside it |
|---|---|---|---|
| `d` | dimensionless | integer `1..=MAX_DIM`, `MAX_DIM = 16` | `InvalidInput`, name `d` |
| `u`, `v` | dimensionless | row-major slices, each `d*d` finite entries; each real and imaginary part of `U†U - I` and `V†V - I` has magnitude ≤ `2^-10` | `InvalidInput`, name `u` or `v` |

## Errors

Checks run in order `d`, `u`, `v`. Handle `Error::InvalidInput { name, reason }` by correcting the named dimension, slice length or matrix. These functions use the supplied entries without polishing.

## Accuracy

The [validation report](../validation-report.json) has 17 rows per function per type, including 4 error rows. Bounds are `32 eps scale` except infidelity: `512 eps scale` in `f32` and
`268435456 eps scale` in `f64`. Normally `scale = max(1, max |oracle output|, max |input|)`;
for infidelity it is `max(max |oracle output|, eps)`. `eps` is machine epsilon. These are fixture
bounds, not uniform relative accuracy guarantees. See also the [distance spec](../../spec/distance.yaml).

## Pitfalls

Use `average_gate_infidelity` near equal gates instead of subtracting fidelity from 1.
`phase_invariant_distance` sums aligned residuals to avoid cancellation near equal gates.
Frobenius distance retains global phase; fidelities and phase-invariant distance ignore it for unitary gates.
`f32` cannot preserve differences already lost when rounding the input matrices.
These functions compare unitary operators, not general noisy quantum channels.

## Related

[Build target gates](build-quantum-gate-matrices.md) with `rx`, `ry`, `rz` or `u3`;
[extract Euler angles](euler-angles-of-a-single-qubit-gate.md). Use `trace_overlap` for `Tr(U†V)`
and `unitarity_defect` to inspect the input defect.
