# pyrmathunitary

**Languages:** [Rust](https://github.com/ricemath/ricemath-unitary/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-unitary/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-unitary/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-unitary/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-unitary/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-unitary/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-unitary/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-unitary/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-unitary/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-unitary/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-unitary/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-unitary/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-unitary/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#vb)

Quantum computers do their work with small steps called gates.
A gate is a table of numbers, and a computer program must often build, compare or take apart such tables.
This library does that work for gates on one quantum bit (a qubit) and on two qubits.
Engineers who write control software and compilers for quantum computers use it.
Scientists who test quantum hardware use it too.
Here is one example.
You ask a machine for a gate, and the machine does a slightly different gate.
This library tells you how close the real gate is to the gate that you wanted, as a number between 0 and 1.
It also splits a hard two-qubit gate into simple one-qubit gates and one core part.

You write Python only. A fast core, written in Rust, does the calculation. You do not need to know Rust.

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
Then add this line to your program:

```python
import pyrmathunitary as unitary
```

For more, read the [install guide](https://github.com/ricemath/ricemath-unitary/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-unitary/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-unitary/blob/main/docs/python-notes.md).

## Quick start

This program builds a two-qubit gate and finds its place in the Weyl chamber. It then scores how much two one-qubit gates agree.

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

This program gives an error. The angle is not a number, so the library refuses it.

```python
import pyrmathunitary as unitary

try:
    unitary.rx(float("nan"))
except unitary.InvalidInputError as error:
    print(error.status_name, error.position, error.name, error.reason)
```

Output:

```text
invalid_input 0 theta must be finite
```

## Functions

Each function has an f64 form and an `_f32` form, for example `rx` and `rx_f32`. The `_f32` form takes the same inputs and gives the same kind of result.
Angles and phases are in radians.

- Build gates: [`rx`](#rx), [`ry`](#ry), [`rz`](#rz), [`u3`](#u3), [`canonical_gate`](#canonical_gate) and [`kron`](#kron).
- Change the form of a gate: [`special_unitary`](#special_unitary), [`magic_basis`](#magic_basis), [`from_magic_basis`](#from_magic_basis) and [`symmetric_unitary_eigen`](#symmetric_unitary_eigen).
- Check and compare gates: [`unitarity_defect`](#unitarity_defect), [`trace_overlap`](#trace_overlap), [`process_fidelity`](#process_fidelity), [`average_gate_fidelity`](#average_gate_fidelity), [`average_gate_infidelity`](#average_gate_infidelity), [`frobenius_distance`](#frobenius_distance) and [`phase_invariant_distance`](#phase_invariant_distance).
- Euler angles of a one-qubit gate: [`zyz_angles`](#zyz_angles), [`u3_angles`](#u3_angles) and [`zxz_angles`](#zxz_angles).
- Two-qubit gates: [`weyl_chamber`](#weyl_chamber), [`weyl_coordinates`](#weyl_coordinates), [`makhlin_invariants`](#makhlin_invariants), [`makhlin_from_weyl`](#makhlin_from_weyl), [`kak_decompose`](#kak_decompose) and [`kron_factor`](#kron_factor).
- More gates: [`rxx`](#rxx), [`ryy`](#ryy), [`rzz`](#rzz), [`cphase`](#cphase) and [`fsim`](#fsim).
- More Euler angles of a one-qubit gate: [`xyx_angles`](#xyx_angles), [`xzx_angles`](#xzx_angles), [`yzy_angles`](#yzy_angles), [`zsx_angles`](#zsx_angles) and [`psx_angles`](#psx_angles).
- Measures of a two-qubit gate: [`entangling_power`](#entangling_power), [`entangling_power_from_weyl`](#entangling_power_from_weyl), [`operator_entanglement`](#operator_entanglement), [`operator_entanglement_from_weyl`](#operator_entanglement_from_weyl), [`operator_schmidt_from_weyl`](#operator_schmidt_from_weyl), [`locally_equivalent`](#locally_equivalent), [`is_perfect_entangler`](#is_perfect_entangler), [`cnot_count`](#cnot_count), [`cnot_count_from_weyl`](#cnot_count_from_weyl), [`mirror_weyl_coordinates`](#mirror_weyl_coordinates) and [`mirror_from_weyl`](#mirror_from_weyl).
- Compare canonical gates and one-qubit gates: [`canonical_overlap`](#canonical_overlap), [`canonical_process_fidelity`](#canonical_process_fidelity), [`canonical_average_gate_infidelity`](#canonical_average_gate_infidelity), [`diamond_distance_one_qubit`](#diamond_distance_one_qubit) and [`diamond_distance_from_phases`](#diamond_distance_from_phases).
- Build a gate from three CNOT gates: [`three_cnot_angles`](#three_cnot_angles), [`three_cnot_circuit`](#three_cnot_circuit) and [`synthesize`](#synthesize).

Words to know:

- **Unitary:** a matrix that is a valid gate. The library accepts a small error: each part of the check value must be at most 2^-10 (about 0.001). The text "unitary within 2^-10" means this.
- **Global phase:** an angle that turns the whole gate. It has no effect on what you measure.
- **Weyl chamber:** a small region of space. Each two-qubit gate has a point in it that tells how much the gate entangles the qubits.
- **Magic basis:** a special way to write a two-qubit gate. It makes some work easier.
- **Row-major:** a way to store a matrix in one list. The list holds the first row, then the second row, and so on.

### `rx`

- **In plain words:** Builds the gate that turns one qubit about the X axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `rx(theta: float) -> Mat2`. The `_f32` form is `rx_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `theta` | `float` | radian | The angle of the turn. | Finite (not NaN, not infinite). |

- **Result:** `Mat2`, a 2 by 2 unitary matrix. It is a tuple of two rows of `complex` values.

- **Errors:** `InvalidInputError` (also a `ValueError`) when `theta` is NaN or infinite. Give a finite angle.

- **Example:**

```python
import pyrmathunitary as unitary

m = unitary.rx(1.0)
print(f"{m[0][0]:.4f} {m[0][1]:.4f}")
```

```text
0.8776+0.0000j 0.0000-0.4794j
```

- **Method:** It forms cos(theta/2) and sin(theta/2) and puts them in the matrix of the X turn.

### `ry`

- **In plain words:** Builds the gate that turns one qubit about the Y axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `ry(theta: float) -> Mat2`. The `_f32` form is `ry_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `theta` | `float` | radian | The angle of the turn. | Finite. |

- **Result:** `Mat2`, a 2 by 2 unitary matrix with real entries.

- **Errors:** `InvalidInputError` (also a `ValueError`) when `theta` is NaN or infinite. Give a finite angle.

- **Example:**

```python
import pyrmathunitary as unitary

m = unitary.ry(1.0)
print(f"{m[0][0]:.4f} {m[0][1]:.4f}")
```

```text
0.8776+0.0000j -0.4794+0.0000j
```

- **Method:** It forms cos(theta/2) and sin(theta/2) and puts them in the matrix of the Y turn.

### `rz`

- **In plain words:** Builds the gate that turns one qubit about the Z axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `rz(theta: float) -> Mat2`. The `_f32` form is `rz_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `theta` | `float` | radian | The angle of the turn. | Finite. |

- **Result:** `Mat2`, a 2 by 2 unitary matrix. Only its diagonal has values.

- **Errors:** `InvalidInputError` (also a `ValueError`) when `theta` is NaN or infinite. Give a finite angle.

- **Example:**

```python
import pyrmathunitary as unitary

m = unitary.rz(1.0)
print(f"{m[0][0]:.4f} {m[1][1]:.4f}")
```

```text
0.8776-0.4794j 0.8776+0.4794j
```

- **Method:** It forms cos(theta/2) and sin(theta/2) and puts them on the diagonal as a phase pair.

### `u3`

- **In plain words:** Builds any one-qubit gate from three angles. You need it when a machine takes gates in the form of three angles.

- **Call:** `u3(theta: float, phi: float, lambda_: float) -> Mat2`. The `_f32` form is `u3_f32`. The name `lambda_` has an underscore because `lambda` is a Python keyword.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `theta` | `float` | radian | It sets how far the gate turns. | Finite. |
  | `phi` | `float` | radian | The angle of the first phase. | Finite. |
  | `lambda_` | `float` | radian | The angle of the second phase. | Finite. |

- **Result:** `Mat2`, a 2 by 2 unitary matrix.

- **Errors:** `InvalidInputError` (also a `ValueError`) when one of the three angles is NaN or infinite. Give finite angles.

- **Example:**

```python
import pyrmathunitary as unitary

m = unitary.u3(1.0, 0.5, 0.25)
print(f"{m[0][0]:.4f} {m[1][1]:.4f}")
```

```text
0.8776+0.0000j 0.6421+0.5982j
```

- **Method:** It writes the standard three-angle matrix with cos(theta/2), sin(theta/2) and the two phases.

### `canonical_gate`

- **In plain words:** Builds the core part of a two-qubit gate from three numbers. You need it to make a test gate, or to put back the core part after a KAK decomposition.

- **Call:** `canonical_gate(a: float, b: float, c: float) -> Mat4`. The `_f32` form is `canonical_gate_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `float` | radian | The strength of the XX interaction. | Finite. |
  | `b` | `float` | radian | The strength of the YY interaction. | Finite. |
  | `c` | `float` | radian | The strength of the ZZ interaction. | Finite. |

- **Result:** `Mat4`, a 4 by 4 unitary matrix.

- **Errors:** `InvalidInputError` (also a `ValueError`) when one of the three numbers is NaN or infinite. Give finite numbers.

- **Example:**

```python
import pyrmathunitary as unitary

g = unitary.canonical_gate(0.1, 0.2, 0.3)
print(f"{g[0][0]:.4f}")
```

```text
0.9506+0.2940j
```

- **Method:** It writes the matrix of exp(i (a XX + b YY + c ZZ)) in closed form.

### `kron`

- **In plain words:** Puts two one-qubit gates side by side and gives one two-qubit gate. You need it when two gates act at the same time on two different qubits.

- **Call:** `kron(a: Matrix, b: Matrix) -> Mat4`. The `_f32` form is `kron_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `Matrix` | none | A 2 by 2 matrix. It acts on the first qubit. | Each entry finite. |
  | `b` | `Matrix` | none | A 2 by 2 matrix. It acts on the second qubit. | Each entry finite. |

- **Result:** `Mat4`, the Kronecker product of `a` and `b`. This is a 4 by 4 matrix.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an entry of `a` or `b` is NaN or infinite. Give finite entries. The function does not check that the matrices are unitary. A matrix that is not 2 by 2 raises `ValueError`.

- **Example:**

```python
import pyrmathunitary as unitary

k = unitary.kron(unitary.rx(0.5), unitary.rz(0.5))
print(f"{k[0][0]:.4f}")
```

```text
0.9388-0.2397j
```

- **Method:** It multiplies each entry of `a` by the whole matrix `b`.

### `special_unitary`

- **In plain words:** Removes the global phase of a two-qubit gate, so that its determinant is 1. You need it before work that needs this form. It also cleans a gate that has small rounding errors.

- **Call:** `special_unitary(u: Sequence[Sequence[complex]]) -> tuple[Mat4, float]`. The `_f32` form is `special_unitary_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | 4 by 4 matrix | none | The gate. | Each entry finite. Unitary within 2^-10. |

- **Result:** A pair. The first item is a `Mat4` with determinant 1. The second item is a `float`: the removed phase in radians, between -pi/4 and pi/4.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an entry is NaN or infinite, or when the matrix is not unitary within 2^-10. Fix the matrix. `NoValueError` (also an `ArithmeticError`) when the clean-up does not converge. A matrix that is not 4 by 4 raises `ValueError`.

- **Example:**

```python
import pyrmathunitary as unitary

g = unitary.canonical_gate(0.1, 0.2, 0.3)
matrix, phase = unitary.special_unitary(g)
print(f"{abs(phase):.6f}")
```

```text
0.000000
```

- **Method:** It cleans the matrix with a repeated step and then divides by the fourth root of its determinant.

### `magic_basis`

- **In plain words:** Writes a two-qubit gate in the magic basis. You need it when you study how much a gate entangles the qubits.

- **Call:** `magic_basis(u: Sequence[Sequence[complex]]) -> Mat4`. The `_f32` form is `magic_basis_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | 4 by 4 matrix | none | The gate. | Each entry finite. It does not need to be unitary. |

- **Result:** `Mat4`, the same gate in the magic basis.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an entry of `u` is NaN or infinite. Give finite entries.

- **Example:**

```python
import pyrmathunitary as unitary

y = unitary.magic_basis(unitary.canonical_gate(0.1, 0.2, 0.3))
print(f"{y[0][0]:.4f} {y[1][1]:.4f}")
```

```text
0.9801+0.1987j 1.0000+0.0000j
```

- **Method:** It multiplies by the fixed change-of-basis matrix on the left and its inverse on the right.

### `from_magic_basis`

- **In plain words:** Takes a gate that is written in the magic basis and gives it back in the usual basis. You need it to undo `magic_basis`.

- **Call:** `from_magic_basis(y: Sequence[Sequence[complex]]) -> Mat4`. The `_f32` form is `from_magic_basis_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `y` | 4 by 4 matrix | none | A gate in the magic basis. | Each entry finite. |

- **Result:** `Mat4`, the gate in the usual basis.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an entry of `y` is NaN or infinite. Give finite entries.

- **Example:**

```python
import pyrmathunitary as unitary

g = unitary.canonical_gate(0.1, 0.2, 0.3)
back = unitary.from_magic_basis(unitary.magic_basis(g))
print(abs(back[0][0] - g[0][0]) < 1e-12)
```

```text
True
```

- **Method:** It multiplies by the inverse of the change-of-basis matrix on the left and the matrix itself on the right.

### `symmetric_unitary_eigen`

- **In plain words:** Finds the hidden phases of a symmetric two-qubit matrix. You need it as a step to find the Weyl chamber point of a gate.

- **Call:** `symmetric_unitary_eigen(m: Sequence[Sequence[complex]]) -> SymmetricEigen`. The `_f32` form is `symmetric_unitary_eigen_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `m` | 4 by 4 matrix | none | A symmetric unitary matrix. | Each entry finite. Unitary within 2^-10. Each pair of mirror entries differs by at most 2^-10. |

- **Result:** `SymmetricEigen`, a frozen dataclass with two fields. `phases` is a tuple of four angles in radians, from small to large, between -pi and pi. `o` is a real 4 by 4 matrix (a tuple of rows) whose columns are the matching directions.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when it is not symmetric within 2^-10. Fix the matrix. `NoValueError` (also an `ArithmeticError`) when the method does not converge.

- **Example:**

```python
import pyrmathunitary as unitary

y = unitary.magic_basis(unitary.canonical_gate(0.1, 0.2, 0.3))
e = unitary.symmetric_unitary_eigen(y)
print(" ".join(f"{v:.6f}" for v in e.phases))
```

```text
-0.600000 0.000000 0.200000 0.400000
```

- **Method:** It runs a joint Jacobi method on the real part and the imaginary part at the same time.

### `unitarity_defect`

- **In plain words:** Tells you how far a matrix is from a valid gate. You need it to see if a matrix is good enough before you use it.

- **Call:** `unitarity_defect(d: int, u: Sequence[complex]) -> float`. The `_f32` form is `unitarity_defect_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | The side of the matrix. It is not the number of qubits. | 1 to 16. |
  | `u` | list of `complex` | none | The matrix, d times d numbers, row-major. | Each entry finite. |

- **Result:** `float`, with no unit. 0 means the matrix is exactly unitary. The other functions accept a matrix when the number is at most 2^-10.

- **Errors:** `InvalidInputError` (also a `ValueError`) when `d` is 0 or more than 16, when the length of `u` is not d times d, or when an entry is NaN or infinite. Correct `d`, the length or the entries.

- **Example:**

```python
import pyrmathunitary as unitary

print(f"{unitary.unitarity_defect(2, [1, 0, 0, 1.001]):.6f}")
```

```text
0.002001
```

- **Method:** It finds the largest real or imaginary part of the matrix (U-dagger times U) minus the identity.

### `trace_overlap`

- **In plain words:** Gives one complex number that tells how much two gates agree. You need it as a base for the other scores.

- **Call:** `trace_overlap(d: int, u: Sequence[complex], v: Sequence[complex]) -> complex`. The `_f32` form is `trace_overlap_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | The side of the matrices. | 1 to 16. |
  | `u` | list of `complex` | none | The first gate, d times d numbers, row-major. | Unitary within 2^-10. |
  | `v` | list of `complex` | none | The second gate, in the same form. | Unitary within 2^-10. |

- **Result:** `complex`, with no unit. Its size is between 0 and d. The size is d when the gates are the same up to a global phase.

- **Errors:** `InvalidInputError` (also a `ValueError`) when `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the input that the message names.

- **Example:**

```python
import pyrmathunitary as unitary

x = unitary.rx(0.5)
y = unitary.ry(0.5)
t = unitary.trace_overlap(2, x[0] + x[1], y[0] + y[1])
print(f"{t.real:.6f} {t.imag:.6f}")
```

```text
1.877583 0.000000
```

- **Method:** It sums the diagonal of (U-dagger times V).

### `process_fidelity`

- **In plain words:** Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1. You need it to rate a gate that a machine did.

- **Call:** `process_fidelity(d: int, u: Sequence[complex], v: Sequence[complex]) -> float`. The `_f32` form is `process_fidelity_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | The side of the matrices. It is not the number of qubits. | 1 to 16. |
  | `u` | list of `complex` | none | The wanted gate, d times d numbers, row-major. | Unitary within 2^-10. |
  | `v` | list of `complex` | none | The real gate, in the same form. | Unitary within 2^-10. |

- **Result:** `float`, from 0 to 1, with no unit. 1 means the gates are the same up to a global phase.

- **Errors:** `InvalidInputError` (also a `ValueError`) when `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the input that the message names.

- **Example:**

```python
import pyrmathunitary as unitary

x = unitary.rx(0.5)
y = unitary.ry(0.5)
print(f"{unitary.process_fidelity(2, x[0] + x[1], y[0] + y[1]):.6f}")
```

```text
0.881329
```

- **Method:** It squares the size of the trace overlap and divides by d squared.

### `average_gate_fidelity`

- **In plain words:** Gives the average score of a real gate over all input states. You need it when a paper or a machine report uses this score.

- **Call:** `average_gate_fidelity(d: int, u: Sequence[complex], v: Sequence[complex]) -> float`. The `_f32` form is `average_gate_fidelity_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | The side of the matrices. It is not the number of qubits. | 1 to 16. |
  | `u` | list of `complex` | none | The wanted gate, d times d numbers, row-major. | Unitary within 2^-10. |
  | `v` | list of `complex` | none | The real gate, in the same form. | Unitary within 2^-10. |

- **Result:** `float`, from 0 to 1, with no unit. 1 means the gates are the same up to a global phase.

- **Errors:** `InvalidInputError` (also a `ValueError`) when `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the input that the message names.

- **Example:**

```python
import pyrmathunitary as unitary

x = unitary.rx(0.5)
y = unitary.ry(0.5)
print(f"{unitary.average_gate_fidelity(2, x[0] + x[1], y[0] + y[1]):.6f}")
```

```text
0.920886
```

- **Method:** It uses the formula (d times the process fidelity plus 1) divided by (d plus 1).

### `average_gate_infidelity`

- **In plain words:** Gives the size of the error of a real gate, as a number near 0 when the gate is good. You need it for small errors, where a fidelity near 1 loses digits.

- **Call:** `average_gate_infidelity(d: int, u: Sequence[complex], v: Sequence[complex]) -> float`. The `_f32` form is `average_gate_infidelity_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | The side of the matrices. It is not the number of qubits. | 1 to 16. |
  | `u` | list of `complex` | none | The wanted gate, d times d numbers, row-major. | Unitary within 2^-10. |
  | `v` | list of `complex` | none | The real gate, in the same form. | Unitary within 2^-10. |

- **Result:** `float`, from 0 to 1, with no unit. 0 means the gates are the same up to a global phase.

- **Errors:** `InvalidInputError` (also a `ValueError`) when `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the input that the message names.

- **Example:**

```python
import pyrmathunitary as unitary

x = unitary.rx(0.5)
y = unitary.ry(0.5)
print(f"{unitary.average_gate_infidelity(2, x[0] + x[1], y[0] + y[1]):.6f}")
```

```text
0.079114
```

- **Method:** It computes 1 minus the average gate fidelity in a way that keeps the digits when the error is small.

### `frobenius_distance`

- **In plain words:** Tells you how far apart two gates are, as a plain distance. A global phase counts as a difference. You need it when the phase matters.

- **Call:** `frobenius_distance(d: int, u: Sequence[complex], v: Sequence[complex]) -> float`. The `_f32` form is `frobenius_distance_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | The side of the matrices. | 1 to 16. |
  | `u` | list of `complex` | none | The first gate, d times d numbers, row-major. | Unitary within 2^-10. |
  | `v` | list of `complex` | none | The second gate, in the same form. | Unitary within 2^-10. |

- **Result:** `float`, with no unit, 0 or more. It is 0 only when the matrices are equal.

- **Errors:** `InvalidInputError` (also a `ValueError`) when `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the input that the message names.

- **Example:**

```python
import pyrmathunitary as unitary

x = unitary.rx(0.5)
y = unitary.ry(0.5)
print(f"{unitary.frobenius_distance(2, x[0] + x[1], y[0] + y[1]):.6f}")
```

```text
0.494808
```

- **Method:** It takes the square root of the sum of the squared sizes of the entries of U minus V.

### `phase_invariant_distance`

- **In plain words:** Tells you how far apart two gates are, and it ignores the global phase. You need it when two gates that differ only by a global phase are the same for you.

- **Call:** `phase_invariant_distance(d: int, u: Sequence[complex], v: Sequence[complex]) -> float`. The `_f32` form is `phase_invariant_distance_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `int` | none | The side of the matrices. | 1 to 16. |
  | `u` | list of `complex` | none | The first gate, d times d numbers, row-major. | Unitary within 2^-10. |
  | `v` | list of `complex` | none | The second gate, in the same form. | Unitary within 2^-10. |

- **Result:** `float`, with no unit, 0 or more. It is 0 when the gates are the same up to a global phase.

- **Errors:** `InvalidInputError` (also a `ValueError`) when `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the input that the message names.

- **Example:**

```python
import pyrmathunitary as unitary

x = unitary.rx(0.5)
y = unitary.ry(0.5)
print(f"{unitary.phase_invariant_distance(2, x[0] + x[1], y[0] + y[1]):.6f}")
```

```text
0.494808
```

- **Method:** It computes the square root of 2 times (d minus the size of the trace overlap) in a way that keeps the digits near 0.

### `zyz_angles`

- **In plain words:** Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. You need it when a machine can do only these turns.

- **Call:** `zyz_angles(u: Matrix) -> EulerAngles`. The `_f32` form is `zyz_angles_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | 2 by 2 matrix | none | The gate. | Each entry finite. Unitary within 2^-10. |

- **Result:** `EulerAngles`, a frozen dataclass with four fields in radians: `theta` from 0 to pi; `phi`, `lambda_` and `phase` from -pi (not included) to pi. The `phase` field is the global phase. The three functions `zyz_angles`, `u3_angles` and `zxz_angles` all give this class.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an entry is NaN or infinite, or when the matrix is not unitary within 2^-10. Fix the matrix. A matrix that is not 2 by 2 raises `ValueError`.

- **Example:**

```python
import pyrmathunitary as unitary

a = unitary.zyz_angles(unitary.rx(0.5))
print(f"{a.theta:.6f} {a.phi:.6f} {a.lambda_:.6f} {a.phase:.6f}")
```

```text
0.500000 -1.570796 1.570796 0.000000
```

- **Method:** It removes the global phase with the determinant and reads the angles from the entries.

### `u3_angles`

- **In plain words:** Gives the three angles that you need for the `u3` gate to make the same gate. You need it when a machine takes gates as `u3`.

- **Call:** `u3_angles(u: Matrix) -> EulerAngles`. The `_f32` form is `u3_angles_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | 2 by 2 matrix | none | The gate. | Each entry finite. Unitary within 2^-10. |

- **Result:** `EulerAngles` in radians. `theta`, `phi` and `lambda_` go into `u3`. `phase` is the global phase that is left.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an entry is NaN or infinite, or when the matrix is not unitary within 2^-10. Fix the matrix.

- **Example:**

```python
import pyrmathunitary as unitary

a = unitary.u3_angles(unitary.rx(0.5))
print(f"{a.theta:.6f} {a.phi:.6f} {a.lambda_:.6f} {a.phase:.6f}")
```

```text
0.500000 -1.570796 1.570796 0.000000
```

- **Method:** It takes the Z-Y-Z angles and moves a part of the phase into the global phase.

### `zxz_angles`

- **In plain words:** Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. You need it when a machine can do only these turns.

- **Call:** `zxz_angles(u: Matrix) -> EulerAngles`. The `_f32` form is `zxz_angles_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | 2 by 2 matrix | none | The gate. | Each entry finite. Unitary within 2^-10. |

- **Result:** `EulerAngles` in radians: `theta`, `phi`, `lambda_` and `phase`.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an entry is NaN or infinite, or when the matrix is not unitary within 2^-10. Fix the matrix.

- **Example:**

```python
import pyrmathunitary as unitary

a = unitary.zxz_angles(unitary.rx(0.5))
print(f"{a.theta:.6f} {a.phi:.6f} {a.lambda_:.6f} {a.phase:.6f}")
```

```text
0.500000 0.000000 0.000000 0.000000
```

- **Method:** It uses the Z-Y-Z split and moves the axis of the middle turn from Y to X.

### `weyl_chamber`

- **In plain words:** Moves four phases into the Weyl chamber and gives the three coordinates of the gate. You need it when you already have the phases and want the coordinates.

- **Call:** `weyl_chamber(phases: Sequence[float]) -> ChamberReduction`. The `_f32` form is `weyl_chamber_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `phases` | sequence of four `float` | radian | The four phases, in any order. | Each finite. Half of their sum is within 2^-10 of a multiple of pi. |

- **Result:** `ChamberReduction`, a frozen dataclass. `c` is the tuple of the three coordinates (largest first, in radians). `moves` is a tuple of `ChamberMove` steps, and `count` is the number of steps. Each `ChamberMove` has `kind` (a `MoveKind`), and the two indices `a` and `b`. `theta` and `raw` are middle values of the work, as tuples of floats.

- **Errors:** `InvalidInputError` (also a `ValueError`) when a phase is NaN or infinite, or when half of the sum is not within 2^-10 of a multiple of pi. Correct the phases.

- **Example:**

```python
import pyrmathunitary as unitary

r = unitary.weyl_chamber([0.3, 0.1, -0.1, -0.3])
print(f"{r.c[0]:.6f} {r.c[1]:.6f} {r.count}")
```

```text
0.100000 0.050000 1
```

- **Method:** It applies a short list of steps that fold the point into the chamber.

### `weyl_coordinates`

- **In plain words:** Tells where a two-qubit gate is in the Weyl chamber. You need it to know how much the gate entangles the qubits, or to see if two gates are the same up to one-qubit gates.

- **Call:** `weyl_coordinates(u: Sequence[Sequence[complex]]) -> tuple[float, float, float]`. The `_f32` form is `weyl_coordinates_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | 4 by 4 matrix | none | The gate. | Each entry finite. Unitary within 2^-10. |

- **Result:** A tuple of three floats in radians, `c0`, `c1` and `c2`, with c0 at most pi/4, c0 at least c1, and c1 at least the size of c2. The identity gives 0, 0, 0.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an entry is NaN or infinite, or when the matrix is not unitary within 2^-10. Fix the matrix. `NoValueError` (also an `ArithmeticError`) when a step does not converge.

- **Example:**

```python
import pyrmathunitary as unitary

c = unitary.weyl_coordinates(unitary.canonical_gate(0.1, 0.2, 0.3))
print(f"{c[0]:.6f} {c[1]:.6f} {c[2]:.6f}")
```

```text
0.300000 0.200000 0.100000
```

- **Method:** It removes the global phase, changes to the magic basis, finds the phases of the matrix and folds them into the chamber.

### `makhlin_invariants`

- **In plain words:** Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference. You need it to test if two two-qubit gates are of the same kind.

- **Call:** `makhlin_invariants(u: Sequence[Sequence[complex]]) -> tuple[float, float, float]`. The `_f32` form is `makhlin_invariants_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | 4 by 4 matrix | none | The gate. | Each entry finite. Unitary within 2^-10. |

- **Result:** A tuple of three floats with no unit: the real part of G1, the imaginary part of G1 and G2. The identity gives 1, 0, 3.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an entry is NaN or infinite, or when the matrix is not unitary within 2^-10. Fix the matrix.

- **Example:**

```python
import pyrmathunitary as unitary

m = unitary.makhlin_invariants(unitary.canonical_gate(0.1, 0.2, 0.3))
print(f"{m[0]:.6f} {m[1]:.6f} {m[2]:.6f}")
```

```text
0.553163 0.065092 1.980125
```

- **Method:** It forms the matrix in the magic basis and takes two traces of its symmetric product.

### `makhlin_from_weyl`

- **In plain words:** Turns the three Weyl coordinates of a gate into its three Makhlin numbers. You need it when you have the coordinates and not the matrix.

- **Call:** `makhlin_from_weyl(c: Sequence[float]) -> tuple[float, float, float]`. The `_f32` form is `makhlin_from_weyl_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | sequence of three `float` | radian | The Weyl coordinates. | Each finite. |

- **Result:** A tuple of three floats with no unit: the real part of G1, the imaginary part of G1 and G2.

- **Errors:** `InvalidInputError` (also a `ValueError`) when one of the three numbers is NaN or infinite. Give finite numbers.

- **Example:**

```python
import pyrmathunitary as unitary

m = unitary.makhlin_from_weyl([0.3, 0.2, 0.1])
print(f"{m[0]:.6f} {m[1]:.6f} {m[2]:.6f}")
```

```text
0.553163 0.065092 1.980125
```

- **Method:** It puts the coordinates in the closed formulas for G1 and G2.

### `kak_decompose`

- **In plain words:** Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. You need it to build a two-qubit gate from the simple parts that a machine can do.

- **Call:** `kak_decompose(u: Sequence[Sequence[complex]]) -> KakDecomposition`. The `_f32` form is `kak_decompose_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | 4 by 4 matrix | none | The gate. | Each entry finite. Unitary within 2^-10. |

- **Result:** `KakDecomposition`, a frozen dataclass with the fields `phase` (the global phase in radians, from -pi, not included, to pi), `a0`, `a1`, `b0` and `b1` (four `Mat2` matrices) and `c` (the three coordinates of the core part).

- **Errors:** `InvalidInputError` (also a `ValueError`) when an entry is NaN or infinite, or when the matrix is not unitary within 2^-10. Fix the matrix. `NoValueError` (also an `ArithmeticError`) when a step does not converge.

- **Example:**

```python
import pyrmathunitary as unitary

k = unitary.kak_decompose(unitary.canonical_gate(0.1, 0.2, 0.3))
print(f"{abs(k.phase):.6f} {k.c[0]:.6f} {k.c[1]:.6f} {k.c[2]:.6f}")
```

```text
0.000000 0.300000 0.200000 0.100000
```

- **Method:** It removes the global phase, finds the Weyl coordinates and then solves for the one-qubit gates on each side.

### `kron_factor`

- **In plain words:** Splits a two-qubit gate that does not entangle into its two one-qubit gates. You need it to find what each qubit does alone.

- **Call:** `kron_factor(u: Sequence[Sequence[complex]]) -> LocalFactors`. The `_f32` form is `kron_factor_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | 4 by 4 matrix | none | The gate. | Each entry finite. Unitary within 2^-10. It must be a product of two one-qubit gates. |

- **Result:** `LocalFactors`, a frozen dataclass with the fields `phase` (the global phase in radians), `a` (a `Mat2` for the first qubit) and `b` (a `Mat2` for the second qubit). The pair (-a, -b) is also correct.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an entry is NaN or infinite, or when the matrix is not unitary within 2^-10. Fix the matrix. `NoValueError` (also an `ArithmeticError`) when the gate is not a product of two one-qubit gates (for example the CNOT gate), or when a step does not converge. Use `kak_decompose` for such a gate.

- **Example:**

```python
import pyrmathunitary as unitary

f = unitary.kron_factor(unitary.kron(unitary.rx(0.5), unitary.rz(0.5)))
print(f"{abs(f.phase):.6f} {f.a[0][0].real:.6f}")
```

```text
0.000000 0.968912
```

- **Method:** It picks the largest block of the matrix, reads one factor from it and then finds the other factor.

### `rxx`

- **In plain words:** Builds the two-qubit gate that turns both qubits about the X axis together. You need it for Ising-type interactions.

- **Call:** `rxx(theta: float) -> Mat4`. The `_f32` form is `rxx_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `theta` | `float` | radian | The rotation angle. | Finite. |

- **Result:** A `Mat4`, the 4 x 4 gate `exp(-i theta XX / 2)` as row tuples of `complex`.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an angle is NaN or infinite. Correct the angle.

- **Example:**

```python
import pyrmathunitary as unitary

m = unitary.rxx(0.5)
print(f"{m[0][0]:.6f} {m[0][3]:.6f}")
```

```text
0.968912+0.000000j 0.000000-0.247404j
```

- **Method:** It writes the cosine and sine of half the angle into the matrix.

### `ryy`

- **In plain words:** Builds the two-qubit gate that turns both qubits about the Y axis together.

- **Call:** `ryy(theta: float) -> Mat4`. The `_f32` form is `ryy_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `theta` | `float` | radian | The rotation angle. | Finite. |

- **Result:** A `Mat4`, the 4 x 4 gate `exp(-i theta YY / 2)`.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an angle is NaN or infinite. Correct the angle.

- **Example:**

```python
import pyrmathunitary as unitary

m = unitary.ryy(0.5)
print(f"{m[0][0]:.6f} {m[0][3]:.6f}")
```

```text
0.968912+0.000000j 0.000000+0.247404j
```

- **Method:** It writes the cosine and sine of half the angle into the matrix.

### `rzz`

- **In plain words:** Builds the two-qubit gate that turns both qubits about the Z axis together.

- **Call:** `rzz(theta: float) -> Mat4`. The `_f32` form is `rzz_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `theta` | `float` | radian | The rotation angle. | Finite. |

- **Result:** A `Mat4`, the diagonal 4 x 4 gate `exp(-i theta ZZ / 2)`.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an angle is NaN or infinite. Correct the angle.

- **Example:**

```python
import pyrmathunitary as unitary

m = unitary.rzz(0.5)
print(f"{m[0][0]:.6f} {m[1][1]:.6f}")
```

```text
0.968912-0.247404j 0.968912+0.247404j
```

- **Method:** It writes the four diagonal phases.

### `cphase`

- **In plain words:** Builds the controlled phase gate. It adds a phase only when both qubits are 1; with phi = pi it is the CZ gate.

- **Call:** `cphase(phi: float) -> Mat4`. The `_f32` form is `cphase_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `phi` | `float` | radian | The phase. | Finite. |

- **Result:** A `Mat4`, the diagonal gate `diag(1, 1, 1, exp(i phi))`.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an angle is NaN or infinite. Correct the angle.

- **Example:**

```python
import pyrmathunitary as unitary

m = unitary.cphase(3.141592653589793)
print(f"{m[3][3].real:.6f} {m[0][0].real:.6f}")
```

```text
-1.000000 1.000000
```

- **Method:** It writes the phase into the last diagonal entry.

### `fsim`

- **In plain words:** Builds the fSim gate of superconducting devices. It swaps the middle two states with a phase and adds a phase to state 11.

- **Call:** `fsim(theta: float, phi: float) -> Mat4`. The `_f32` form is `fsim_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `theta` | `float` | radian | The exchange angle. | Finite. |
  | `phi` | `float` | radian | The conditional phase. | Finite. |

- **Result:** A `Mat4` with rows `[1,0,0,0]`, `[0,cos theta,-i sin theta,0]`, `[0,-i sin theta,cos theta,0]`, `[0,0,0,exp(-i phi)]`.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an angle is NaN or infinite. Correct the angle.

- **Example:**

```python
import pyrmathunitary as unitary

m = unitary.fsim(-1.5707963267948966, 0.0)
print(f"{m[1][2].imag:.6f} {m[1][1].real:.6f}")
```

```text
1.000000 0.000000
```

- **Method:** It writes the cosine, the sine and the phase into the matrix.

### `xyx_angles`

- **In plain words:** Finds the three angles of an X, Y, X turn sequence that give a one-qubit gate.

- **Call:** `xyx_angles(u: Mat2) -> EulerAngles`. The `_f32` form is `xyx_angles_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | 2 x 2 matrix of `complex` | none | The one-qubit gate. | Unitary within 2^-10. |

- **Result:** `EulerAngles`, a frozen dataclass with `theta`, `phi`, `lambda_` and `phase`, all in radians: `lambda_`, `theta`, `phi`: `u = exp(i phase) Rx(phi) Ry(theta) Rx(lambda_)`.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an entry is NaN or infinite, or the gate is not unitary within 2^-10. Correct the matrix.

- **Example:**

```python
import pyrmathunitary as unitary

a = unitary.rx(0.8)
e = unitary.xyx_angles(a)
print(f"{e.theta:.6f} {e.phi:.6f} {e.lambda_:.6f} {e.phase:.6f}")
```

```text
0.000000 0.400000 0.400000 0.000000
```

- **Method:** It maps the gate to the Z, X, Z case with a fixed basis change.

### `xzx_angles`

- **In plain words:** Finds the three angles of an X, Z, X turn sequence that give a one-qubit gate.

- **Call:** `xzx_angles(u: Mat2) -> EulerAngles`. The `_f32` form is `xzx_angles_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | 2 x 2 matrix of `complex` | none | The one-qubit gate. | Unitary within 2^-10. |

- **Result:** `EulerAngles`, a frozen dataclass with `theta`, `phi`, `lambda_` and `phase`, all in radians: `u = exp(i phase) Rx(phi) Rz(theta) Rx(lambda_)`.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an entry is NaN or infinite, or the gate is not unitary within 2^-10. Correct the matrix.

- **Example:**

```python
import pyrmathunitary as unitary

a = unitary.rx(0.8)
e = unitary.xzx_angles(a)
print(f"{e.theta:.6f} {e.phi:.6f} {e.lambda_:.6f} {e.phase:.6f}")
```

```text
0.000000 0.400000 0.400000 0.000000
```

- **Method:** It maps the gate to the Z, X, Z case with a fixed basis change.

### `yzy_angles`

- **In plain words:** Finds the three angles of a Y, Z, Y turn sequence that give a one-qubit gate.

- **Call:** `yzy_angles(u: Mat2) -> EulerAngles`. The `_f32` form is `yzy_angles_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | 2 x 2 matrix of `complex` | none | The one-qubit gate. | Unitary within 2^-10. |

- **Result:** `EulerAngles`, a frozen dataclass with `theta`, `phi`, `lambda_` and `phase`, all in radians: `u = exp(i phase) Ry(phi) Rz(theta) Ry(lambda_)`.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an entry is NaN or infinite, or the gate is not unitary within 2^-10. Correct the matrix.

- **Example:**

```python
import pyrmathunitary as unitary

a = unitary.ry(0.8)
e = unitary.yzy_angles(a)
print(f"{e.theta:.6f} {e.phi:.6f} {e.lambda_:.6f} {e.phase:.6f}")
```

```text
0.000000 0.400000 0.400000 0.000000
```

- **Method:** It maps the gate to the Z, X, Z case with a fixed basis change.

### `zsx_angles`

- **In plain words:** Finds the angles that write a one-qubit gate with Rz and SX, for hardware that has the square root of X as basic gate.

- **Call:** `zsx_angles(u: Mat2) -> tuple[float, float, float, float]`. The `_f32` form is `zsx_angles_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | 2 x 2 matrix of `complex` | none | The one-qubit gate. | Unitary within 2^-10. |

- **Result:** A tuple `(a2, a1, a0, phase)` in radians for `Rz(a2) SX Rz(a1) SX Rz(a0)`. The angles are in (-pi, pi].

- **Errors:** `InvalidInputError` (also a `ValueError`) when an entry is NaN or infinite, or the gate is not unitary within 2^-10. Correct the matrix.

- **Example:**

```python
import pyrmathunitary as unitary

print(", ".join(f"{x:.6f}" for x in unitary.zsx_angles(unitary.rx(0.5))))
```

```text
1.570796, -2.641593, 1.570796, -1.570796
```

- **Method:** It writes the gate as five factors.

### `psx_angles`

- **In plain words:** Finds the angles that write a one-qubit gate with phase gates and SX, for hardware that has the square root of X as basic gate.

- **Call:** `psx_angles(u: Mat2) -> tuple[float, float, float, float]`. The `_f32` form is `psx_angles_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | 2 x 2 matrix of `complex` | none | The one-qubit gate. | Unitary within 2^-10. |

- **Result:** A tuple `(a2, a1, a0, phase)` in radians for `P(a2) SX P(a1) SX P(a0)`. The angles are in (-pi, pi].

- **Errors:** `InvalidInputError` (also a `ValueError`) when an entry is NaN or infinite, or the gate is not unitary within 2^-10. Correct the matrix.

- **Example:**

```python
import pyrmathunitary as unitary

print(", ".join(f"{x:.6f}" for x in unitary.psx_angles(unitary.rx(0.5))))
```

```text
1.570796, -2.641593, 1.570796, -1.820796
```

- **Method:** It writes the gate as five factors with phase gates.

### `entangling_power`

- **In plain words:** Tells how strongly a two-qubit gate entangles product states. It is 0 for a local gate.

- **Call:** `entangling_power(u: Sequence[Sequence[complex]]) -> float`. The `_f32` form is `entangling_power_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | 4 x 4 matrix of `complex` | none | The two-qubit gate, row-major, basis order 2 q0 + q1. | Unitary within 2^-10. |

- **Result:** A `float`, dimensionless, from 0 up.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an entry is NaN or infinite, or the gate is not unitary within 2^-10. Correct the matrix.

- **Example:**

```python
import pyrmathunitary as unitary

print(
    f"{unitary.entangling_power(unitary.canonical_gate(0.7853981633974483, 0.0, 0.0)):.6f}"
)
```

```text
0.222222
```

- **Method:** It uses the Makhlin invariants of the gate.

### `entangling_power_from_weyl`

- **In plain words:** Gives the entangling power from the three Weyl coordinates, without a matrix.

- **Call:** `entangling_power_from_weyl(c: Sequence[float]) -> float`. The `_f32` form is `entangling_power_from_weyl_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | sequence of three `float` | radian | The canonical coordinates. | Each finite. |

- **Result:** A `float`, dimensionless, from 0 up.

- **Errors:** `InvalidInputError` (also a `ValueError`) when a coordinate is NaN or infinite. Correct the coordinates.

- **Example:**

```python
import pyrmathunitary as unitary

print(f"{unitary.entangling_power_from_weyl([0.7853981633974483, 0.0, 0.0]):.6f}")
```

```text
0.222222
```

- **Method:** It uses a closed form of the coordinates.

### `operator_entanglement`

- **In plain words:** Gives the operator entanglement (linear entropy) of a two-qubit gate. It does not change under local gates.

- **Call:** `operator_entanglement(u: Sequence[Sequence[complex]]) -> float`. The `_f32` form is `operator_entanglement_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | 4 x 4 matrix of `complex` | none | The two-qubit gate, row-major, basis order 2 q0 + q1. | Unitary within 2^-10. |

- **Result:** A `float`, dimensionless, from 0 up.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an entry is NaN or infinite, or the gate is not unitary within 2^-10. Correct the matrix. `NoValueError` (also an `ArithmeticError`) when the internal iteration does not converge.

- **Example:**

```python
import pyrmathunitary as unitary

print(
    f"{unitary.operator_entanglement(unitary.canonical_gate(0.7853981633974483, 0.0, 0.0)):.6f}"
)
```

```text
0.500000
```

- **Method:** It reshuffles the matrix and takes the linear entropy of the polar factor.

### `operator_entanglement_from_weyl`

- **In plain words:** Gives the operator entanglement from the three Weyl coordinates.

- **Call:** `operator_entanglement_from_weyl(c: Sequence[float]) -> float`. The `_f32` form is `operator_entanglement_from_weyl_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | sequence of three `float` | radian | The canonical coordinates. | Each finite. |

- **Result:** A `float`, dimensionless, from 0 up.

- **Errors:** `InvalidInputError` (also a `ValueError`) when a coordinate is NaN or infinite. Correct the coordinates.

- **Example:**

```python
import pyrmathunitary as unitary

print(f"{unitary.operator_entanglement_from_weyl([0.7853981633974483, 0.0, 0.0]):.6f}")
```

```text
0.500000
```

- **Method:** It takes the linear entropy of the squared Schmidt coefficients.

### `operator_schmidt_from_weyl`

- **In plain words:** Gives the four operator Schmidt coefficients of a canonical gate.

- **Call:** `operator_schmidt_from_weyl(c: Sequence[float]) -> tuple[float, float, float, float]`. The `_f32` form is `operator_schmidt_from_weyl_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | sequence of three `float` | radian | The canonical coordinates. | Each finite. |

- **Result:** A tuple of four `float`, largest first. They are not negative and their squares sum to 1.

- **Errors:** `InvalidInputError` (also a `ValueError`) when a coordinate is NaN or infinite. Correct the coordinates.

- **Example:**

```python
import pyrmathunitary as unitary

print(
    ", ".join(
        f"{x:.6f}"
        for x in unitary.operator_schmidt_from_weyl([0.7853981633974483, 0.0, 0.0])
    )
)
```

```text
0.707107, 0.707107, 0.000000, 0.000000
```

- **Method:** It expands the three commuting Pauli factors.

### `locally_equivalent`

- **In plain words:** Tells if two two-qubit gates differ only by one-qubit gates and a global phase.

- **Call:** `locally_equivalent(u: Sequence[Sequence[complex]], v: Sequence[Sequence[complex]], tol: float) -> bool`. The `_f32` form is `locally_equivalent_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | 4 x 4 matrix of `complex` | none | The first gate. | Unitary within 2^-10. |
  | `v` | 4 x 4 matrix of `complex` | none | The second gate. | Unitary within 2^-10. |
  | `tol` | `float` | none | The absolute tolerance for the invariants. | Finite and not negative. |

- **Result:** A `bool`: `True` when the Makhlin invariants agree within `tol`.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an entry is NaN or infinite, or the gate is not unitary within 2^-10. Correct the matrix. Also when `tol` is negative or NaN.

- **Example:**

```python
import pyrmathunitary as unitary

g = unitary.canonical_gate(0.7853981633974483, 0.0, 0.0)
print(unitary.locally_equivalent(g, g, 1e-9))
```

```text
True
```

- **Method:** It compares the Makhlin invariants.

### `mirror_from_weyl`

- **In plain words:** Gives the coordinates of the gate that you get when a SWAP follows the gate.

- **Call:** `mirror_from_weyl(c: Sequence[float]) -> tuple[float, float, float]`. The `_f32` form is `mirror_from_weyl_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | sequence of three `float` | radian | The Weyl chamber coordinates, largest first. | Each finite. In the Weyl chamber. |

- **Result:** A tuple of three coordinates in radians.

- **Errors:** `InvalidInputError` (also a `ValueError`) when a coordinate is NaN or infinite or is outside the Weyl chamber. Correct the coordinates.

- **Example:**

```python
import pyrmathunitary as unitary

print(", ".join(f"{x:.6f}" for x in unitary.mirror_from_weyl([0.0, 0.0, 0.0])))
```

```text
0.785398, 0.785398, 0.785398
```

- **Method:** It applies the known SWAP map to the coordinates.

### `mirror_weyl_coordinates`

- **In plain words:** Gives the Weyl coordinates of a gate followed by a SWAP.

- **Call:** `mirror_weyl_coordinates(u: Sequence[Sequence[complex]]) -> tuple[float, float, float]`. The `_f32` form is `mirror_weyl_coordinates_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | 4 x 4 matrix of `complex` | none | The two-qubit gate, row-major, basis order 2 q0 + q1. | Unitary within 2^-10. |

- **Result:** A tuple of three coordinates in radians.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an entry is NaN or infinite, or the gate is not unitary within 2^-10. Correct the matrix.

- **Example:**

```python
import pyrmathunitary as unitary

print(
    ", ".join(
        f"{x:.6f}"
        for x in unitary.mirror_weyl_coordinates(
            unitary.canonical_gate(0.7853981633974483, 0.0, 0.0)
        )
    )
)
```

```text
0.785398, 0.785398, 0.000000
```

- **Method:** It finds the coordinates of the gate and maps them.

### `cnot_count_from_weyl`

- **In plain words:** Gives the least number of CNOT gates that make a gate of these Weyl coordinates.

- **Call:** `cnot_count_from_weyl(c: Sequence[float], tol: float) -> int`. The `_f32` form is `cnot_count_from_weyl_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | sequence of three `float` | radian | The Weyl chamber coordinates, largest first. | Each finite. In the Weyl chamber. |
  | `tol` | `float` | radian | How far a coordinate may be from an exact value. | Finite and not negative. |

- **Result:** An `int`: 0, 1, 2 or 3.

- **Errors:** `InvalidInputError` (also a `ValueError`) when a coordinate is NaN or infinite or is outside the Weyl chamber. Correct the coordinates. Also when `tol` is negative or NaN.

- **Example:**

```python
import pyrmathunitary as unitary

print(unitary.cnot_count_from_weyl([0.5, 0.3, 0.0], 1e-9))
```

```text
2
```

- **Method:** It tests the coordinates against 0, pi/4 and the zero plane within `tol`.

### `cnot_count`

- **In plain words:** Gives the least number of CNOT gates that make a two-qubit gate.

- **Call:** `cnot_count(u: Sequence[Sequence[complex]], tol: float) -> int`. The `_f32` form is `cnot_count_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | 4 x 4 matrix of `complex` | none | The two-qubit gate, row-major, basis order 2 q0 + q1. | Unitary within 2^-10. |
  | `tol` | `float` | radian | How far a coordinate may be from an exact value. | Finite and not negative. |

- **Result:** An `int`: 0, 1, 2 or 3.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an entry is NaN or infinite, or the gate is not unitary within 2^-10. Correct the matrix. Also when `tol` is negative or NaN.

- **Example:**

```python
import pyrmathunitary as unitary

print(unitary.cnot_count(unitary.canonical_gate(0.5, 0.3, 0.1), 1e-9))
```

```text
3
```

- **Method:** It finds the Weyl coordinates and counts as `cnot_count_from_weyl` does.

### `is_perfect_entangler`

- **In plain words:** Tells if a gate of these Weyl coordinates can turn a product state into a maximally entangled state.

- **Call:** `is_perfect_entangler(c: Sequence[float]) -> bool`. The `_f32` form is `is_perfect_entangler_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | sequence of three `float` | radian | The Weyl chamber coordinates, largest first. | Each finite. In the Weyl chamber. |

- **Result:** A `bool`.

- **Errors:** `InvalidInputError` (also a `ValueError`) when a coordinate is NaN or infinite or is outside the Weyl chamber. Correct the coordinates.

- **Example:**

```python
import pyrmathunitary as unitary

print(unitary.is_perfect_entangler([0.7853981633974483, 0.0, 0.0]))
```

```text
True
```

- **Method:** It tests whether zero is in the convex hull of four eigenvalues.

### `diamond_distance_one_qubit`

- **In plain words:** Gives the diamond distance between two one-qubit gates, the worst case difference of the channels.

- **Call:** `diamond_distance_one_qubit(u: Mat2, v: Mat2) -> float`. The `_f32` form is `diamond_distance_one_qubit_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | 2 x 2 matrix of `complex` | none | The first gate. | Unitary within 2^-10. |
  | `v` | 2 x 2 matrix of `complex` | none | The second gate. | Unitary within 2^-10. |

- **Result:** A `float` from 0 to 2. A global phase does not change it.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an entry is NaN or infinite, or the gate is not unitary within 2^-10. Correct the matrix.

- **Example:**

```python
import pyrmathunitary as unitary

print(f"{unitary.diamond_distance_one_qubit(unitary.rx(0.0), unitary.rx(1.0)):.6f}")
```

```text
0.958851
```

- **Method:** It takes the eigenphases of `u^dagger v` and uses `diamond_distance_from_phases`.

### `diamond_distance_from_phases`

- **In plain words:** Gives the diamond distance from the eigenphases of `u^dagger v`.

- **Call:** `diamond_distance_from_phases(phases: Sequence[float]) -> float`. The `_f32` form is `diamond_distance_from_phases_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `phases` | sequence of `float` | radian | The eigenphases. | 1 to 16 finite values. |

- **Result:** A `float` from 0 to 2.

- **Errors:** `InvalidInputError` (also a `ValueError`) when the length is not 1 to 16 or a phase is NaN or infinite. Correct the phases.

- **Example:**

```python
import pyrmathunitary as unitary

print(f"{unitary.diamond_distance_from_phases([0.0, 1.0]):.6f}")
```

```text
0.958851
```

- **Method:** It finds the arc that holds the phases and gives `2 sin(arc / 2)`.

### `canonical_overlap`

- **In plain words:** Gives the trace overlap of two canonical gates from their coordinates, without matrices.

- **Call:** `canonical_overlap(c: Sequence[float], e: Sequence[float]) -> complex`. The `_f32` form is `canonical_overlap_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | sequence of three `float` | radian | The canonical coordinates of the first gate. | Each finite. |
  | `e` | sequence of three `float` | radian | The canonical coordinates of the second gate. | Each finite. |

- **Result:** A `complex`. It is 4 for equal gates.

- **Errors:** `InvalidInputError` (also a `ValueError`) when a coordinate is NaN or infinite. Correct the coordinates. `NoValueError` when the result is not finite.

- **Example:**

```python
import pyrmathunitary as unitary

z = unitary.canonical_overlap([0.2, 0.1, 0.0], [0.2, 0.1, 0.0])
print(f"{z.real:.6f} {z.imag:.6f}")
```

```text
4.000000 0.000000
```

- **Method:** It multiplies four closed-form factors.

### `canonical_process_fidelity`

- **In plain words:** Gives the process fidelity of two canonical gates from their coordinates.

- **Call:** `canonical_process_fidelity(c: Sequence[float], e: Sequence[float]) -> float`. The `_f32` form is `canonical_process_fidelity_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | sequence of three `float` | radian | The canonical coordinates of the first gate. | Each finite. |
  | `e` | sequence of three `float` | radian | The canonical coordinates of the second gate. | Each finite. |

- **Result:** A `float` from 0 to 1. A global phase does not change it.

- **Errors:** `InvalidInputError` (also a `ValueError`) when a coordinate is NaN or infinite. Correct the coordinates. `NoValueError` when the result is not finite.

- **Example:**

```python
import pyrmathunitary as unitary

print(f"{unitary.canonical_process_fidelity([0.2, 0.1, 0.0], [0.25, 0.1, 0.0]):.6f}")
```

```text
0.997502
```

- **Method:** It squares the size of the overlap and divides by 16.

### `canonical_average_gate_infidelity`

- **In plain words:** Gives the average gate infidelity of two canonical gates. It stays exact when the gates are almost equal.

- **Call:** `canonical_average_gate_infidelity(c: Sequence[float], e: Sequence[float]) -> float`. The `_f32` form is `canonical_average_gate_infidelity_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | sequence of three `float` | radian | The canonical coordinates of the first gate. | Each finite. |
  | `e` | sequence of three `float` | radian | The canonical coordinates of the second gate. | Each finite. |

- **Result:** A `float` from 0 to 4/5.

- **Errors:** `InvalidInputError` (also a `ValueError`) when a coordinate is NaN or infinite. Correct the coordinates. `NoValueError` when the result is not finite.

- **Example:**

```python
import pyrmathunitary as unitary

print(
    f"{unitary.canonical_average_gate_infidelity([0.0, 0.0, 0.0], [1e-9, 0.0, 0.0]):.6e}"
)
```

```text
8.000000e-19
```

- **Method:** It uses sine squares and does not subtract from one.

### `three_cnot_angles`

- **In plain words:** Gives the three rotation angles of a circuit of three CNOT gates for a canonical gate.

- **Call:** `three_cnot_angles(c: Sequence[float]) -> tuple[float, float, float]`. The `_f32` form is `three_cnot_angles_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `c` | sequence of three `float` | radian | The canonical coordinates. | Each finite. |

- **Result:** A tuple `(pi/2 - 2 c2, 2 c0 - pi/2, pi/2 - 2 c1)` in radians.

- **Errors:** `InvalidInputError` (also a `ValueError`) when a coordinate is NaN or infinite. Correct the coordinates.

- **Example:**

```python
import pyrmathunitary as unitary

print(", ".join(f"{x:.6f}" for x in unitary.three_cnot_angles([0.0, 0.0, 0.0])))
```

```text
1.570796, -1.570796, 1.570796
```

- **Method:** It is a linear map of the coordinates.

### `three_cnot_circuit`

- **In plain words:** Builds the matrix of the three-CNOT circuit from its three angles.

- **Call:** `three_cnot_circuit(angles: Sequence[float]) -> Mat4`. The `_f32` form is `three_cnot_circuit_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `angles` | sequence of three `float` | radian | The three rotation angles. | Each finite. |

- **Result:** A `Mat4`. With the angles of `three_cnot_angles` it is `exp(-i pi/4)` times the canonical gate.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an angle is NaN or infinite. Correct the angle.

- **Example:**

```python
import pyrmathunitary as unitary

a = unitary.three_cnot_angles([0.0, 0.0, 0.0])
m = unitary.three_cnot_circuit(a)
print(f"{m[0][0]:.6f}")
```

```text
0.707107-0.707107j
```

- **Method:** It multiplies the circuit factors from the right.

### `synthesize`

- **In plain words:** Builds a two-qubit gate again from its KAK factors and three CNOT gates. It shows that the decomposition is right.

- **Call:** `synthesize(u: Sequence[Sequence[complex]]) -> Mat4`. The `_f32` form is `synthesize_f32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | 4 x 4 matrix of `complex` | none | The two-qubit gate, row-major, basis order 2 q0 + q1. | Unitary within 2^-10. |

- **Result:** A `Mat4` equal to the gate up to the fixed phase `exp(-i pi/4)`.

- **Errors:** `InvalidInputError` (also a `ValueError`) when an entry is NaN or infinite, or the gate is not unitary within 2^-10. Correct the matrix. `NoValueError` when no decomposition exists.

- **Example:**

```python
import pyrmathunitary as unitary

v = unitary.synthesize(unitary.canonical_gate(0.4, 0.2, -0.1))
print(f"{abs(v[0][0]):.6f}")
```

```text
0.980067
```

- **Method:** It calls `kak_decompose` and multiplies the local factors and the circuit.

## Errors

A failure in the core raises `UnitaryError`. Catch it, or one of its two sub-classes:

- `InvalidInputError` also inherits `ValueError`. The input is wrong.
- `NoValueError` also inherits `ArithmeticError`. The input is good, but the function has no answer.
- `LibraryNotFoundError` inherits `OSError`. It tells you that the native library did not load. Reinstall the wheel.
- A matrix with the wrong shape raises a plain `ValueError` before the core runs.

Each `UnitaryError` has these attributes:

- `code`: the full error number.
- `status`: the kind of error, as a number.
- `status_name`: the kind of error, as a word (for example `invalid_input`).
- `position`: the zero-based place of the bad argument, or `None`.
- `name`: the name of the bad field.
- `reason`: a short text that tells the cause.

```python
import pyrmathunitary as unitary

try:
    unitary.process_fidelity(0, [], [])
except unitary.UnitaryError as error:
    print(
        error.code,
        error.status,
        error.status_name,
        error.position,
        error.name,
        error.reason,
    )
```

```text
257 1 invalid_input 0 d must be in 1 ..= MAX_DIM
```

## Number types

- A matrix entry is a Python `complex` value. A `float` or an `int` also works.
- `Mat2` and `Mat4` are tuples of rows: 2 rows of 2 entries and 4 rows of 4 entries. A matrix input also accepts nested sequences (`Matrix`).
- The basis order is `2 q0 + q1`, where `q0` and `q1` are the two qubits.
- A function with the argument `d` accepts flat row-major sequences of `d * d` entries, with `1 <= d <= 16`.
- An `_f32` function rounds its inputs to f32 (32-bit numbers). It returns the exact f32 values as Python floats.
- The result classes are frozen dataclasses: `EulerAngles`, `SymmetricEigen`, `ChamberMove`, `ChamberReduction`, `LocalFactors` and `KakDecomposition`. `MoveKind` is the list of the kinds of step that `weyl_chamber` makes. Their fields are in the function sections above.

## Accuracy

The test report covers the 26 functions in f32 and in f64, with 369 test rows for each type.
Of these rows, 70 must give an error.
The reference values come from mpmath at 60 digits, and an independent calculation checks them.
Also, 137 rows have a numpy or scipy value (12 functions).
The largest error for each function is at most 32 times `eps * scale`. Here `eps` is the size of one rounding step of the number type.
The exceptions are `special_unitary` in f64 (64) and `average_gate_infidelity` (512 in f32, 268435456 in f64).
The Python package gives the same bits as the Rust core for all 738 rows.
See the [validation report](https://github.com/ricemath/ricemath-unitary/blob/main/docs/validation-report.json)
and the [Python guide](https://github.com/ricemath/ricemath-unitary/blob/main/docs/python.md), which also tells how the package loads its core.

## Platforms and packages

| Platform | Package | State |
|---|---|---|
| Linux, macOS and Windows (x86-64 and ARM64) | abi3 wheel for Python 3.11 and later | on PyPI |
| Any other system that has Rust (for example FreeBSD, riscv64 or ppc64le) | source package | not on PyPI yet |
| Free-threaded Python 3.14t on Linux, macOS and Windows | wheel built for 3.14t | built by the workflow, not on PyPI yet |

## Release notes

Newest first. The [full change log](https://github.com/ricemath/ricemath-unitary/blob/main/CHANGELOG.md) has all the notes.

- **0.1.2 (2026-12-14):** New pages. Each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.
- **0.1.1 (2026-12-13):** First release of `pyrmathunitary` on PyPI. It uses only the standard library and gives the same results as the Rust core.
- **Core 0.1.0 (2026-12-08):** The 26 functions work with f32 and f64. Every function gives the same bits on every platform.

## Help

If you find a fault or have a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-unitary/issues).

Not in this language: batch_kernel, force_scalar_kernel, frobenius_distance_batch, kron_batch, trace_overlap_batch.
The batch functions are in the Rust library only.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
