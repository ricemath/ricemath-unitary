# ricemath-unitary

Unitary gate math in Rust for `f32` and `f64`: one-qubit Euler decompositions (ZYZ, ZXZ, U3) with
stable angle extraction; two-qubit Weyl chamber coordinates, Makhlin local invariants and the KAK
decomposition; the process fidelity, the average gate fidelity and infidelity; the Frobenius distance
and the distance up to a global phase. Gates (`Rx`, `Ry`, `Rz`, `U3`, the canonical gate) and the
Kronecker product are in the crate. `no_std`, no allocation, no unsafe code, complex numbers inside
the crate, results bit-identical on every platform (all math through `libm`).

## Status: 0.1.0, not yet published

All 26 functions of release 0.1 are written (`PLAN.md`). Nothing is on crates.io; the crate has
`publish = false` until the owner publishes (`docs/release-checklist-0.1.md`).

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

The values come from `docs/validation-report.json` (written by `examples/validation_report.rs`; the gate
checks that it is current). The stated range is the `range_note` of the spec in `spec/`. In the last two
columns, `e / k` means: the largest error against the 60-digit oracle over the fixture rows of the
function is `e`, and the bound is `k`, both in units of `eps * scale` (`eps = 2^-52` for f64, `2^-23` for
f32; the scale rule is C9 of `PLAN.md`). `k` is the largest bound of any row of the function; each row is
tested against its own bound. For `kak_decompose` the measured values are the coordinates `c`, and for
`kron_factor` the magnitudes of four factor entries; the rebuilds of `u` are tested as properties.

| Function | What it gives | Stated range | f64 error / bound | f32 error / bound |
|---|---|---|---|---|
| `average_gate_fidelity` | average gate fidelity | `d` in 1..=16; `u`, `v` of `d*d` finite entries inside the unitarity rule | 1.000 / 32 | 1.408 / 32 |
| `average_gate_infidelity` | 1 - average gate fidelity, stable form | `d` in 1..=16; `u`, `v` of `d*d` finite entries inside the unitarity rule | 25290843.838 / 268435456 | 59.856 / 512 |
| `canonical_gate` | `exp(i (a XX + b YY + c ZZ))` | each angle finite | 0.500 / 32 | 0.386 / 32 |
| `frobenius_distance` | Frobenius norm of `U - V` | `d` in 1..=16; `u`, `v` of `d*d` finite entries inside the unitarity rule | 0.826 / 32 | 0.364 / 32 |
| `from_magic_basis` | `Q y Q^dagger` | finite entries | 0.000 / 32 | 0.342 / 32 |
| `kak_decompose` | KAK factors, coordinates and phase | `u` finite, inside the unitarity rule; `NoValue` when an iteration does not converge | 1.000 / 32 | 1.008 / 32 |
| `kron` | Kronecker product of two one-qubit operators | finite entries | 0.000 / 32 | 0.403 / 32 |
| `kron_factor` | the `SU(2)` factors and phase of a product operator | `u` finite, inside the unitarity rule; `NoValue` when `u` is not a product within `2^-10` | 2.000 / 32 | 1.021 / 32 |
| `magic_basis` | `Q^dagger u Q` | finite entries | 0.000 / 32 | 0.375 / 32 |
| `makhlin_from_weyl` | Makhlin invariants of Weyl coordinates | `c` finite | 1.077 / 32 | 1.350 / 32 |
| `makhlin_invariants` | Makhlin local invariants of a two-qubit operator | `u` finite, inside the unitarity rule | 0.617 / 32 | 2.060 / 32 |
| `phase_invariant_distance` | Frobenius distance up to a global phase | `d` in 1..=16; `u`, `v` of `d*d` finite entries inside the unitarity rule | 0.726 / 32 | 0.797 / 32 |
| `process_fidelity` | process fidelity | `d` in 1..=16; `u`, `v` of `d*d` finite entries inside the unitarity rule | 1.000 / 32 | 1.604 / 32 |
| `rx` | rotation about X | angle finite | 0.000 / 32 | 0.170 / 32 |
| `ry` | rotation about Y | angle finite | 0.000 / 32 | 0.170 / 32 |
| `rz` | rotation about Z | angle finite | 0.000 / 32 | 0.170 / 32 |
| `special_unitary` | special unitary part and its phase | `u` finite, inside the unitarity rule; `NoValue` when the polish does not converge | 5.250 / 64 | 0.552 / 32 |
| `symmetric_unitary_eigen` | real orthogonal eigenvectors and phases | `m` finite, inside the unitarity rule, symmetric within `2^-10`; `NoValue` when the polish or the sweeps do not converge | 1.000 / 32 | 0.831 / 32 |
| `trace_overlap` | `Tr(U^dagger V)` | `d` in 1..=16; `d*d` finite entries inside the unitarity rule | 0.981 / 32 | 1.722 / 32 |
| `u3` | the `U3` gate | each angle finite | 0.043 / 32 | 0.155 / 32 |
| `u3_angles` | `U3` angles and phase | `u` finite, inside the unitarity rule; `theta` in [0, pi]; `phi`, `lambda`, `phase` in (-pi, pi] | 0.958 / 32 | 1.200 / 32 |
| `unitarity_defect` | largest part of `U^dagger U - I` | `d` in 1..=16; `d*d` finite entries | 0.266 / 32 | 0.670 / 32 |
| `weyl_chamber` | Weyl chamber point and the list of steps | phases finite, half sum within `2^-10` of a multiple of pi | 0.318 / 32 | 0.233 / 32 |
| `weyl_coordinates` | Weyl chamber coordinates `pi/4 >= c0 >= c1 >= \|c2\|` | `u` finite, inside the unitarity rule; `NoValue` when an iteration does not converge | 1.000 / 32 | 0.920 / 32 |
| `zxz_angles` | ZXZ Euler angles and phase | `u` finite, inside the unitarity rule; `theta` in [0, pi]; `phi`, `lambda`, `phase` in (-pi, pi] | 0.902 / 32 | 0.724 / 32 |
| `zyz_angles` | ZYZ Euler angles and phase | `u` finite, inside the unitarity rule; `theta` in [0, pi]; `phi`, `lambda`, `phase` in (-pi, pi] | 2.162 / 32 | 1.049 / 32 |

The unitarity rule: every entry of `U^dagger U - I` has real and imaginary parts of at most `2^-10`.

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
