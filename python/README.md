# pyrmathunitary

`pyrmathunitary` calculates quantum gates and their decompositions for one and two qubits.
It is for Python users who write quantum compilers, simulators and gate tests.
It gives Euler angles (ZYZ, ZXZ, U3), the two-qubit KAK decomposition, Weyl chamber coordinates,
Makhlin invariants, gate fidelities and unitary distances, in f64 and in f32.
A compiled Rust core does the calculation, and fixture tests check each result.

## Install

```sh
pip install pyrmathunitary
```

The package supports Python 3.11 and later.
Each wheel is one abi3 wheel per platform:

- Linux: x86_64 and aarch64.
- macOS: x86_64 and arm64.
- Windows: AMD64.

A wheel has no runtime dependency. You do not need a Rust toolchain to install it.
For more, read the [install guide](https://github.com/ricemath/ricemath-unitary/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-unitary/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-unitary/blob/main/docs/python-notes.md).

## Example

```python
import pyrmathunitary as unitary

gate = unitary.canonical_gate(0.1, 0.2, 0.3)
c = unitary.weyl_coordinates(gate)
print(f"weyl: {c[0]:.6f} {c[1]:.6f} {c[2]:.6f}")
x = unitary.rx(0.5)
y = unitary.ry(0.5)
fidelity = unitary.process_fidelity(2, x[0] + x[1], y[0] + y[1])
print(f"process fidelity: {fidelity:.6f}")
```

Output:

```text
weyl: 0.300000 0.200000 0.100000
process fidelity: 0.881329
```

## What you can calculate

Each function has an f64 form and an `_f32` twin, for example `rx` and `rx_f32`.
Angles and phases are in radians.

- Gates: `rx`, `ry`, `rz`, `u3`, `canonical_gate` and `kron`.
- One-qubit Euler angles: `zyz_angles`, `zxz_angles` and `u3_angles`.
- Two-qubit tools: `special_unitary`, `magic_basis`, `from_magic_basis` and `symmetric_unitary_eigen`.
- Weyl chamber: `weyl_chamber` and `weyl_coordinates`.
- Invariants: `makhlin_invariants` and `makhlin_from_weyl`.
- Decompositions: `kron_factor` and `kak_decompose`.
- Gate quality: `unitarity_defect`, `trace_overlap`, `process_fidelity`, `average_gate_fidelity`,
  `average_gate_infidelity`, `frobenius_distance` and `phase_invariant_distance`.

## Errors and number types

Matrix entries are Python `complex` values.
`Mat2` and `Mat4` are tuples of rows. A matrix input also accepts nested sequences.
The basis order is `2 q0 + q1`.
A function with the argument `d` accepts flat row-major sequences of `d * d` entries, with `1 <= d <= 16`.
An `_f32` function rounds its inputs to f32. It returns the exact f32 values as Python floats.
The result records are frozen dataclasses: `EulerAngles`, `SymmetricEigen`, `ChamberMove`,
`ChamberReduction`, `MoveKind`, `LocalFactors` and `KakDecomposition`.

A failure in the core raises `UnitaryError`.
`InvalidInputError` also inherits `ValueError`.
`NoValueError` also inherits `ArithmeticError`.
Each error has the fields `code`, `status`, `status_name`, `position`, `name` and `reason`.
`LibraryNotFoundError` inherits `OSError`. It tells you that the native library did not load.
A bad matrix shape can raise `ValueError` before the core runs.

## Accuracy

The validation report covers the 26 root functions in f32 and in f64, with 369 fixture rows for each type.
Of these rows, 70 must give an error.
Reference values come from mpmath at 60 digits, and an independent calculation checks them.
Also, 137 rows have a numpy or scipy value (12 functions).
The largest bound for each function is 32 `eps * scale`.
The exceptions are `special_unitary` in f64 (64) and `average_gate_infidelity` (512 in f32, 268435456 in f64).
The Python package gives the same bits as the Rust core for all 738 fixture rows.
See the [validation report](https://github.com/ricemath/ricemath-unitary/blob/main/docs/validation-report.json)
and the [Python guide](https://github.com/ricemath/ricemath-unitary/blob/main/docs/python.md).

## Rust core

The package calls the Rust crate [`ricemath-unitary`](https://crates.io/crates/ricemath-unitary).
The source is at [github.com/ricemath/ricemath-unitary](https://github.com/ricemath/ricemath-unitary).

## Licence

`MIT OR Apache-2.0`
