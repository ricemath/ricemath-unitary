# ricemath-unitary

<!-- bib --> Sources: 46 of 73 public functions have a complete source and method; the others are listed in docs/missing-citations.txt. See [the bibliography](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/bibliography.md) (11 works).

**Languages:** [Rust](https://github.com/ricemath/ricemath-unitary/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-unitary/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-unitary/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-unitary/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-unitary/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-unitary/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-unitary/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-unitary/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-unitary/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-unitary/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-unitary/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-unitary/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-unitary/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#vb)

**Perl install:** run `cpanm Math::RiceMath::Unitary`. See the [Perl guide](https://github.com/ricemath/ricemath-unitary/blob/main/docs/perl.md) for the C library setup.

Quantum computers do their work with small steps called gates.
A gate is a table of numbers, and a computer program must often build, compare or take apart such tables.
This library does that work for gates on one quantum bit (a qubit) and on two qubits.
Engineers who write control software and compilers for quantum computers use it.
Scientists who test quantum hardware use it too.
Here is one example.
You ask a machine for a gate, and the machine does a slightly different gate.
This library tells you how close the real gate is to the gate that you wanted, as a number between 0 and 1.
It also splits a hard two-qubit gate into simple one-qubit gates and one core part.

This Rust crate calculates decompositions and fidelities of one-qubit and two-qubit quantum gates.
It calculates Euler angles (ZYZ, ZXZ, U3) and the KAK (Cartan) decomposition.
It also calculates Weyl chamber coordinates, Makhlin invariants and average gate fidelity.

- The crate is `no_std`.
- It does not allocate memory.
- It has no unsafe code with the default features.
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

The optional feature `simd` uses AVX2 on x86-64 and NEON on ARM64 for the batch functions.
It is off by default. Enable it in `Cargo.toml`:

```toml
ricemath-unitary = { version = "0.1", features = ["simd"] }
```

The batch results have the same bits as the scalar functions.
The feature permits unsafe code only in the SIMD module.
Other processors use the scalar kernel. The `batch_kernel()` function reports the selected kernel.
Speed depends on the function and input size. See the [measured results](https://github.com/ricemath/ricemath-unitary/blob/main/docs/benchmarks.md).

Supported versions and platforms:

- The crate needs Rust 1.85 or newer (edition 2024).
- The crate works on every platform that Rust supports.
- The crate is built for these targets as well: `thumbv7em-none-eabihf`, `wasm32-unknown-unknown` and `x86_64-pc-windows-gnu`.
- The newest release is 0.1.2. It is on crates.io.

Put this line in your code to use a function:

```rust
use ricemath_unitary::zyz_angles;
```

## Quick start

This program calculates the ZYZ Euler angles of a one-qubit gate. Angles are in radians.

```rust
use ricemath_unitary::{ry, zyz_angles};

fn main() {
    // Any 2 x 2 unitary matrix; here the rotation Ry(0.3).
    let u = ry(0.3_f64).unwrap();
    let e = zyz_angles(&u).unwrap();
    // u = e^(i phase) Rz(phi) Ry(theta) Rz(lambda)
    println!("theta {} phi {}", e.theta, e.phi);
    println!("lambda {} phase {}", e.lambda, e.phase);
}
```

```text
theta 0.3 phi 0
lambda 0 phase 0
```

This program shows an error. A function gives an error when an input is not valid.

```rust
use ricemath_unitary::{Error, rx};

fn main() {
    // A NaN angle is not a valid input.
    match rx(f64::NAN) {
        Err(Error::InvalidInput { name, reason }) =>
            println!("{name}: {reason}"),
        _ => println!("no input error"),
    }
}
```

```text
theta: must be finite
```

## Functions

Each function has its own section below. Use the index to find it.

**Words to know**

- **Qubit:** the smallest piece of quantum information. It is the quantum form of a bit.
- **Gate:** one step of a quantum program. It is a table of numbers (a matrix).
- **Matrix:** a square table of numbers. A one-qubit gate is 2 by 2. A two-qubit gate is 4 by 4.
- **Complex number:** a number with two parts, a real part and an imaginary part.
- **Unitary:** a matrix that is a valid gate. It keeps lengths the same. The library accepts a small error: each part of the check value must be at most 2^-10 (about 0.001).
- **Radian:** a unit for an angle. A half turn is pi radians (about 3.14159).
- **Global phase:** an angle that turns the whole gate. It has no effect on what you measure.
- **Euler angles:** three angles that build any one-qubit gate from simple turns, as in "turn about Z, then Y, then Z".
- **Fidelity:** a score from 0 to 1 that tells how much two gates agree. 1 means the gates are the same.
- **Infidelity:** 1 minus the fidelity. It is the size of the error.
- **Weyl chamber:** a small region of space. Each two-qubit gate has a point in it that tells how much the gate entangles the qubits.
- **Entangle:** link two qubits so that you cannot describe them one by one.
- **KAK decomposition:** the split of a two-qubit gate into one-qubit gates, one core part and a global phase.
- **Makhlin invariants:** three numbers that stay the same when you change the one-qubit gates around a two-qubit gate.
- **Magic basis:** a special way to write a two-qubit gate. It makes some work easier.
- **Kronecker product:** the way to put two one-qubit gates side by side to make one two-qubit gate.
- **Row-major:** a way to store a matrix in one list. The list holds the first row, then the second row, and so on.

**Guides by task**

[Guide index: Which function do I need?](https://github.com/ricemath/ricemath-unitary/blob/main/docs/guide/index.md)

- [Euler angles of a single-qubit gate](https://github.com/ricemath/ricemath-unitary/blob/main/docs/guide/euler-angles-of-a-single-qubit-gate.md): ZYZ, ZXZ and `U3` angles with the global phase.
- [Build quantum gate matrices](https://github.com/ricemath/ricemath-unitary/blob/main/docs/guide/build-quantum-gate-matrices.md): `Rx`, `Ry`, `Rz`, `U3`, the canonical gate and the Kronecker (tensor) product.
- [KAK decomposition of a two-qubit gate](https://github.com/ricemath/ricemath-unitary/blob/main/docs/guide/kak-decomposition-of-a-two-qubit-gate.md): Cartan decomposition into local gates and a canonical gate.
- [Weyl chamber coordinates and Makhlin invariants](https://github.com/ricemath/ricemath-unitary/blob/main/docs/guide/weyl-chamber-coordinates-and-makhlin-invariants.md): local equivalence class of a two-qubit gate.
- [Average gate fidelity and unitary distance](https://github.com/ricemath/ricemath-unitary/blob/main/docs/guide/average-gate-fidelity-and-unitary-distance.md): process fidelity, infidelity, Frobenius and phase-invariant distance.

**Function index**

Matrices are row-major arrays of `Complex<T>`.
`Mat2` is a one-qubit operator.
`Mat4` is a two-qubit operator with basis index `2 q0 + q1`.
Angles, phases and Weyl coordinates are in radians.
Fidelities, distances, invariants and matrix entries have no unit.
`d` is a dimension from 1 to `MAX_DIM = 16`.
With `d`, the inputs `u` and `v` are slices of `d * d` entries.
Each function returns `Result<_, Error>`.

- [`rx`](#rx): returns `Mat2`, dimensionless; inputs `theta` (rad). Rotation about X.
- [`ry`](#ry): returns `Mat2`, dimensionless; inputs `theta` (rad). Rotation about Y.
- [`rz`](#rz): returns `Mat2`, dimensionless; inputs `theta` (rad). Rotation about Z.
- [`u3`](#u3): returns `Mat2`, dimensionless; inputs `theta`, `phi`, `lambda` (rad). The `U3` gate.
- [`canonical_gate`](#canonical_gate): returns `Mat4`, dimensionless; inputs `a`, `b`, `c` (rad). `exp(i (a XX + b YY + c ZZ))`.
- [`kron`](#kron): returns `Mat4`, dimensionless; inputs two `Mat2`, dimensionless. Kronecker (tensor) product.
- [`zyz_angles`](#zyz_angles): returns `EulerAngles`: angles and phase (rad); inputs unitary `Mat2`. ZYZ Euler decomposition.
- [`zxz_angles`](#zxz_angles): returns `EulerAngles`: angles and phase (rad); inputs unitary `Mat2`. ZXZ Euler decomposition.
- [`u3_angles`](#u3_angles): returns `EulerAngles`: angles and phase (rad); inputs unitary `Mat2`. Parameters of `U3`.
- [`kak_decompose`](#kak_decompose): returns `KakDecomposition`: phase and `c` (rad), four `Mat2`; inputs unitary `Mat4`. KAK (Cartan) decomposition.
- [`weyl_coordinates`](#weyl_coordinates): returns `[T; 3]` (rad); inputs unitary `Mat4`. `pi/4 >= c0 >= c1 >= |c2|`.
- [`weyl_chamber`](#weyl_chamber): returns `ChamberReduction`: coordinates (rad) and steps; inputs four magic-basis phases (rad). Reduction to the Weyl chamber.
- [`makhlin_invariants`](#makhlin_invariants): returns `[T; 3]`, dimensionless; inputs unitary `Mat4`. Makhlin local invariants.
- [`makhlin_from_weyl`](#makhlin_from_weyl): returns `[T; 3]`, dimensionless; inputs `c`: three Weyl coordinates (rad). Invariants from coordinates.
- [`kron_factor`](#kron_factor): returns `LocalFactors`: phase (rad), two `Mat2`; inputs unitary `Mat4` that is a product. Factors of a tensor product.
- [`special_unitary`](#special_unitary): returns `(Mat4, T)`: matrix and phase (rad); inputs unitary `Mat4`. Determinant-1 part.
- [`magic_basis`](#magic_basis): returns `Mat4`, dimensionless; inputs `Mat4`. `Q^dagger u Q`.
- [`from_magic_basis`](#from_magic_basis): returns `Mat4`, dimensionless; inputs `Mat4`. `Q y Q^dagger`.
- [`symmetric_unitary_eigen`](#symmetric_unitary_eigen): returns `SymmetricEigen`: phases (rad), real matrix; inputs symmetric unitary `Mat4`. Joint Jacobi method.
- [`process_fidelity`](#process_fidelity): returns `T`, dimensionless; inputs `d`, unitary `u`, `v`. Process (entanglement) fidelity.
- [`average_gate_fidelity`](#average_gate_fidelity): returns `T`, dimensionless; inputs `d`, unitary `u`, `v`. Average gate fidelity.
- [`average_gate_infidelity`](#average_gate_infidelity): returns `T`, dimensionless; inputs `d`, unitary `u`, `v`. 1 minus the fidelity, stable form.
- [`frobenius_distance`](#frobenius_distance): returns `T`, dimensionless; inputs `d`, unitary `u`, `v`. Frobenius norm of `U - V`.
- [`phase_invariant_distance`](#phase_invariant_distance): returns `T`, dimensionless; inputs `d`, unitary `u`, `v`. Distance up to a global phase.
- [`trace_overlap`](#trace_overlap): returns `Complex<T>`, dimensionless; inputs `d`, unitary `u`, `v`. `Tr(U^dagger V)`.
- [`unitarity_defect`](#unitarity_defect): returns `T`, dimensionless; inputs `d`, `u` (any finite entries). Largest part of `U^dagger U - I`.

- [`frobenius_distance_batch`](#frobenius_distance_batch): returns results in `out`, dimensionless; inputs `d`, lists of `u`, `v`. Distance for each pair.
- [`trace_overlap_batch`](#trace_overlap_batch): returns complex results in `out`, dimensionless; inputs `d`, lists of `u`, `v`. Overlap for each pair.
- [`kron_batch`](#kron_batch): returns `Mat4` results in `out`, dimensionless; inputs lists of `Mat2` pairs. Kronecker product for each pair.
- [`batch_kernel`](#batch_kernel): returns kernel name; inputs none. Returns `"scalar"`.
- [`force_scalar_kernel`](#force_scalar_kernel): returns none; inputs `on` flag. Forces the scalar kernel.

The module `ricemath_unitary::euler_zxz` also has `xyx_angles`, `xzx_angles` and `yzy_angles`.
They calculate XYX, XZX and YZY Euler angles in radians of a unitary `Mat2`.
The crate root does not re-export them.

### `rx`

- **In plain words:** Builds the gate that turns one qubit about the X axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:**

  ```rust
  pub fn rx<T: Float>(theta: T) -> Result<Mat2<T>, Error>
  ```

- **Inputs:**

  - `theta` (`T`, unit rad): the turn angle. Limits: finite (not NaN, not infinite).

- **Result:** `Mat2<T>`: a 2 by 2 matrix, no unit.

- **Errors:**

  - `Error::InvalidInput`: `name` is the first of `theta` that is NaN or infinite. Correct it: Give a finite number.

- **Example:**

  ```rust
  use ricemath_unitary::rx;

  let u = rx(0.5_f64).unwrap();
  println!("{:.6} {:.6}", u[0][0].re, u[0][1].im);
  ```

  ```text
  0.968912 -0.247404
  ```

- **Method:** It forms cos(theta/2) and sin(theta/2) and puts them in the matrix of the X turn.

### `ry`

- **In plain words:** Builds the gate that turns one qubit about the Y axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:**

  ```rust
  pub fn ry<T: Float>(theta: T) -> Result<Mat2<T>, Error>
  ```

- **Inputs:**

  - `theta` (`T`, unit rad): the turn angle. Limits: finite (not NaN, not infinite).

- **Result:** `Mat2<T>`: a 2 by 2 matrix with real entries, no unit.

- **Errors:**

  - `Error::InvalidInput`: `name` is the first of `theta` that is NaN or infinite. Correct it: Give a finite number.

- **Example:**

  ```rust
  use ricemath_unitary::ry;

  let u = ry(0.5_f64).unwrap();
  println!("{:.6} {:.6}", u[0][0].re, u[1][0].re);
  ```

  ```text
  0.968912 0.247404
  ```

- **Method:** It forms cos(theta/2) and sin(theta/2) and puts them in the matrix of the Y turn.

### `rz`

- **In plain words:** Builds the gate that turns one qubit about the Z axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:**

  ```rust
  pub fn rz<T: Float>(theta: T) -> Result<Mat2<T>, Error>
  ```

- **Inputs:**

  - `theta` (`T`, unit rad): the turn angle. Limits: finite (not NaN, not infinite).

- **Result:** `Mat2<T>`: a 2 by 2 matrix. Only the diagonal has values. No unit.

- **Errors:**

  - `Error::InvalidInput`: `name` is the first of `theta` that is NaN or infinite. Correct it: Give a finite number.

- **Example:**

  ```rust
  use ricemath_unitary::rz;

  let u = rz(0.5_f64).unwrap();
  println!("{:.6} {:.6}", u[0][0].re, u[0][0].im);
  ```

  ```text
  0.968912 -0.247404
  ```

- **Method:** It forms cos(theta/2) and sin(theta/2) and puts them on the diagonal as a phase pair.

### `u3`

- **In plain words:** Builds any one-qubit gate from three angles. You need it when a machine takes gates in the form of three angles.

- **Call:**

  ```rust
  pub fn u3<T: Float>(
      theta: T,
      phi: T,
      lambda: T,
  ) -> Result<Mat2<T>, Error>
  ```

- **Inputs:**

  - `theta` (`T`, unit rad): how far the gate turns. Limits: finite (not NaN, not infinite).
  - `phi` (`T`, unit rad): the angle of the first phase. Limits: finite (not NaN, not infinite).
  - `lambda` (`T`, unit rad): the angle of the second phase. Limits: finite (not NaN, not infinite).

- **Result:** `Mat2<T>`: a 2 by 2 matrix, no unit.

- **Errors:**

  - `Error::InvalidInput`: `name` is the first of `theta`, `phi`, `lambda` that is NaN or infinite. Correct it: Give a finite number.

- **Example:**

  ```rust
  use ricemath_unitary::u3;

  let u = u3(0.5_f64, 0.25, -0.125).unwrap();
  println!("{:.6} {:.6}", u[1][0].re, u[1][0].im);
  ```

  ```text
  0.239713 0.061209
  ```

- **Method:** It writes the standard three-angle matrix with cos(theta/2), sin(theta/2) and the two phases.

### `canonical_gate`

- **In plain words:** Builds the core part of a two-qubit gate from three numbers. You need it to make a test gate, or to put back the core part after a KAK decomposition.

- **Call:**

  ```rust
  pub fn canonical_gate<T: Float>(
      a: T,
      b: T,
      c: T,
  ) -> Result<Mat4<T>, Error>
  ```

- **Inputs:**

  - `a` (`T`, unit rad): the strength of the XX interaction. Limits: finite (not NaN, not infinite).
  - `b` (`T`, unit rad): the strength of the YY interaction. Limits: finite (not NaN, not infinite).
  - `c` (`T`, unit rad): the strength of the ZZ interaction. Limits: finite (not NaN, not infinite).

- **Result:** `Mat4<T>`: a 4 by 4 matrix, no unit.

- **Errors:**

  - `Error::InvalidInput`: `name` is the first of `a`, `b`, `c` that is NaN or infinite. Correct it: Give a finite number.

- **Example:**

  ```rust
  use ricemath_unitary::canonical_gate;

  let u = canonical_gate(0.5_f64, 0.25, -0.125).unwrap();
  println!("{:.6} {:.6}", u[0][0].re, u[0][0].im);
  ```

  ```text
  0.961353 -0.120799
  ```

- **Method:** It writes the matrix of exp(i (a XX + b YY + c ZZ)) in closed form.

### `kron`

- **In plain words:** Puts two one-qubit gates side by side and gives one two-qubit gate. You need it when two gates act at the same time on two different qubits.

- **Call:**

  ```rust
  pub fn kron<T: Float>(
      a: &Mat2<T>,
      b: &Mat2<T>,
  ) -> Result<Mat4<T>, Error>
  ```

- **Inputs:**

  - `a` (`&Mat2<T>`, no unit): the gate on the first qubit. Limits: finite entries.
  - `b` (`&Mat2<T>`, no unit): the gate on the second qubit. Limits: finite entries.

- **Result:** `Mat4<T>`: the Kronecker product, a 4 by 4 matrix, no unit. It means `kron(a, b)[2p + r][2q + s] = a[p][q] * b[r][s]`.

- **Errors:**

  - `Error::InvalidInput`: `name` is `"a"` or `"b"`. An entry is NaN or infinite. The function does not check that the matrices are unitary. Correct it: Give finite entries.

- **Example:**

  ```rust
  use ricemath_unitary::{kron, rx, ry};

  let a = rx(0.5_f64).unwrap();
  let b = ry(0.25_f64).unwrap();
  let m = kron(&a, &b).unwrap();
  println!("{:.6} {:.6}", m[3][3].re, m[3][3].im);
  ```

  ```text
  0.961353 0.000000
  ```

- **Method:** It multiplies each entry of `a` by the whole matrix `b`.

### `special_unitary`

- **In plain words:** Removes the global phase of a two-qubit gate, so that its determinant is 1. You need it before work that needs this form. It also cleans a gate that has small rounding errors.

- **Call:**

  ```rust
  pub fn special_unitary<T: Float>(
      u: &Mat4<T>,
  ) -> Result<(Mat4<T>, T), Error>
  ```

- **Inputs:**

  - `u` (`&Mat4<T>`, no unit): the two-qubit gate. Limits: finite entries; unitary within 2^-10.

- **Result:** A pair `(Mat4<T>, T)`. The matrix has determinant 1 (no unit). The number is the removed phase in radians, from -pi/4 to pi/4.

- **Errors:**

  - `Error::InvalidInput`: `name` is `"u"`. An entry is NaN or infinite, or the matrix is not unitary within 2^-10. Correct it: Give a finite unitary matrix. `unitarity_defect` shows how far a matrix is from unitary.
  - `Error::NoValue`: A repeated step does not converge. Correct it: Check the input. This is rare for a unitary matrix.

- **Example:**

  ```rust
  use ricemath_unitary::{canonical_gate, special_unitary};

  let u = canonical_gate(0.5_f64, 0.25, -0.125).unwrap();
  let (_s, phase) = special_unitary(&u).unwrap();
  println!("{:.6}", phase);
  ```

  ```text
  0.000000
  ```

- **Method:** It cleans the matrix with a repeated step and then divides by the fourth root of its determinant.

### `magic_basis`

- **In plain words:** Writes a two-qubit gate in the magic basis. You need it when you study how much a gate entangles the qubits.

- **Call:**

  ```rust
  pub fn magic_basis<T: Float>(u: &Mat4<T>) -> Result<Mat4<T>, Error>
  ```

- **Inputs:**

  - `u` (`&Mat4<T>`, no unit): the two-qubit matrix. Limits: finite entries; need not be unitary.

- **Result:** `Mat4<T>`: the same matrix in the magic basis, no unit.

- **Errors:**

  - `Error::InvalidInput`: `name` is `"u"`. An entry is NaN or infinite. Correct it: Give finite entries.

- **Example:**

  ```rust
  use ricemath_unitary::{canonical_gate, magic_basis};

  let u = canonical_gate(0.5_f64, 0.25, -0.125).unwrap();
  let y = magic_basis(&u).unwrap();
  println!("{:.6} {:.6}", y[0][0].re, y[0][0].im);
  ```

  ```text
  0.992198 0.124675
  ```

- **Method:** It multiplies by the fixed change-of-basis matrix on the left and its inverse on the right.

### `from_magic_basis`

- **In plain words:** Takes a gate that is written in the magic basis and gives it back in the usual basis. You need it to undo `magic_basis`.

- **Call:**

  ```rust
  pub fn from_magic_basis<T: Float>(y: &Mat4<T>)
      -> Result<Mat4<T>, Error>
  ```

- **Inputs:**

  - `y` (`&Mat4<T>`, no unit): the matrix in the magic basis. Limits: finite entries.

- **Result:** `Mat4<T>`: the matrix in the usual basis, no unit.

- **Errors:**

  - `Error::InvalidInput`: `name` is `"y"`. An entry is NaN or infinite. Correct it: Give finite entries.

- **Example:**

  ```rust
  use ricemath_unitary::{canonical_gate, from_magic_basis, magic_basis};

  let u = canonical_gate(0.5_f64, 0.25, -0.125).unwrap();
  let y = magic_basis(&u).unwrap();
  let back = from_magic_basis(&y).unwrap();
  println!("{:.6}", (back[0][0].re - u[0][0].re).abs());
  ```

  ```text
  0.000000
  ```

- **Method:** It multiplies by the inverse of the change-of-basis matrix on the left and the matrix itself on the right.

### `symmetric_unitary_eigen`

- **In plain words:** Finds the hidden phases of a symmetric two-qubit matrix. You need it as a step to find the Weyl chamber point of a gate.

- **Call:**

  ```rust
  pub fn symmetric_unitary_eigen<T: Float>(
      m: &Mat4<T>,
  ) -> Result<SymmetricEigen<T>, Error>
  ```

- **Inputs:**

  - `m` (`&Mat4<T>`, no unit): the symmetric unitary matrix. Limits: finite entries; unitary within 2^-10; each pair of mirror entries differs by at most 2^-10.

- **Result:** `SymmetricEigen<T>` with the fields below. It means `m = o * diag(e^(i * phases)) * o^T`.

  | Field | Unit | Meaning |
  |---|---|---|
  | `phases` | rad | `[T; 4]`: the four phases, from small to large, in -pi to pi |
  | `o` | none | `[[T; 4]; 4]` (`RealMat4<T>`): a real orthogonal matrix, determinant 1; column k belongs to `phases[k]` |

- **Errors:**

  - `Error::InvalidInput`: `name` is `"m"`. An entry is NaN or infinite, the matrix is not unitary within 2^-10, or it is not symmetric within 2^-10. Correct it: Give a finite, unitary, symmetric matrix.
  - `Error::NoValue`: A repeated step does not converge. Correct it: Check the input. This is rare for a unitary matrix.

- **Example:**

  ```rust
  use ricemath_unitary::{
      canonical_gate,
      magic_basis,
      symmetric_unitary_eigen,
  };

  let g = canonical_gate(0.5_f64, 0.25, -0.125).unwrap();
  let m = magic_basis(&g).unwrap();
  let e = symmetric_unitary_eigen(&m).unwrap();
  let p = e.phases;
  println!("{:.6} {:.6} {:.6} {:.6}", p[0], p[1], p[2], p[3]);
  ```

  ```text
  -0.625000 -0.375000 0.125000 0.875000
  ```

- **Method:** It runs a joint Jacobi method on the real part and the imaginary part at the same time.

### `unitarity_defect`

- **In plain words:** Tells you how far a matrix is from a valid gate. You need it to see if a matrix is good enough before you use it.

- **Call:**

  ```rust
  pub fn unitarity_defect<T: Float>(
      d: usize,
      u: &[Complex<T>],
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `d` (`usize`, no unit): the side of each matrix (not the number of qubits). Limits: 1 to 16 (`MAX_DIM`).
  - `u` (`&[Complex<T>]`, no unit): d times d complex numbers, row-major. Limits: length d * d; finite entries (need not be unitary).

- **Result:** `T`, no unit. 0 means exactly unitary. Other functions accept a matrix when the value is at most 2^-10.

- **Errors:**

  - `Error::InvalidInput`: `name` is `"d"` when `d` is 0 or more than 16. `name` is `"u"` when the length is not d * d or an entry is NaN or infinite. Correct it: Use `d` from 1 to 16 and a slice of `d * d` finite entries.

- **Example:**

  ```rust
  use ricemath_unitary::{ry, unitarity_defect};

  let mut u = ry(0.3_f64).unwrap();
  u[0][0].re *= 1.001;
  let defect = unitarity_defect(2, u.as_flattened()).unwrap();
  println!("{:.3e}", defect);
  ```

  ```text
  1.956e-3
  ```

- **Method:** It finds the largest real or imaginary part of the matrix (U-dagger times U) minus the identity.

### `trace_overlap`

- **In plain words:** Gives one complex number that tells how much two gates agree. You need it as a base for the other scores.

- **Call:**

  ```rust
  pub fn trace_overlap<T: Float>(
      d: usize,
      u: &[Complex<T>],
      v: &[Complex<T>],
  ) -> Result<Complex<T>, Error>
  ```

- **Inputs:**

  - `d` (`usize`, no unit): the side of each matrix (not the number of qubits). Limits: 1 to 16 (`MAX_DIM`).
  - `u` (`&[Complex<T>]`, no unit): the wanted gate, d times d entries, row-major. Limits: length d * d; finite; unitary within 2^-10.
  - `v` (`&[Complex<T>]`, no unit): the real gate, same form. Limits: length d * d; finite; unitary within 2^-10.

- **Result:** `Complex<T>`, no unit. Its size is from 0 to d. The size is d when the gates are the same up to a global phase.

- **Errors:**

  - `Error::InvalidInput`: `name` is `"d"` when `d` is 0 or more than 16. `name` is `"u"` or `"v"` when a slice has the wrong length, has a NaN or infinite entry, or is not unitary within 2^-10. Correct it: Use `d` from 1 to 16, slices of `d * d` entries, and unitary matrices.

- **Example:**

  ```rust
  use ricemath_unitary::{ry, trace_overlap};

  let target = ry(0.5_f64).unwrap();
  let actual = ry(0.25_f64).unwrap();
  let t =
      trace_overlap(
          2,
          target.as_flattened(),
          actual.as_flattened(),
      ).unwrap();
  println!("{:.6} {:.6}", t.re, t.im);
  ```

  ```text
  1.984395 0.000000
  ```

- **Method:** It sums the diagonal of (U-dagger times V).

### `process_fidelity`

- **In plain words:** Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1. You need it to rate a gate that a machine did.

- **Call:**

  ```rust
  pub fn process_fidelity<T: Float>(
      d: usize,
      u: &[Complex<T>],
      v: &[Complex<T>],
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `d` (`usize`, no unit): the side of each matrix (not the number of qubits). Limits: 1 to 16 (`MAX_DIM`).
  - `u` (`&[Complex<T>]`, no unit): the wanted gate, d times d entries, row-major. Limits: length d * d; finite; unitary within 2^-10.
  - `v` (`&[Complex<T>]`, no unit): the real gate, same form. Limits: length d * d; finite; unitary within 2^-10.

- **Result:** `T`, no unit: a number from 0 to 1. 1 means the same up to a global phase.

- **Errors:**

  - `Error::InvalidInput`: `name` is `"d"` when `d` is 0 or more than 16. `name` is `"u"` or `"v"` when a slice has the wrong length, has a NaN or infinite entry, or is not unitary within 2^-10. Correct it: Use `d` from 1 to 16, slices of `d * d` entries, and unitary matrices.

- **Example:**

  ```rust
  use ricemath_unitary::{process_fidelity, ry};

  let target = ry(0.5_f64).unwrap();
  let actual = ry(0.25_f64).unwrap();
  let x =
      process_fidelity(
          2,
          target.as_flattened(),
          actual.as_flattened(),
      ).unwrap();
  println!("{:.6}", x);
  ```

  ```text
  0.984456
  ```

- **Method:** It squares the size of the trace overlap and divides by d squared.

### `average_gate_fidelity`

- **In plain words:** Gives the average score of a real gate over all input states. You need it when a paper or a machine report uses this score.

- **Call:**

  ```rust
  pub fn average_gate_fidelity<T: Float>(
      d: usize,
      u: &[Complex<T>],
      v: &[Complex<T>],
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `d` (`usize`, no unit): the side of each matrix (not the number of qubits). Limits: 1 to 16 (`MAX_DIM`).
  - `u` (`&[Complex<T>]`, no unit): the wanted gate, d times d entries, row-major. Limits: length d * d; finite; unitary within 2^-10.
  - `v` (`&[Complex<T>]`, no unit): the real gate, same form. Limits: length d * d; finite; unitary within 2^-10.

- **Result:** `T`, no unit: a number from 0 to 1. 1 means the same up to a global phase.

- **Errors:**

  - `Error::InvalidInput`: `name` is `"d"` when `d` is 0 or more than 16. `name` is `"u"` or `"v"` when a slice has the wrong length, has a NaN or infinite entry, or is not unitary within 2^-10. Correct it: Use `d` from 1 to 16, slices of `d * d` entries, and unitary matrices.

- **Example:**

  ```rust
  use ricemath_unitary::{average_gate_fidelity, ry};

  let target = ry(0.5_f64).unwrap();
  let actual = ry(0.25_f64).unwrap();
  let x =
      average_gate_fidelity(
          2,
          target.as_flattened(),
          actual.as_flattened(),
      ).unwrap();
  println!("{:.6}", x);
  ```

  ```text
  0.989637
  ```

- **Method:** It uses the formula (d times the process fidelity plus 1) divided by (d plus 1).

### `average_gate_infidelity`

- **In plain words:** Gives the size of the error of a real gate, as a number near 0 when the gate is good. You need it for small errors, where a fidelity near 1 loses digits.

- **Call:**

  ```rust
  pub fn average_gate_infidelity<T: Float>(
      d: usize,
      u: &[Complex<T>],
      v: &[Complex<T>],
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `d` (`usize`, no unit): the side of each matrix (not the number of qubits). Limits: 1 to 16 (`MAX_DIM`).
  - `u` (`&[Complex<T>]`, no unit): the wanted gate, d times d entries, row-major. Limits: length d * d; finite; unitary within 2^-10.
  - `v` (`&[Complex<T>]`, no unit): the real gate, same form. Limits: length d * d; finite; unitary within 2^-10.

- **Result:** `T`, no unit: a number from 0 to 1. 0 means the same up to a global phase.

- **Errors:**

  - `Error::InvalidInput`: `name` is `"d"` when `d` is 0 or more than 16. `name` is `"u"` or `"v"` when a slice has the wrong length, has a NaN or infinite entry, or is not unitary within 2^-10. Correct it: Use `d` from 1 to 16, slices of `d * d` entries, and unitary matrices.

- **Example:**

  ```rust
  use ricemath_unitary::{average_gate_infidelity, ry};

  let target = ry(0.5_f64).unwrap();
  let actual = ry(0.25_f64).unwrap();
  let x =
      average_gate_infidelity(
          2,
          target.as_flattened(),
          actual.as_flattened(),
      ).unwrap();
  println!("{:.6}", x);
  ```

  ```text
  0.010363
  ```

- **Method:** It computes 1 minus the average gate fidelity in a way that keeps the digits when the error is small.

### `frobenius_distance`

- **In plain words:** Tells you how far apart two gates are, as a plain distance. A global phase counts as a difference. You need it when the phase matters.

- **Call:**

  ```rust
  pub fn frobenius_distance<T: Float>(
      d: usize,
      u: &[Complex<T>],
      v: &[Complex<T>],
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `d` (`usize`, no unit): the side of each matrix (not the number of qubits). Limits: 1 to 16 (`MAX_DIM`).
  - `u` (`&[Complex<T>]`, no unit): the wanted gate, d times d entries, row-major. Limits: length d * d; finite; unitary within 2^-10.
  - `v` (`&[Complex<T>]`, no unit): the real gate, same form. Limits: length d * d; finite; unitary within 2^-10.

- **Result:** `T`, no unit: a number 0 or more. 0 only when the matrices are equal.

- **Errors:**

  - `Error::InvalidInput`: `name` is `"d"` when `d` is 0 or more than 16. `name` is `"u"` or `"v"` when a slice has the wrong length, has a NaN or infinite entry, or is not unitary within 2^-10. Correct it: Use `d` from 1 to 16, slices of `d * d` entries, and unitary matrices.

- **Example:**

  ```rust
  use ricemath_unitary::{frobenius_distance, ry};

  let target = ry(0.5_f64).unwrap();
  let actual = ry(0.25_f64).unwrap();
  let x =
      frobenius_distance(
          2,
          target.as_flattened(),
          actual.as_flattened(),
      ).unwrap();
  println!("{:.6}", x);
  ```

  ```text
  0.176662
  ```

- **Method:** It takes the square root of the sum of the squared sizes of the entries of U minus V.

### `phase_invariant_distance`

- **In plain words:** Tells you how far apart two gates are, and it ignores the global phase. You need it when two gates that differ only by a global phase are the same for you.

- **Call:**

  ```rust
  pub fn phase_invariant_distance<T: Float>(
      d: usize,
      u: &[Complex<T>],
      v: &[Complex<T>],
  ) -> Result<T, Error>
  ```

- **Inputs:**

  - `d` (`usize`, no unit): the side of each matrix (not the number of qubits). Limits: 1 to 16 (`MAX_DIM`).
  - `u` (`&[Complex<T>]`, no unit): the wanted gate, d times d entries, row-major. Limits: length d * d; finite; unitary within 2^-10.
  - `v` (`&[Complex<T>]`, no unit): the real gate, same form. Limits: length d * d; finite; unitary within 2^-10.

- **Result:** `T`, no unit: a number 0 or more. 0 when the gates are the same up to a global phase.

- **Errors:**

  - `Error::InvalidInput`: `name` is `"d"` when `d` is 0 or more than 16. `name` is `"u"` or `"v"` when a slice has the wrong length, has a NaN or infinite entry, or is not unitary within 2^-10. Correct it: Use `d` from 1 to 16, slices of `d * d` entries, and unitary matrices.

- **Example:**

  ```rust
  use ricemath_unitary::{phase_invariant_distance, ry};

  let target = ry(0.5_f64).unwrap();
  let actual = ry(0.25_f64).unwrap();
  let x =
      phase_invariant_distance(
          2,
          target.as_flattened(),
          actual.as_flattened(),
      ).unwrap();
  println!("{:.6}", x);
  ```

  ```text
  0.176662
  ```

- **Method:** It computes the square root of 2 times (d minus the size of the trace overlap) in a way that keeps the digits near 0.

### `zyz_angles`

- **In plain words:** Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. You need it when a machine can do only these turns.

- **Call:**

  ```rust
  pub fn zyz_angles<T: Float>(
      u: &Mat2<T>,
  ) -> Result<EulerAngles<T>, Error>
  ```

- **Inputs:**

  - `u` (`&Mat2<T>`, no unit): the one-qubit gate. Limits: finite entries; unitary within 2^-10.

- **Result:** `EulerAngles<T>` with the fields below. All angles are in radians.

  | Field | Unit | Meaning |
  |---|---|---|
  | `theta` | rad | `T`: the middle turn, from 0 to pi |
  | `phi` | rad | `T`: the last (left) turn, in -pi (not included) to pi |
  | `lambda` | rad | `T`: the first (right) turn, in -pi (not included) to pi |
  | `phase` | rad | `T`: the global phase, in -pi (not included) to pi |

- **Errors:**

  - `Error::InvalidInput`: `name` is `"u"`. An entry is NaN or infinite, or the matrix is not unitary within 2^-10. Correct it: Give a finite unitary matrix. `unitarity_defect` shows how far a matrix is from unitary.

- **Example:**

  ```rust
  use ricemath_unitary::{u3, zyz_angles};

  let u = u3(0.5_f64, 0.25, -0.125).unwrap();
  let e = zyz_angles(&u).unwrap();
  println!(
      "{:.6} {:.6} {:.6} {:.6}",
      e.theta,
      e.phi,
      e.lambda,
      e.phase,
  );
  ```

  ```text
  0.500000 0.250000 -0.125000 0.062500
  ```

- **Method:** It removes the global phase with the determinant and reads the angles from the entries.

### `u3_angles`

- **In plain words:** Gives the three angles that you need for the `u3` gate to make the same gate. You need it when a machine takes gates as `u3`.

- **Call:**

  ```rust
  pub fn u3_angles<T: Float>(u: &Mat2<T>)
      -> Result<EulerAngles<T>, Error>
  ```

- **Inputs:**

  - `u` (`&Mat2<T>`, no unit): the one-qubit gate. Limits: finite entries; unitary within 2^-10.

- **Result:** `EulerAngles<T>` with the fields below. All angles are in radians. The fields are the same as in `zyz_angles`.

- **Errors:**

  - `Error::InvalidInput`: `name` is `"u"`. An entry is NaN or infinite, or the matrix is not unitary within 2^-10. Correct it: Give a finite unitary matrix. `unitarity_defect` shows how far a matrix is from unitary.

- **Example:**

  ```rust
  use ricemath_unitary::{u3, u3_angles};

  let u = u3(0.5_f64, 0.25, -0.125).unwrap();
  let e = u3_angles(&u).unwrap();
  println!(
      "{:.6} {:.6} {:.6} {:.6}",
      e.theta,
      e.phi,
      e.lambda,
      e.phase,
  );
  ```

  ```text
  0.500000 0.250000 -0.125000 0.000000
  ```

- **Method:** It takes the Z-Y-Z angles and moves a part of the phase into the global phase.

### `zxz_angles`

- **In plain words:** Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. You need it when a machine can do only these turns.

- **Call:**

  ```rust
  pub fn zxz_angles<T: Float>(
      u: &Mat2<T>,
  ) -> Result<EulerAngles<T>, Error>
  ```

- **Inputs:**

  - `u` (`&Mat2<T>`, no unit): the one-qubit gate. Limits: finite entries; unitary within 2^-10.

- **Result:** `EulerAngles<T>` with the fields below. All angles are in radians. The fields are the same as in `zyz_angles`.

- **Errors:**

  - `Error::InvalidInput`: `name` is `"u"`. An entry is NaN or infinite, or the matrix is not unitary within 2^-10. Correct it: Give a finite unitary matrix. `unitarity_defect` shows how far a matrix is from unitary.

- **Example:**

  ```rust
  use ricemath_unitary::{u3, zxz_angles};

  let u = u3(0.5_f64, 0.25, -0.125).unwrap();
  let e = zxz_angles(&u).unwrap();
  println!(
      "{:.6} {:.6} {:.6} {:.6}",
      e.theta,
      e.phi,
      e.lambda,
      e.phase,
  );
  ```

  ```text
  0.500000 1.820796 -1.695796 0.062500
  ```

- **Method:** It uses the Z-Y-Z split and moves the axis of the middle turn from Y to X.

### `weyl_chamber`

- **In plain words:** Moves four phases into the Weyl chamber and gives the three coordinates of the gate. You need it when you already have the phases and want the coordinates.

- **Call:**

  ```rust
  pub fn weyl_chamber<T: Float>(
      phases: [T; 4],
  ) -> Result<ChamberReduction<T>, Error>
  ```

- **Inputs:**

  - `phases` (`[T; 4]`, unit rad): four magic-basis phases, in any order. Limits: finite; half of their sum is within 2^-10 of a multiple of pi.

- **Result:** `ChamberReduction<T>` with the fields below.

  | Field | Unit | Meaning |
  |---|---|---|
  | `theta` | rad | `[T; 4]`: the half phases, adjusted so that their sum is 0 |
  | `raw` | rad | `[T; 3]`: the raw coordinates before the steps |
  | `c` | rad | `[T; 3]`: the Weyl chamber coordinates, largest first |
  | `moves` | none | `[ChamberMove; MAX_MOVES]`: the steps in order. `MAX_MOVES` is 10. Only `moves[..count]` are used |
  | `count` | none | `usize`: the number of steps |

  `ChamberMove` is an enum with four kinds of step:

  - `None`: no step (fills the unused places)
  - `Shift { axis, k }`: coordinate `axis` (0, 1 or 2) becomes `x - k * pi/2`
  - `Swap { i, j }`: coordinates `i` and `j` change places
  - `Flip { i, j }`: coordinates `i` and `j` change sign

- **Errors:**

  - `Error::InvalidInput`: `name` is `"phases"`. A phase is NaN or infinite, or half of the sum is not within 2^-10 of a multiple of pi. Correct it: Give finite phases that belong to a matrix with determinant 1.

- **Example:**

  ```rust
  use ricemath_unitary::weyl_chamber;

  let r = weyl_chamber([0.3_f64, -0.1, -0.4, 0.2]).unwrap();
  println!("{:.6} {:.6} {:.6} {}", r.c[0], r.c[1], r.c[2], r.count);
  ```

  ```text
  0.125000 0.050000 0.025000 2
  ```

- **Method:** It applies a short list of steps that fold the point into the chamber.

### `weyl_coordinates`

- **In plain words:** Tells where a two-qubit gate is in the Weyl chamber. You need it to know how much the gate entangles the qubits, or to see if two gates are the same up to one-qubit gates.

- **Call:**

  ```rust
  pub fn weyl_coordinates<T: Float>(u: &Mat4<T>)
      -> Result<[T; 3], Error>
  ```

- **Inputs:**

  - `u` (`&Mat4<T>`, no unit): the two-qubit gate. Limits: finite entries; unitary within 2^-10.

- **Result:** `[T; 3]` in radians: `c0`, `c1`, `c2` with `pi/4 >= c0 >= c1 >= |c2|`. The identity gives 0, 0, 0.

- **Errors:**

  - `Error::InvalidInput`: `name` is `"u"`. An entry is NaN or infinite, or the matrix is not unitary within 2^-10. Correct it: Give a finite unitary matrix. `unitarity_defect` shows how far a matrix is from unitary.
  - `Error::NoValue`: A repeated step does not converge. Correct it: Check the input. This is rare for a unitary matrix.

- **Example:**

  ```rust
  use ricemath_unitary::{canonical_gate, weyl_coordinates};

  let u = canonical_gate(0.5_f64, 0.25, -0.125).unwrap();
  let c = weyl_coordinates(&u).unwrap();
  println!("{:.6} {:.6} {:.6}", c[0], c[1], c[2]);
  ```

  ```text
  0.500000 0.250000 -0.125000
  ```

- **Method:** It removes the global phase, changes to the magic basis, finds the phases of the matrix and folds them into the chamber.

### `makhlin_invariants`

- **In plain words:** Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference. You need it to test if two two-qubit gates are of the same kind.

- **Call:**

  ```rust
  pub fn makhlin_invariants<T: Float>(
      u: &Mat4<T>,
  ) -> Result<[T; 3], Error>
  ```

- **Inputs:**

  - `u` (`&Mat4<T>`, no unit): the two-qubit gate. Limits: finite entries; unitary within 2^-10.

- **Result:** `[T; 3]`, no unit: the real part of G1, the imaginary part of G1 and G2. The identity gives 1, 0, 3.

- **Errors:**

  - `Error::InvalidInput`: `name` is `"u"`. An entry is NaN or infinite, or the matrix is not unitary within 2^-10. Correct it: Give a finite unitary matrix. `unitarity_defect` shows how far a matrix is from unitary.

- **Example:**

  ```rust
  use ricemath_unitary::{canonical_gate, makhlin_invariants};

  let u = canonical_gate(0.5_f64, 0.25, -0.125).unwrap();
  let g = makhlin_invariants(&u).unwrap();
  println!("{:.6} {:.6} {:.6}", g[0], g[1], g[2]);
  ```

  ```text
  0.201104 -0.091708 1.001738
  ```

- **Method:** It forms the matrix in the magic basis and takes two traces of its symmetric product.

### `makhlin_from_weyl`

- **In plain words:** Turns the three Weyl coordinates of a gate into its three Makhlin numbers. You need it when you have the coordinates and not the matrix.

- **Call:**

  ```rust
  pub fn makhlin_from_weyl<T: Float>(c: [T; 3]) -> Result<[T; 3], Error>
  ```

- **Inputs:**

  - `c` (`[T; 3]`, unit rad): the three Weyl coordinates. Limits: finite.

- **Result:** `[T; 3]`, no unit: the real part of G1, the imaginary part of G1 and G2.

- **Errors:**

  - `Error::InvalidInput`: `name` is `"c"`. A coordinate is NaN or infinite. Correct it: Give finite numbers.

- **Example:**

  ```rust
  use ricemath_unitary::makhlin_from_weyl;

  let g = makhlin_from_weyl([0.5_f64, 0.25, -0.125]).unwrap();
  println!("{:.6} {:.6} {:.6}", g[0], g[1], g[2]);
  ```

  ```text
  0.201104 -0.091708 1.001738
  ```

- **Method:** It puts the coordinates in the closed formulas for G1 and G2.

### `kak_decompose`

- **In plain words:** Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. You need it to build a two-qubit gate from the simple parts that a machine can do.

- **Call:**

  ```rust
  pub fn kak_decompose<T: Float>(
      u: &Mat4<T>,
  ) -> Result<KakDecomposition<T>, Error>
  ```

- **Inputs:**

  - `u` (`&Mat4<T>`, no unit): the two-qubit gate. Limits: finite entries; unitary within 2^-10.

- **Result:** `KakDecomposition<T>` with the fields below. It means `u = e^(i phase) kron(a0, a1) canonical_gate(c0, c1, c2) kron(b0, b1)`.

  | Field | Unit | Meaning |
  |---|---|---|
  | `phase` | rad | `T`: the global phase, in -pi (not included) to pi |
  | `a0` | none | `Mat2<T>`: the left gate on the first qubit, determinant 1 |
  | `a1` | none | `Mat2<T>`: the left gate on the second qubit, determinant 1 |
  | `c` | rad | `[T; 3]`: the Weyl coordinates of the core part |
  | `b0` | none | `Mat2<T>`: the right gate on the first qubit, determinant 1 |
  | `b1` | none | `Mat2<T>`: the right gate on the second qubit, determinant 1 |

- **Errors:**

  - `Error::InvalidInput`: `name` is `"u"`. An entry is NaN or infinite, or the matrix is not unitary within 2^-10. Correct it: Give a finite unitary matrix. `unitarity_defect` shows how far a matrix is from unitary.
  - `Error::NoValue`: A repeated step does not converge. Correct it: Check the input. This is rare for a unitary matrix.

- **Example:**

  ```rust
  use ricemath_unitary::{canonical_gate, kak_decompose};

  let u = canonical_gate(0.5_f64, 0.25, -0.125).unwrap();
  let k = kak_decompose(&u).unwrap();
  println!("{:.6} {:.6} {:.6} {:.6}", k.c[0], k.c[1], k.c[2], k.phase);
  ```

  ```text
  0.500000 0.250000 -0.125000 0.000000
  ```

- **Method:** It removes the global phase, finds the Weyl coordinates and then solves for the one-qubit gates on each side.

### `kron_factor`

- **In plain words:** Splits a two-qubit gate that does not entangle into its two one-qubit gates. You need it to find what each qubit does alone.

- **Call:**

  ```rust
  pub fn kron_factor<T: Float>(
      u: &Mat4<T>,
  ) -> Result<LocalFactors<T>, Error>
  ```

- **Inputs:**

  - `u` (`&Mat4<T>`, no unit): a gate that is a product of two one-qubit gates. Limits: finite entries; unitary within 2^-10.

- **Result:** `LocalFactors<T>` with the fields below. It means `u = e^(i phase) kron(a, b)`. The pair (-a, -b) is also correct.

  | Field | Unit | Meaning |
  |---|---|---|
  | `phase` | rad | `T`: the global phase, in -pi (not included) to pi |
  | `a` | none | `Mat2<T>`: the gate on the first qubit, determinant 1 |
  | `b` | none | `Mat2<T>`: the gate on the second qubit, determinant 1 |

- **Errors:**

  - `Error::InvalidInput`: `name` is `"u"`. An entry is NaN or infinite, or the matrix is not unitary within 2^-10. Correct it: Give a finite unitary matrix. `unitarity_defect` shows how far a matrix is from unitary.
  - `Error::NoValue`: The gate is not a product of two one-qubit gates (for example CNOT), or an iteration does not converge. Correct it: Use `kak_decompose` for a gate that entangles.

- **Example:**

  ```rust
  use ricemath_unitary::{kron, kron_factor, rx, ry};

  let u = kron(&rx(0.5_f64).unwrap(), &ry(0.25_f64).unwrap()).unwrap();
  let f = kron_factor(&u).unwrap();
  println!("{:.6} {:.6} {:.6}", f.phase, f.a[0][0].re, f.b[0][0].re);
  ```

  ```text
  0.000000 0.968912 0.992198
  ```

- **Method:** It picks the largest block of the matrix, reads one factor from it and then finds the other factor.

## Errors

A function returns `ricemath_unitary::Error` when it has no value.
`Error` is an enum with two variants.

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

`Error` implements `Display` and `core::error::Error`.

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

## Batch functions

The batch functions are in the Rust library only. Each result has the same bits as its scalar function.

### `frobenius_distance_batch`

**In plain words:** Measures the distance between many pairs of gates in one call. You need it when you compare a long list of gates with a list of target gates.

**Inputs:**
- `d`: the size of each gate, from 1 to 16.
- `u` and `v`: the gates, one after the other, each with `d` times `d` entries. Both lists must hold one gate for each place in `out`.
- `out`: the places for the results, one for each pair.

**Result:** In each place of `out`, the distance, or the error of the single function for that pair.

**It fails when:** `u` or `v` has the wrong length. Then the function returns a length error and writes nothing. A bad gate spoils only its own place.

**Method:** It cuts the list into chunks of at most 64 pairs and calls the single function for each pair.

### `trace_overlap_batch`

**In plain words:** Finds the overlap number of many pairs of gates in one call. You need it when you compare a long list of gates and want the phase too.

**Inputs:**
- `d`: the size of each gate, from 1 to 16.
- `u` and `v`: the gates, one after the other, each with `d` times `d` entries. Both lists must hold one gate for each place in `out`.
- `out`: the places for the results, one for each pair.

**Result:** In each place of `out`, the overlap, or the error of the single function for that pair.

**It fails when:** `u` or `v` has the wrong length. Then the function returns a length error and writes nothing. A bad gate spoils only its own place.

**Method:** It cuts the list into chunks of at most 64 pairs and calls the single function for each pair.

### `kron_batch`

**In plain words:** Puts many pairs of one-qubit gates side by side in one call. You need it when you build a long list of two-qubit gates.

**Inputs:**
- `a` and `b`: the one-qubit gates. Both lists must hold one gate for each place in `out`.
- `out`: the places for the results, one for each pair.

**Result:** In each place of `out`, the 4 by 4 gate, or the error of the single function for that pair.

**It fails when:** `a` or `b` has the wrong length. Then the function returns a length error and writes nothing. A bad gate spoils only its own place.

**Method:** It cuts the list into chunks of at most 64 pairs and calls the single function for each pair.

### `batch_kernel`

**In plain words:** Tells you the name of the code that does the batch work. Today the name is "scalar". The name never changes the numbers.

**Result:** The text "scalar".

### `force_scalar_kernel`

**In plain words:** Turns the scalar code on for the batch work, for tests. It never changes the numbers.

**Result:** Nothing. The call `force_scalar_kernel(true)` makes `batch_kernel` return "scalar".

## Number types

- The functions are generic over the sealed trait `Float`.
- Only `f32` and `f64` implement `Float`.
- The type of the inputs selects the precision.
- `Complex<T>` has two public fields: `re` (real part) and `im` (imaginary part).
- `Mat2<T>` is `[[Complex<T>; 2]; 2]`. `Mat4<T>` is `[[Complex<T>; 4]; 4]`. `RealMat4<T>` is `[[T; 4]; 4]`.
- All of them are row-major: `m[row][column]`.
- `MAX_DIM` is 16. It is the largest `d` for the slice functions.

```rust
use ricemath_unitary::{canonical_gate, weyl_coordinates};

let u = canonical_gate(0.5_f32, 0.25, 0.125).unwrap();
let c = weyl_coordinates(&u).unwrap();
println!("{:.5} {:.5} {:.5}", c[0], c[1], c[2]);
assert!((c[0] - 0.5).abs() < 1e-5 && (c[1] - 0.25).abs() < 1e-5);
assert!((c[2] - 0.125).abs() < 1e-5);
```

```text
0.50000 0.25000 0.12500
```

## Accuracy

The report `docs/validation-report.json` lists the checks of the 26 functions at the crate root.
Each function was checked in `f32` and in `f64`.
Each type has 369 test cases.
Of these cases, 70 must give an error.
Another 137 cases were compared with values from numpy or scipy (12 functions).
The other cases were compared with mpmath at 60 digits.
A second, independent calculation checks the mpmath values.
Some cases test a property, such as "the result is unitary".
The largest error for each function is 32 `eps * scale`, with these exceptions:

- `special_unitary` in `f64`: 64.
- `average_gate_infidelity`: 512 in `f32` and 268435456 in `f64`.

`eps` is the smallest step between two numbers of the type. `scale` is the size of the result.
The file `tests/euler_other.rs` tests the XYX, XZX and YZY functions. The report does not include them.

## Sources

- The code is new. It follows the math definitions of gates, Euler angles, fidelities and the KAK decomposition.
- The methods are the Cartan (KAK) decomposition, the magic basis, the Weyl chamber, the Makhlin invariants, the average gate fidelity, the Newton-Schulz polar iteration and the joint Jacobi method.
- The test values come from the numpy, scipy and mpmath packages. Their source code was not used to write this crate.
- The crate does not use code from a GPL or LGPL library.
- [PROVENANCE.md](https://github.com/ricemath/ricemath-unitary/blob/main/PROVENANCE.md) has the list of sources, with the books and papers that are cited, and a "Read" column for each.
- [NOTICE](https://github.com/ricemath/ricemath-unitary/blob/main/NOTICE) names the third-party material used to design and check the crate.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-unitary/blob/main/CHANGELOG.md).

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New batch functions `frobenius_distance_batch`, `kron_batch` and `trace_overlap_batch`: one call for many inputs. Each result has the same bits as the function for one input, or its error. If a slice has the wrong length, the call gives `BatchError`. `batch_kernel` gives the name of the code that they use.
- No change to the other functions or their results.

### 0.1.1 (2026-12-08)

- The crate has a page for users, with an install step and an example.
- The crate and the other language packages now use the same version number.

### 0.1.0 (2026-12-08)

First release of `ricemath-unitary` on crates.io.

- Gates: `rx`, `ry`, `rz`, `u3`, `canonical_gate` and `kron`.
- Change of form: `special_unitary`, `magic_basis`, `from_magic_basis` and `symmetric_unitary_eigen`.
- One-qubit angles: `zyz_angles`, `u3_angles` and `zxz_angles`.
- Two-qubit gates: `weyl_chamber`, `weyl_coordinates`, `makhlin_invariants`, `makhlin_from_weyl`, `kak_decompose` and `kron_factor`.
- Checks and scores: `unitarity_defect`, `trace_overlap`, `process_fidelity`, `average_gate_fidelity`, `average_gate_infidelity`, `frobenius_distance` and `phase_invariant_distance`.
- All 26 functions work with `f32` and `f64`, and the crate works without `std`.
- The crate does not allocate memory, has no unsafe code and uses `libm` as its only dependency.
- Every function gives the same bits on every platform.
- The types `Complex`, `Error`, `Mat2`, `Mat4`, `EulerAngles`, `LocalFactors`, `KakDecomposition`, `SymmetricEigen` and `ChamberReduction` are in the crate.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-unitary/issues).


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
