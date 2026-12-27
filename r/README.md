# ricemath-unitary for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-unitary/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-unitary/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-unitary/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-unitary/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-unitary/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-unitary/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-unitary/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-unitary/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-unitary/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-unitary/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-unitary/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-unitary/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-unitary/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#vb)

This package lets you use the library from R.
It works with gates on one quantum bit (a qubit) and on two qubits.
It builds gates, compares them and splits them into simple parts.

The source is in the [r folder](https://github.com/ricemath/ricemath-unitary/tree/main/r).

## How to install it

You need R, a C compiler, and Rust (`cargo`).
The package calls the C library, which this block builds from the same source.
Run these shell commands in a fresh clone, from the first to the last:

```sh
git clone https://github.com/ricemath/ricemath-unitary.git
cd ricemath-unitary
cargo build --release --manifest-path capi/Cargo.toml
R CMD INSTALL r
export RICEMATH_UNITARY_LIB="$PWD/target/release/libricemath_unitary_capi.so"
```

The last line tells R where the C library is (on Linux, `libricemath_unitary_capi.so`; on macOS, `libricemath_unitary_capi.dylib` in the same folder).
Set it in every new shell before you load the package.

You can also name the file in R with `load_library("/path/to/libricemath_unitary_capi.so")`.

## Example

```r
library(ricemathunitary)

gate <- rz(pi / 2)
print(round(gate, 4))

cnot <- controlled(matrix(c(0, 1, 1, 0), 2, 2))
print(cnot_count(cnot))
```

Output:

```text
               [,1]           [,2]
[1,] 0.7071-0.7071i 0.0000+0.0000i
[2,] 0.0000+0.0000i 0.7071+0.7071i
[1] 1
```

## Matrices and results

Give a matrix as an R matrix, real or complex: `u[1, 2]` is row 1, column 2.
Angles are in radians.
Each function also takes `single = TRUE`, which uses single precision.

## How to read an error

A wrong input stops the call with an R error. R itself keeps running.
Catch the error with `tryCatch`.

```r
result <- tryCatch(rx(NaN), ricemath_unitary_error = function(e) e)
result$kind    # the name of the fault
result$field   # the input that is wrong
result$reason  # why it is wrong
```

An error of class `ricemath_unitary_error` comes from the C library.
An error of class `ricemath_unitary_input_error` means that an input has the wrong shape or type.

## Functions

## Build gates

### rx

**In plain words:** Builds the gate that turns one qubit about the X axis by an angle that you give. You need it when you build a circuit from simple turns.

`rx(theta)`. Inputs: `theta` in radians, a finite number. Result: a 2 by 2 complex matrix.

### ry

**In plain words:** Builds the gate that turns one qubit about the Y axis by an angle that you give. You need it when you build a circuit from simple turns.

`ry(theta)`. Inputs: `theta` in radians. Result: a 2 by 2 matrix with real entries.

### rz

**In plain words:** Builds the gate that turns one qubit about the Z axis by an angle that you give. You need it when you build a circuit from simple turns.

`rz(theta)`. Inputs: `theta` in radians. Result: a 2 by 2 matrix.

### u3

**In plain words:** Builds any one-qubit gate from three angles. You need it when a machine takes gates in the form of three angles.

`u3(theta, phi, lambda)`. Inputs: three angles in radians. Result: a 2 by 2 matrix.

### canonical_gate

**In plain words:** Builds the core part of a two-qubit gate from three numbers. You need it to make a test gate, or to put back the core part after a KAK decomposition.

`canonical_gate(a, b, c)`. Inputs: three strengths in radians. Result: a 4 by 4 matrix.

### kron

**In plain words:** Puts two one-qubit gates side by side and gives one two-qubit gate. You need it when two gates act at the same time on two different qubits.

`kron(a, b)`. Inputs: two 2 by 2 matrices. Result: a 4 by 4 matrix.

## More gates

`rxx(theta)`, `ryy(theta)`, `rzz(theta)` and `cphase(phi)` give 4 by 4 gates from an angle in radians.
`fsim(theta, phi)` gives a 4 by 4 gate from two angles in radians.
`controlled(u)` takes a 2 by 2 matrix and gives the 4 by 4 controlled gate.
`synthesize(u)` takes a two-qubit gate and gives the 4 by 4 matrix of a circuit that makes it.
`three_cnot_angles(c)` gives the angles of a circuit with three CNOT gates for the coordinates `c`.
`three_cnot_circuit(angles)` gives the 4 by 4 matrix of that circuit.

## Change the form of a gate

### special_unitary

**In plain words:** Removes the global phase of a two-qubit gate, so that its determinant is 1. You need it before work that needs this form. It also cleans a gate that has small rounding errors.

`special_unitary(u)`. Inputs: a 4 by 4 unitary matrix. Result: a list with `x` (the matrix) and `g` (the removed phase in radians).

### magic_basis

**In plain words:** Writes a two-qubit gate in the magic basis. You need it when you study how much a gate entangles the qubits.

`magic_basis(u)`. Inputs: a 4 by 4 matrix. Result: a 4 by 4 matrix.

### from_magic_basis

**In plain words:** Takes a gate that is written in the magic basis and gives it back in the usual basis. You need it to undo `magic_basis`.

`from_magic_basis(u)`. Inputs: a 4 by 4 matrix. Result: a 4 by 4 matrix.

### symmetric_unitary_eigen

**In plain words:** Finds the hidden phases of a symmetric two-qubit matrix. You need it as a step to find the Weyl chamber point of a gate.

`symmetric_unitary_eigen(m)`. Inputs: a 4 by 4 symmetric unitary matrix. Result: a list with `phases` (four angles in radians) and `o` (a 4 by 4 real matrix).

## Check and compare gates

In these functions, `d` is the side of the matrices, from 1 to 16.
The matrices `u` and `v` are d by d.

### unitarity_defect

**In plain words:** Tells you how far a matrix is from a valid gate. You need it to see if a matrix is good enough before you use it.

`unitarity_defect(d, u)`. Result: a number with no unit. 0 means exactly unitary.

### trace_overlap

**In plain words:** Gives one complex number that tells how much two gates agree. You need it as a base for the other scores.

`trace_overlap(d, u, v)`. Result: a complex number with size from 0 to d.

### process_fidelity

**In plain words:** Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1. You need it to rate a gate that a machine did.

`process_fidelity(d, u, v)`. Result: a number from 0 to 1.

### average_gate_fidelity

**In plain words:** Gives the average score of a real gate over all input states. You need it when a paper or a machine report uses this score.

`average_gate_fidelity(d, u, v)`. Result: a number from 0 to 1.

### average_gate_infidelity

**In plain words:** Gives the size of the error of a real gate, as a number near 0 when the gate is good. You need it for small errors, where a fidelity near 1 loses digits.

`average_gate_infidelity(d, u, v)`. Result: a number from 0 to 1.

### frobenius_distance

**In plain words:** Tells you how far apart two gates are, as a plain distance. A global phase counts as a difference. You need it when the phase matters.

`frobenius_distance(d, u, v)`. Result: a distance with no unit, 0 or more.

### phase_invariant_distance

**In plain words:** Tells you how far apart two gates are, and it ignores the global phase. You need it when two gates that differ only by a global phase are the same for you.

`phase_invariant_distance(d, u, v)`. Result: a distance with no unit, 0 or more.

## Euler angles of a one-qubit gate

Each of these functions takes a 2 by 2 unitary matrix.
The result has the names `theta`, `phi`, `lambda` and `phase`, all in radians.

### zyz_angles

**In plain words:** Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. You need it when a machine can do only these turns.

`zyz_angles(u)`.

### u3_angles

**In plain words:** Gives the three angles that you need for the `u3` gate to make the same gate. You need it when a machine takes gates as `u3`.

`u3_angles(u)`.

### zxz_angles

**In plain words:** Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. You need it when a machine can do only these turns.

`zxz_angles(u)`.

The functions `xyx_angles(u)`, `xzx_angles(u)` and `yzy_angles(u)` split a gate into turns about the axes in their names.
The functions `zsx_angles(u)` and `psx_angles(u)` give angles for machines that have Z turns and a half X turn.

## Two-qubit gates

### weyl_chamber

**In plain words:** Moves four phases into the Weyl chamber and gives the three coordinates of the gate. You need it when you already have the phases and want the coordinates.

`weyl_chamber(phases)`. Inputs: four angles in radians. Result: a list with `theta`, `raw`, `c` (the coordinates), `moves` and `count`.

### weyl_coordinates

**In plain words:** Tells where a two-qubit gate is in the Weyl chamber. You need it to know how much the gate entangles the qubits, or to see if two gates are the same up to one-qubit gates.

`weyl_coordinates(u)`. Inputs: a 4 by 4 unitary matrix. Result: three numbers in radians.

### makhlin_invariants

**In plain words:** Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference. You need it to test if two two-qubit gates are of the same kind.

`makhlin_invariants(u)`. Inputs: a 4 by 4 unitary matrix. Result: three numbers with no unit.

### makhlin_from_weyl

**In plain words:** Turns the three Weyl coordinates of a gate into its three Makhlin numbers. You need it when you have the coordinates and not the matrix.

`makhlin_from_weyl(c)`. Inputs: three numbers in radians. Result: three numbers with no unit.

### kak_decompose

**In plain words:** Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. You need it to build a two-qubit gate from the simple parts that a machine can do.

`kak_decompose(u)`. Inputs: a 4 by 4 unitary matrix. Result: a list with `phase`, `a0`, `a1`, `c`, `b0` and `b1`.

### kron_factor

**In plain words:** Splits a two-qubit gate that does not entangle into its two one-qubit gates. You need it to find what each qubit does alone.

`kron_factor(u)`. Inputs: a 4 by 4 product gate. Result: a list with `phase`, `a` and `b`.

## More two-qubit work

Here `c` and `e` are each three Weyl coordinates in radians, and `tol` is a small limit (1e-9 if you give none).

- `mirror_weyl_coordinates(u)` and `mirror_from_weyl(c)` give the coordinates of the mirror gate.
- `operator_schmidt_from_weyl(c)` gives the operator Schmidt numbers.
- `entangling_power(u)` and `entangling_power_from_weyl(c)` tell how much a gate entangles.
- `operator_entanglement(u)` and `operator_entanglement_from_weyl(c)` give the operator entanglement.
- `is_perfect_entangler(c)` gives `TRUE` or `FALSE`.
- `locally_equivalent(u, v, tol)` gives `TRUE` when only one-qubit gates make the difference.
- `cnot_count(u, tol)` and `cnot_count_from_weyl(c, tol)` give the number of CNOT gates that a circuit needs.
- `canonical_overlap(c, e)`, `canonical_process_fidelity(c, e)` and `canonical_average_gate_infidelity(c, e)` compare two core parts.
- `diamond_distance_one_qubit(u, v)` compares two one-qubit gates.
- `diamond_distance_from_phases(phases)` gives the diamond distance from a list of phases.

`library_version()` gives the version of the C library.

Not in this language: frobenius_distance_batch, trace_overlap_batch, kron_batch, batch_kernel, force_scalar_kernel

## Release notes

### 0.1.1

First release of the R package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
