# ricemath-unitary

**Languages:** [Rust](https://github.com/ricemath/ricemath-unitary/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-unitary/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-unitary/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-unitary/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-unitary/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-unitary/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-unitary/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#fortran) | [COBOL](https://github.com/ricemath/ricemath-unitary/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-unitary/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-unitary/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#vb)

Every function of the library, in plain words, with its inputs, its result and the cases where it fails.

## In plain words

Quantum computers do their work with small steps called gates.
A gate is a table of numbers, and a computer program must often build, compare or take apart such tables.
This library does that work for gates on one quantum bit (a qubit) and on two qubits.
Engineers who write control software and compilers for quantum computers use it.
Scientists who test quantum hardware use it too.
Here is one example.
You ask a machine for a gate, and the machine does a slightly different gate.
This library tells you how close the real gate is to the gate that you wanted, as a number between 0 and 1.
It also splits a hard two-qubit gate into simple one-qubit gates and one core part.

## Words to know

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

## Build gates

### rx

**In plain words:** Builds the gate that turns one qubit about the X axis by an angle that you give. You need it when you build a circuit from simple turns.

**Inputs:** `theta` in radians, any finite number (not NaN, not infinite).

**Result:** A 2 by 2 unitary matrix.

**It fails when:** `theta` is NaN or infinite.

**Method:** It forms cos(theta/2) and sin(theta/2) and puts them in the matrix of the X turn.

### ry

**In plain words:** Builds the gate that turns one qubit about the Y axis by an angle that you give. You need it when you build a circuit from simple turns.

**Inputs:** `theta` in radians, any finite number.

**Result:** A 2 by 2 unitary matrix with real entries.

**It fails when:** `theta` is NaN or infinite.

**Method:** It forms cos(theta/2) and sin(theta/2) and puts them in the matrix of the Y turn.

### rz

**In plain words:** Builds the gate that turns one qubit about the Z axis by an angle that you give. You need it when you build a circuit from simple turns.

**Inputs:** `theta` in radians, any finite number.

**Result:** A 2 by 2 unitary matrix. Only its diagonal has values.

**It fails when:** `theta` is NaN or infinite.

**Method:** It forms cos(theta/2) and sin(theta/2) and puts them on the diagonal as a phase pair.

### u3

**In plain words:** Builds any one-qubit gate from three angles. You need it when a machine takes gates in the form of three angles.

**Inputs:**
- `theta` in radians, any finite number. It sets how far the gate turns.
- `phi` in radians, any finite number. It is the angle of the first phase.
- `lambda` in radians, any finite number. It is the angle of the second phase.

**Result:** A 2 by 2 unitary matrix.

**It fails when:** one of the three angles is NaN or infinite.

**Method:** It writes the standard three-angle matrix with cos(theta/2), sin(theta/2) and the two phases.

### canonical_gate

**In plain words:** Builds the core part of a two-qubit gate from three numbers. You need it to make a test gate, or to put back the core part after a KAK decomposition.

**Inputs:**
- `a` in radians, any finite number. It is the strength of the XX interaction.
- `b` in radians, any finite number. It is the strength of the YY interaction.
- `c` in radians, any finite number. It is the strength of the ZZ interaction.

**Result:** A 4 by 4 unitary matrix.

**It fails when:** one of the three numbers is NaN or infinite.

**Method:** It writes the matrix of exp(i (a XX + b YY + c ZZ)) in closed form.

### kron

**In plain words:** Puts two one-qubit gates side by side and gives one two-qubit gate. You need it when two gates act at the same time on two different qubits.

**Inputs:**
- `a`: a 2 by 2 matrix. It acts on the first qubit. Each entry must be finite.
- `b`: a 2 by 2 matrix. It acts on the second qubit. Each entry must be finite.

**Result:** A 4 by 4 matrix, the Kronecker product of `a` and `b`.

**It fails when:** an entry of `a` or `b` is NaN or infinite. The function does not check that the matrices are unitary.

**Method:** It multiplies each entry of `a` by the whole matrix `b`.

## Change the form of a gate

### special_unitary

**In plain words:** Removes the global phase of a two-qubit gate, so that its determinant is 1. You need it before work that needs this form. It also cleans a gate that has small rounding errors.

**Inputs:** `u`: a 4 by 4 matrix. Each entry must be finite. The matrix must be unitary within 2^-10.

**Result:** A pair. The first item is the 4 by 4 matrix with determinant 1. The second item is the removed phase in radians, between -pi/4 and pi/4.

**It fails when:** an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when the clean-up does not converge.

**Method:** It cleans the matrix with a repeated step and then divides by the fourth root of its determinant.

### magic_basis

**In plain words:** Writes a two-qubit gate in the magic basis. You need it when you study how much a gate entangles the qubits.

**Inputs:** `u`: a 4 by 4 matrix. Each entry must be finite. It does not need to be unitary.

**Result:** A 4 by 4 matrix, the same gate in the magic basis.

**It fails when:** an entry of `u` is NaN or infinite.

**Method:** It multiplies by the fixed change-of-basis matrix on the left and its inverse on the right.

### from_magic_basis

**In plain words:** Takes a gate that is written in the magic basis and gives it back in the usual basis. You need it to undo `magic_basis`.

**Inputs:** `y`: a 4 by 4 matrix in the magic basis. Each entry must be finite.

**Result:** A 4 by 4 matrix in the usual basis.

**It fails when:** an entry of `y` is NaN or infinite.

**Method:** It multiplies by the inverse of the change-of-basis matrix on the left and the matrix itself on the right.

### symmetric_unitary_eigen

**In plain words:** Finds the hidden phases of a symmetric two-qubit matrix. You need it as a step to find the Weyl chamber point of a gate.

**Inputs:** `m`: a 4 by 4 matrix. It must be unitary within 2^-10. It must also be symmetric: each pair of mirror entries must differ by at most 2^-10.

**Result:** Four phases in radians, from small to large, between -pi and pi. Also a real 4 by 4 matrix whose columns are the matching directions.

**It fails when:** an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when it is not symmetric within 2^-10.

**Method:** It runs a joint Jacobi method on the real part and the imaginary part at the same time.

## Check and compare gates

### unitarity_defect

**In plain words:** Tells you how far a matrix is from a valid gate. You need it to see if a matrix is good enough before you use it.

**Inputs:**
- `d`: the side of the matrix, from 1 to 16. It is not the number of qubits.
- `u`: a list of d times d complex numbers, row-major. Each entry must be finite.

**Result:** A number with no unit. 0 means the matrix is exactly unitary. The other functions accept a matrix when the number is at most 2^-10.

**It fails when:** `d` is 0 or more than 16, when the length of `u` is not d times d, or when an entry is NaN or infinite.

**Method:** It finds the largest real or imaginary part of the matrix (U-dagger times U) minus the identity.

### trace_overlap

**In plain words:** Gives one complex number that tells how much two gates agree. You need it as a base for the other scores.

**Inputs:**
- `d`: the side of the matrices, from 1 to 16.
- `u`: a list of d times d complex numbers, row-major. It must be unitary within 2^-10.
- `v`: a list of d times d complex numbers, row-major. It must be unitary within 2^-10.

**Result:** A complex number. Its size is between 0 and d. The size is d when the gates are the same up to a global phase.

**It fails when:** `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10.

**Method:** It sums the diagonal of (U-dagger times V).

### process_fidelity

**In plain words:** Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1. You need it to rate a gate that a machine did.

**Inputs:**
- `d`: the side of the matrices, from 1 to 16. It is not the number of qubits.
- `u`: the wanted gate, d times d complex numbers, row-major, unitary within 2^-10.
- `v`: the real gate, in the same form.

**Result:** A number from 0 to 1. 1 means the gates are the same up to a global phase.

**It fails when:** `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10.

**Method:** It squares the size of the trace overlap and divides by d squared.

### average_gate_fidelity

**In plain words:** Gives the average score of a real gate over all input states. You need it when a paper or a machine report uses this score.

**Inputs:**
- `d`: the side of the matrices, from 1 to 16. It is not the number of qubits.
- `u`: the wanted gate, d times d complex numbers, row-major, unitary within 2^-10.
- `v`: the real gate, in the same form.

**Result:** A number from 0 to 1. 1 means the gates are the same up to a global phase.

**It fails when:** `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10.

**Method:** It uses the formula (d times the process fidelity plus 1) divided by (d plus 1).

### average_gate_infidelity

**In plain words:** Gives the size of the error of a real gate, as a number near 0 when the gate is good. You need it for small errors, where a fidelity near 1 loses digits.

**Inputs:**
- `d`: the side of the matrices, from 1 to 16. It is not the number of qubits.
- `u`: the wanted gate, d times d complex numbers, row-major, unitary within 2^-10.
- `v`: the real gate, in the same form.

**Result:** A number from 0 to 1. 0 means the gates are the same up to a global phase.

**It fails when:** `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10.

**Method:** It computes 1 minus the average gate fidelity in a way that keeps the digits when the error is small.

### frobenius_distance

**In plain words:** Tells you how far apart two gates are, as a plain distance. A global phase counts as a difference. You need it when the phase matters.

**Inputs:**
- `d`: the side of the matrices, from 1 to 16.
- `u`: the first gate, d times d complex numbers, row-major, unitary within 2^-10.
- `v`: the second gate, in the same form.

**Result:** A distance with no unit, 0 or more. It is 0 only when the matrices are equal.

**It fails when:** `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10.

**Method:** It takes the square root of the sum of the squared sizes of the entries of U minus V.

### phase_invariant_distance

**In plain words:** Tells you how far apart two gates are, and it ignores the global phase. You need it when two gates that differ only by a global phase are the same for you.

**Inputs:**
- `d`: the side of the matrices, from 1 to 16.
- `u`: the first gate, d times d complex numbers, row-major, unitary within 2^-10.
- `v`: the second gate, in the same form.

**Result:** A distance with no unit, 0 or more. It is 0 when the gates are the same up to a global phase.

**It fails when:** `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10.

**Method:** It computes the square root of 2 times (d minus the size of the trace overlap) in a way that keeps the digits near 0.

## Euler angles of a one-qubit gate

### zyz_angles

**In plain words:** Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. You need it when a machine can do only these turns.

**Inputs:** `u`: a 2 by 2 matrix. Each entry must be finite. The matrix must be unitary within 2^-10.

**Result:** Four angles in radians: `theta` from 0 to pi; `phi`, `lambda` and `phase` from -pi (not included) to pi.

**It fails when:** an entry is NaN or infinite, or when the matrix is not unitary within 2^-10.

**Method:** It removes the global phase with the determinant and reads the angles from the entries.

### u3_angles

**In plain words:** Gives the three angles that you need for the `u3` gate to make the same gate. You need it when a machine takes gates as `u3`.

**Inputs:** `u`: a 2 by 2 matrix. Each entry must be finite. The matrix must be unitary within 2^-10.

**Result:** Four angles in radians. `theta`, `phi` and `lambda` go into `u3`. `phase` is the global phase that is left.

**It fails when:** an entry is NaN or infinite, or when the matrix is not unitary within 2^-10.

**Method:** It takes the Z-Y-Z angles and moves a part of the phase into the global phase.

### zxz_angles

**In plain words:** Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. You need it when a machine can do only these turns.

**Inputs:** `u`: a 2 by 2 matrix. Each entry must be finite. The matrix must be unitary within 2^-10.

**Result:** Four angles in radians: `theta`, `phi`, `lambda` and `phase`.

**It fails when:** an entry is NaN or infinite, or when the matrix is not unitary within 2^-10.

**Method:** It uses the Z-Y-Z split and moves the axis of the middle turn from Y to X.

## Two-qubit gates

### weyl_chamber

**In plain words:** Moves four phases into the Weyl chamber and gives the three coordinates of the gate. You need it when you already have the phases and want the coordinates.

**Inputs:** `phases`: four angles in radians, in any order. Each must be finite. Half of their sum must be within 2^-10 of a multiple of pi.

**Result:** The three coordinates (largest first, each in radians), the steps of the move and some middle values.

**It fails when:** a phase is NaN or infinite, or when half of the sum is not within 2^-10 of a multiple of pi.

**Method:** It applies a short list of steps that fold the point into the chamber.

### weyl_coordinates

**In plain words:** Tells where a two-qubit gate is in the Weyl chamber. You need it to know how much the gate entangles the qubits, or to see if two gates are the same up to one-qubit gates.

**Inputs:** `u`: a 4 by 4 matrix. Each entry must be finite. The matrix must be unitary within 2^-10.

**Result:** Three numbers in radians, `c0`, `c1` and `c2`, with c0 at most pi/4, c0 at least c1, and c1 at least the size of c2. The identity gives 0, 0, 0.

**It fails when:** an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when a step does not converge.

**Method:** It removes the global phase, changes to the magic basis, finds the phases of the matrix and folds them into the chamber.

### makhlin_invariants

**In plain words:** Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference. You need it to test if two two-qubit gates are of the same kind.

**Inputs:** `u`: a 4 by 4 matrix. Each entry must be finite. The matrix must be unitary within 2^-10.

**Result:** Three numbers with no unit: the real part of G1, the imaginary part of G1 and G2. The identity gives 1, 0, 3.

**It fails when:** an entry is NaN or infinite, or when the matrix is not unitary within 2^-10.

**Method:** It forms the matrix in the magic basis and takes two traces of its symmetric product.

### makhlin_from_weyl

**In plain words:** Turns the three Weyl coordinates of a gate into its three Makhlin numbers. You need it when you have the coordinates and not the matrix.

**Inputs:** `c`: three numbers in radians. Each must be finite.

**Result:** Three numbers with no unit: the real part of G1, the imaginary part of G1 and G2.

**It fails when:** one of the three numbers is NaN or infinite.

**Method:** It puts the coordinates in the closed formulas for G1 and G2.

### kak_decompose

**In plain words:** Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. You need it to build a two-qubit gate from the simple parts that a machine can do.

**Inputs:** `u`: a 4 by 4 matrix. Each entry must be finite. The matrix must be unitary within 2^-10.

**Result:** A global phase in radians (from -pi, not included, to pi), four 2 by 2 matrices (`a0`, `a1`, `b0`, `b1`) and the three coordinates `c` of the core part.

**It fails when:** an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when a step does not converge.

**Method:** It removes the global phase, finds the Weyl coordinates and then solves for the one-qubit gates on each side.

### kron_factor

**In plain words:** Splits a two-qubit gate that does not entangle into its two one-qubit gates. You need it to find what each qubit does alone.

**Inputs:** `u`: a 4 by 4 matrix. Each entry must be finite. The matrix must be unitary within 2^-10. It must be a product of two one-qubit gates.

**Result:** A global phase in radians and two 2 by 2 matrices, `a` for the first qubit and `b` for the second. The pair (-a, -b) is also correct.

**It fails when:** an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when the gate is not a product of two one-qubit gates (for example the CNOT gate).

**Method:** It picks the largest block of the matrix, reads one factor from it and then finds the other factor.

## Batch functions

These functions are in the Rust library only. Each one does the work of a single function for many inputs in one call. Each result has the same bits as the single function gives for that input.

### frobenius_distance_batch

**In plain words:** Measures the distance between many pairs of gates in one call. You need it when you compare a long list of gates with a list of target gates.

**Inputs:**
- `d`: the size of each gate, from 1 to 16.
- `u` and `v`: the gates, one after the other, each with `d` times `d` entries. Both lists must hold one gate for each place in `out`.
- `out`: the places for the results, one for each pair.

**Result:** In each place of `out`, the distance, or the error of the single function for that pair.

**It fails when:** `u` or `v` has the wrong length. Then the function returns a length error and writes nothing. A bad gate spoils only its own place.

**Method:** It cuts the list into chunks of at most 64 pairs and calls the single function for each pair.

### trace_overlap_batch

**In plain words:** Finds the overlap number of many pairs of gates in one call. You need it when you compare a long list of gates and want the phase too.

**Inputs:**
- `d`: the size of each gate, from 1 to 16.
- `u` and `v`: the gates, one after the other, each with `d` times `d` entries. Both lists must hold one gate for each place in `out`.
- `out`: the places for the results, one for each pair.

**Result:** In each place of `out`, the overlap, or the error of the single function for that pair.

**It fails when:** `u` or `v` has the wrong length. Then the function returns a length error and writes nothing. A bad gate spoils only its own place.

**Method:** It cuts the list into chunks of at most 64 pairs and calls the single function for each pair.

### kron_batch

**In plain words:** Puts many pairs of one-qubit gates side by side in one call. You need it when you build a long list of two-qubit gates.

**Inputs:**
- `a` and `b`: the one-qubit gates. Both lists must hold one gate for each place in `out`.
- `out`: the places for the results, one for each pair.

**Result:** In each place of `out`, the 4 by 4 gate, or the error of the single function for that pair.

**It fails when:** `a` or `b` has the wrong length. Then the function returns a length error and writes nothing. A bad gate spoils only its own place.

**Method:** It cuts the list into chunks of at most 64 pairs and calls the single function for each pair.

### batch_kernel

**In plain words:** Tells you the name of the code that does the batch work. Today the name is "scalar". The name never changes the numbers.

**Result:** The text "scalar".

### force_scalar_kernel

**In plain words:** Turns the scalar code on for the batch work, for tests. It never changes the numbers.

**Result:** Nothing. The call force_scalar_kernel(true) makes batch_kernel return "scalar".

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
