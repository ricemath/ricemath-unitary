# ricemath-unitary

Unitary gate math in Rust for `f32` and `f64`: one-qubit Euler decompositions (ZYZ, ZXZ, U3) with
stable angle extraction; two-qubit Weyl chamber coordinates, Makhlin local invariants and the KAK
decomposition; the process fidelity, the average gate fidelity and infidelity; the Frobenius distance
and the distance up to a global phase. Gates (`Rx`, `Ry`, `Rz`, `U3`, the canonical gate) and the
Kronecker product are in the crate. `no_std`, no allocation, no unsafe code, complex numbers inside
the crate, results bit-identical on every platform (all math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API, the gates, the special unitary part and the magic basis, the
symmetric unitary eigen decomposition, the Weyl chamber reduction, the defect and the trace overlap, the
oracle fixtures of every planned function and the gate. The SkyBuild factory writes the other functions
row by row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

Every function is checked against an mpmath oracle at 60 digits (two independent calculations that must
agree), against numpy and scipy in float64 where they have the function, and by properties. Each
tolerance is measured for the stated method and is tight enough that the naive forms (`theta` by
`acos`, the infidelity as `1 - F`) fail the hard cases.

```rust
use ricemath_unitary::{canonical_gate, rx, trace_overlap};

let x = rx(core::f64::consts::PI).unwrap(); // -i X
let cnot_class = canonical_gate(core::f64::consts::FRAC_PI_4, 0.0, 0.0).unwrap();
let flat = x.concat();
let t = trace_overlap(2, &flat, &flat).unwrap(); // Tr(U^dagger U) = 2
assert!((t.re - 2.0).abs() < 1e-15 && cnot_class[0][0].abs() > 0.7);
```

One-qubit operators are `Mat2` and two-qubit operators `Mat4` (row-major arrays of `Complex<T>`, the
first qubit most significant); the fidelity and distance functions take row-major slices of `d x d`
entries, `d` up to `MAX_DIM = 16`. Angles are in radians. Inputs within `2^-10` of unitary are accepted
and treated as their unitary polar factor.

## Functions

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
