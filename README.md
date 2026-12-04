# ricemath-unitary: quantum gate decomposition and gate fidelity in Rust

Compute Euler angles (ZYZ, ZXZ, U3) of a qubit gate, the KAK (Cartan) decomposition, Weyl chamber
coordinates and Makhlin invariants of a two-qubit gate, and average gate fidelity, for engineers and
scientists who work with quantum computing control and compilation.

The crate is `no_std`, allocates nothing, has no unsafe code and works with `f32` and `f64`. All
transcendental math goes through `libm`, so results are the same bits on every platform.

## What you can compute

[Guide index: Which function do I need?](docs/guide/index.md)

- [Euler angles of a single-qubit gate](docs/guide/euler-angles-of-a-single-qubit-gate.md): ZYZ, ZXZ and `U3` angles with the global phase.
- [Build quantum gate matrices](docs/guide/build-quantum-gate-matrices.md): `Rx`, `Ry`, `Rz`, `U3`, the canonical gate and the Kronecker (tensor) product.
- [KAK decomposition of a two-qubit gate](docs/guide/kak-decomposition-of-a-two-qubit-gate.md): Cartan decomposition into local gates and a canonical gate.
- [Weyl chamber coordinates and Makhlin invariants](docs/guide/weyl-chamber-coordinates-and-makhlin-invariants.md): local equivalence class of a two-qubit gate.
- [Average gate fidelity and unitary distance](docs/guide/average-gate-fidelity-and-unitary-distance.md): process fidelity, infidelity, Frobenius and phase-invariant distance.

## Install the crate and compute ZYZ Euler angles

The crate is not yet on crates.io (`publish = false`). Use a local copy as a path dependency:

```toml
[dependencies]
ricemath-unitary = { version = "0.1.0", path = "../ricemath-unitary" }
```

Quick start: the ZYZ Euler angles of a one-qubit gate. Angles are in radians.

```rust
use ricemath_unitary::{ry, zyz_angles};

// Any 2 x 2 unitary matrix; here the rotation Ry(0.3).
let u = ry(0.3_f64).unwrap();
let e = zyz_angles(&u).unwrap();
// u = e^(i phase) Rz(phi) Ry(theta) Rz(lambda)
println!("theta {} phi {}", e.theta, e.phi);
println!("lambda {} phase {}", e.lambda, e.phase);
assert!((e.theta - 0.3).abs() < 1e-14);
```

## Function index

All public functions at the crate root. Matrices are row-major arrays of `Complex<T>`: `Mat2` is a
one-qubit operator, `Mat4` a two-qubit operator (basis index `2 q0 + q1`). Angles, phases and Weyl
coordinates are in radians; fidelities, distances, invariants and matrix entries are dimensionless.
`d` is a dimension from 1 to `MAX_DIM = 16`, and `u`, `v` are then slices of `d * d` entries. Each
function returns `Result<_, Error>`.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `rx` | `Mat2`, dimensionless | `theta` (rad) | rotation about X |
| `ry` | `Mat2`, dimensionless | `theta` (rad) | rotation about Y |
| `rz` | `Mat2`, dimensionless | `theta` (rad) | rotation about Z |
| `u3` | `Mat2`, dimensionless | `theta`, `phi`, `lambda` (rad) | the `U3` gate |
| `canonical_gate` | `Mat4`, dimensionless | `a`, `b`, `c` (rad) | `exp(i (a XX + b YY + c ZZ))` |
| `kron` | `Mat4`, dimensionless | two `Mat2`, dimensionless | Kronecker (tensor) product |
| `zyz_angles` | `EulerAngles`: angles and phase (rad) | unitary `Mat2` | ZYZ Euler decomposition |
| `zxz_angles` | `EulerAngles`: angles and phase (rad) | unitary `Mat2` | ZXZ Euler decomposition |
| `u3_angles` | `EulerAngles`: angles and phase (rad) | unitary `Mat2` | parameters of `U3` |
| `kak_decompose` | `KakDecomposition`: phase and `c` (rad), four `Mat2` | unitary `Mat4` | KAK (Cartan) decomposition |
| `weyl_coordinates` | `[T; 3]` (rad) | unitary `Mat4` | `pi/4 >= c0 >= c1 >= \|c2\|` |
| `weyl_chamber` | `ChamberReduction`: coordinates (rad) and steps | four magic-basis phases (rad) | reduction to the Weyl chamber |
| `makhlin_invariants` | `[T; 3]`, dimensionless | unitary `Mat4` | Makhlin local invariants |
| `makhlin_from_weyl` | `[T; 3]`, dimensionless | `c`: three Weyl coordinates (rad) | invariants from coordinates |
| `kron_factor` | `LocalFactors`: phase (rad), two `Mat2` | unitary `Mat4` that is a product | factors of a tensor product |
| `special_unitary` | `(Mat4, T)`: matrix and phase (rad) | unitary `Mat4` | determinant-1 part |
| `magic_basis` | `Mat4`, dimensionless | `Mat4` | `Q^dagger u Q` |
| `from_magic_basis` | `Mat4`, dimensionless | `Mat4` | `Q y Q^dagger` |
| `symmetric_unitary_eigen` | `SymmetricEigen`: phases (rad), real matrix | symmetric unitary `Mat4` | joint Jacobi method |
| `process_fidelity` | `T`, dimensionless | `d`, unitary `u`, `v` | process (entanglement) fidelity |
| `average_gate_fidelity` | `T`, dimensionless | `d`, unitary `u`, `v` | average gate fidelity |
| `average_gate_infidelity` | `T`, dimensionless | `d`, unitary `u`, `v` | 1 minus the fidelity, stable form |
| `frobenius_distance` | `T`, dimensionless | `d`, unitary `u`, `v` | Frobenius norm of `U - V` |
| `phase_invariant_distance` | `T`, dimensionless | `d`, unitary `u`, `v` | distance up to a global phase |
| `trace_overlap` | `Complex<T>`, dimensionless | `d`, unitary `u`, `v` | `Tr(U^dagger V)` |
| `unitarity_defect` | `T`, dimensionless | `d`, `u` (any finite entries) | largest part of `U^dagger U - I` |

The module `ricemath_unitary::euler_zxz` also has `xyx_angles`, `xzx_angles` and `yzy_angles` (XYX,
XZX and YZY Euler angles in radians of a unitary `Mat2`). The crate root does not re-export them.

## Handle errors and input rules

Every function returns `ricemath_unitary::Error` when it has no value:

- `Error::InvalidInput { name, reason }`: a NaN or infinite angle or entry, a matrix that is not
  unitary, a matrix that is not symmetric (`symmetric_unitary_eigen`), `d` outside 1 to 16, a slice
  of the wrong length, or phases that do not belong to a determinant-1 matrix (`weyl_chamber`).
  `name` is the name of the first argument that fails.
- `Error::NoValue { reason }`: `kron_factor` for a gate that is not a product of one-qubit gates;
  `kak_decompose`, `weyl_coordinates`, `special_unitary`, `symmetric_unitary_eigen` and `kron_factor`
  when an iteration does not converge.

A matrix counts as unitary when every entry of `U^dagger U - I` has real and imaginary parts of at
most `2^-10`.

```rust
use ricemath_unitary::{Error, canonical_gate, kron_factor, rx};

let bad = rx(f64::NAN);
assert!(matches!(
    bad,
    Err(Error::InvalidInput { name: "theta", .. })
));
let entangling = canonical_gate(0.5_f64, 0.25, 0.125).unwrap();
assert!(matches!(
    kron_factor(&entangling),
    Err(Error::NoValue { .. })
));
```

## Use f32 or f64

The functions are generic over the sealed trait `Float`, implemented for `f32` and `f64` only. The
type of the inputs selects the precision.

```rust
use ricemath_unitary::{canonical_gate, weyl_coordinates};

let u = canonical_gate(0.5_f32, 0.25, 0.125).unwrap();
let c = weyl_coordinates(&u).unwrap();
assert!((c[0] - 0.5).abs() < 1e-5 && (c[1] - 0.25).abs() < 1e-5);
assert!((c[2] - 0.125).abs() < 1e-5);
```

## Use without std (no_std, embedded)

Turn off the default feature `std`. The crate then builds as `no_std`. The only dependency is `libm`.

```toml
[dependencies]
ricemath-unitary = { version = "0.1.0", path = "../ricemath-unitary", default-features = false }
```

## Accuracy and validation

`docs/validation-report.json` covers the 26 root functions, in `f32` and in `f64`: 369 fixture rows
per type, of which 70 must give an error and 137 also have a numpy or scipy value (route X, 12
functions). Route O is mpmath at 60 digits, cross-checked by an independent calculation (route S);
route P tests properties. The largest bound per function is 32 `eps * scale`, except
`special_unitary` in `f64` (64) and `average_gate_infidelity` (512 in `f32`, 268435456 in `f64`).
The XYX, XZX and YZY functions are tested in `tests/euler_other.rs` and are not in the report.

## C library

The C library `capi/` exposes every function in f64 and f32 with the bits of the Rust result,
also without `std` for microcontrollers. It uses `unsafe` only at the C boundary; the Rust
crate has no unsafe code. It is not published; see [docs/c-api.md](docs/c-api.md).

A pure Go port of every function is in `go/` (package `unitary`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## JavaScript and WebAssembly

The WebAssembly module `wasm/` exposes the C library functions in f64 and f32 through the
JavaScript wrapper `wasm/js/`, with TypeScript declarations. The wrapper is private and not
published; see [docs/wasm.md](docs/wasm.md) for build steps and a runnable Node example.

## Python

The package `ricemath_unitary` in `python/` binds the C library with ctypes (standard
library only), with every function in f64 and f32, replayed bit for bit against the
fixtures. It is not published; see [docs/python.md](docs/python.md).

<<<<<<< HEAD
- [Excel add-in](docs/excel.md)
=======
- MATLAB and Octave functions `ricemath.unitary` call the C library through one MEX file; see [docs/matlab.md](docs/matlab.md).
>>>>>>> origin/dev-001
- [Excel XLL](docs/excel-xll.md)

## Citations and licence

The specs in `spec/` cite these sources. All are recorded as `read: none` (the text was not read):

- Nielsen, M. A. and Chuang, I. L., Quantum Computation and Quantum Information (book).
- Nielsen, M. A., A simple formula for the average gate fidelity of a quantum dynamical operation (2002).
- Tucci, R. R., An introduction to Cartan's KAK decomposition for QC programmers (2005).
- Vatan, F. and Williams, C., Optimal quantum circuits for general two-qubit gates (2004).
- Zhang, J., Vala, J., Sastry, S. and Whaley, K. B., Geometric theory of nonlocal two-qubit operations (2003).
- Makhlin, Y., Nonlocal properties of two-qubit gates and mixed states, and the optimization of quantum computations (2002).
- Higham, N. J., Functions of Matrices (book; the Newton-Schulz polar iteration).
- Cardoso, J.-F. and Souloumiac, A., Jacobi angles for simultaneous diagonalization (1996).
- mpmath 1.4.1 (BSD-3-Clause), the oracle package; also recorded as `read: none`.

Licence: `MIT OR Apache-2.0`. See `NOTICE` for the third-party material used to design and check the
crate.
