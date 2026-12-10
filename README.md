# ricemath-unitary

This Rust crate calculates decompositions and fidelities of one-qubit and two-qubit quantum gates.
It is for engineers and scientists who work with quantum computing control and compilation.
It calculates Euler angles (ZYZ, ZXZ, U3) and the KAK (Cartan) decomposition.
It also calculates Weyl chamber coordinates, Makhlin invariants and average gate fidelity.

- The crate is `no_std`.
- It does not allocate memory.
- It has no unsafe code.
- It works with `f32` and `f64`.
- All transcendental math goes through `libm`, the only dependency.
- Results are the same bits on every platform.

## Install

Run this command in your project:

```sh
cargo add ricemath-unitary
```

As an alternative, add this line below `[dependencies]` in `Cargo.toml`:

```toml
ricemath-unitary = "0.1"
```

For `no_std`, turn off the default feature `std` with `default-features = false`:

```toml
ricemath-unitary = { version = "0.1", default-features = false }
```

## Example

This example calculates the ZYZ Euler angles of a one-qubit gate. Angles are in radians.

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

## What you can calculate

[Guide index: Which function do I need?](docs/guide/index.md)

- [Euler angles of a single-qubit gate](docs/guide/euler-angles-of-a-single-qubit-gate.md): ZYZ, ZXZ and `U3` angles with the global phase.
- [Build quantum gate matrices](docs/guide/build-quantum-gate-matrices.md): `Rx`, `Ry`, `Rz`, `U3`, the canonical gate and the Kronecker (tensor) product.
- [KAK decomposition of a two-qubit gate](docs/guide/kak-decomposition-of-a-two-qubit-gate.md): Cartan decomposition into local gates and a canonical gate.
- [Weyl chamber coordinates and Makhlin invariants](docs/guide/weyl-chamber-coordinates-and-makhlin-invariants.md): local equivalence class of a two-qubit gate.
- [Average gate fidelity and unitary distance](docs/guide/average-gate-fidelity-and-unitary-distance.md): process fidelity, infidelity, Frobenius and phase-invariant distance.

## Function index

The table shows all public functions at the crate root.
Matrices are row-major arrays of `Complex<T>`.
`Mat2` is a one-qubit operator.
`Mat4` is a two-qubit operator with basis index `2 q0 + q1`.
Angles, phases and Weyl coordinates are in radians.
Fidelities, distances, invariants and matrix entries are dimensionless.
`d` is a dimension from 1 to `MAX_DIM = 16`.
With `d`, the inputs `u` and `v` are slices of `d * d` entries.
Each function returns `Result<_, Error>`.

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

The module `ricemath_unitary::euler_zxz` also has `xyx_angles`, `xzx_angles` and `yzy_angles`.
They calculate XYX, XZX and YZY Euler angles in radians of a unitary `Mat2`.
The crate root does not re-export them.

## Handle errors and input rules

A function returns `ricemath_unitary::Error` when it has no value.

- `Error::InvalidInput { name, reason }` reports a bad input. `name` is the first argument that fails.
  - An angle or entry is NaN or infinite.
  - A matrix is not unitary.
  - A matrix is not symmetric (`symmetric_unitary_eigen`).
  - `d` is outside 1 to 16.
  - A slice has the wrong length.
  - Phases do not belong to a determinant-1 matrix (`weyl_chamber`).
- `Error::NoValue { reason }` reports that there is no result.
  - `kron_factor` returns it for a gate that is not a product of one-qubit gates.
  - `kak_decompose`, `weyl_coordinates` and `special_unitary` return it when an iteration does not converge.
  - `symmetric_unitary_eigen` and `kron_factor` also return it in that case.

A matrix is unitary when each entry of `U^dagger U - I` is small.
Its real and imaginary parts must be at most `2^-10`.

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

The functions are generic over the sealed trait `Float`.
Only `f32` and `f64` implement it.
The type of the inputs selects the precision.

```rust
use ricemath_unitary::{canonical_gate, weyl_coordinates};

let u = canonical_gate(0.5_f32, 0.25, 0.125).unwrap();
let c = weyl_coordinates(&u).unwrap();
assert!((c[0] - 0.5).abs() < 1e-5 && (c[1] - 0.25).abs() < 1e-5);
assert!((c[2] - 0.125).abs() < 1e-5);
```

## Accuracy and validation

`docs/validation-report.json` covers the 26 root functions in `f32` and in `f64`.
It has 369 fixture rows for each type.
Of these rows, 70 must give an error.
Also, 137 rows have a numpy or scipy value (route X, 12 functions).
Route O is mpmath at 60 digits.
An independent calculation (route S) checks route O.
Route P tests properties.
The largest bound for each function is 32 `eps * scale`, with these exceptions:

- `special_unitary` in `f64`: 64.
- `average_gate_infidelity`: 512 in `f32` and 268435456 in `f64`.

The file `tests/euler_other.rs` tests the XYX, XZX and YZY functions. The report does not include them.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python.
Status: complete, not yet published.
See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains the C library for C, in `f64` and `f32`, with the bits of the Rust result.
It also builds without `std` for microcontrollers, and it uses `unsafe` only at the C boundary.
Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding over the C library for WebAssembly and JavaScript.
Status: partial.
Install it from npm:

```sh
npm install @ricemath/unitary
```

See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go, in `float32` and `float64`.
Status: complete, not yet published.
Install it with:

```sh
go get ricemath.com/unitary@latest
```

See https://pkg.go.dev/ricemath.com/unitary and [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl.
Status: complete, not yet published.
See [perl/lib/Math/RiceMath/Unitary.pm](perl/lib/Math/RiceMath/Unitary.pm).

### Excel (Office add-in)

The repository of this crate also contains a binding over the C library for Excel as an Office add-in.
Status: complete, not yet published.
See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for 64-bit Excel for Windows.
Status: complete, not yet published.
See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave.
Status: complete, not yet published.
See [docs/matlab.md](docs/matlab.md).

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
