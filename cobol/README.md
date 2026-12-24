# ricemath-unitary for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-unitary/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-unitary/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-unitary/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-unitary/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-unitary/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-unitary/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-unitary/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-unitary/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#fortran) | [COBOL](https://github.com/ricemath/ricemath-unitary/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-unitary/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-unitary/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-unitary/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#vb)

This folder lets a COBOL program use the library.
It works with gates on one quantum bit (a qubit) and on two qubits.
It builds gates, compares them and splits them into simple parts.

COBOL calls the C library of ricemath-unitary. The folder has the copybooks that give the C structures their COBOL form, a test and an example.
The source is in the [cobol folder](https://github.com/ricemath/ricemath-unitary/tree/main/cobol).

## How to install it

You need GnuCOBOL 3 or later (`cobc`) and the C library of ricemath-unitary.
The [C page](https://github.com/ricemath/ricemath-unitary/blob/main/docs/c-api.md) tells how to get the C library.

1. Get the source folder.
2. Copy the three files of `cobol/copybooks` next to your program: `RMUSTAT.cpy` (status codes), `RMUTYPES.cpy` (double precision) and `RMUTYPES32.cpy` (single precision).
3. Add `COPY RMUSTAT.` and `COPY RMUTYPES.` to the `WORKING-STORAGE SECTION` of your program.
4. Build with the library, for example:

```text
cobc -x -free -fstatic-call -I cobol/copybooks -o example cobol/examples/example.cob -Ltarget/release -lricemath_unitary_capi -Q -Wl,-rpath,target/release
```

To run the tests of this folder, run `bash cobol/run_tests.sh`.

## Example

The program builds the gate that turns one qubit by pi/2 about the X axis, and shows the first row.

```cobol
*> Builds the gate rx(pi/2) and shows its first row, then reads the library version.
IDENTIFICATION DIVISION.
PROGRAM-ID. EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMUSTAT.
COPY RMUTYPES.
01 THETA COMP-2 VALUE 1.5707963267948966.
01 STATUS-CODE BINARY-LONG.
01 SHOWN PIC -9.9999999999.
01 VERSION-PTR USAGE POINTER.
LINKAGE SECTION.
01 VERSION-TEXT PIC X(16).
PROCEDURE DIVISION.
MAIN.
    CALL "rm_unitary_rx" USING BY VALUE THETA
        BY REFERENCE RM-MAT2 RM-ERROR-DETAIL RETURNING STATUS-CODE
    IF STATUS-CODE NOT = RM-UNITARY-OK
        DISPLAY "rx failed with status " STATUS-CODE
        MOVE 1 TO RETURN-CODE
        STOP RUN
    END-IF
    MOVE RM-MAT2-RE(1, 1) TO SHOWN
    DISPLAY "row 1, column 1: re " SHOWN
    MOVE RM-MAT2-IM(1, 1) TO SHOWN
    DISPLAY "row 1, column 1: im " SHOWN
    MOVE RM-MAT2-RE(1, 2) TO SHOWN
    DISPLAY "row 1, column 2: re " SHOWN
    MOVE RM-MAT2-IM(1, 2) TO SHOWN
    DISPLAY "row 1, column 2: im " SHOWN
    CALL "rm_unitary_version" RETURNING VERSION-PTR
    SET ADDRESS OF VERSION-TEXT TO VERSION-PTR
    IF VERSION-TEXT(1:1) NOT = SPACE
        DISPLAY "version text found"
    END-IF
    STOP RUN.
```

Output:

```text
row 1, column 1: re  0.7071067811
row 1, column 1: im  0.0000000000
row 1, column 2: re  0.0000000000
row 1, column 2: im -0.7071067811
version text found
```

A second call uses a count of CNOT gates. With `c` = 0.5, 0.3, 0.1 and `tol` = 0.000000001, `rm_unitary_cnot_count_from_weyl` gives status 0 and count 3. With `tol` = -1.0 it gives status 513, kind 1 and the field `tol`.

## Matrices and results

Every call is `CALL "rm_unitary_<name>" USING ... RETURNING status`.
A number is a `COMP-2` (double precision). Pass a plain number `BY VALUE` and every structure `BY REFERENCE`.
A matrix is a table of `re` and `im` pairs in row order: `RM-MAT2-RE(1, 2)` is the real part of row 1, column 2.
`RM-MAT4` is the same for 4 by 4. Angles are in radians.
The copybook `RMUTYPES32.cpy` has the single precision form (names end in `32`); call `rm_unitary_<name>_f32` with it.
A function that gives a count or a yes or no gives a `BINARY-LONG`: for a yes or no, 1 is yes and 0 is no.

## How to read an error

Each call gives a status. A status of 0 (`RM-UNITARY-OK`) is success. Any other value is an error, and the result is not set.
The error does not stop your program: check the status after each call.

```cobol
CALL "rm_unitary_error_kind" USING BY VALUE STATUS-CODE RETURNING KIND
```

`KIND` is `RM-UNITARY-INVALID-INPUT` (1, an input is wrong, for example not a number, or not unitary), `RM-UNITARY-NO-VALUE` (2, the result has no value, for example it is too big), `RM-UNITARY-NULL-POINTER` (3) or `RM-UNITARY-PANIC` (4).
Pass `RM-ERROR-DETAIL` to learn more: `RM-DETAIL-FIELD` names the input that is wrong and `RM-DETAIL-REASON` says why.
Clear `RM-ERROR-DETAIL` with `MOVE LOW-VALUES` before the call. Text in it ends with a zero byte: change the zero bytes to spaces before you show it.

## Functions

### weyl_chamber

**In plain words:** Moves four phases into the Weyl chamber and gives the three coordinates of the gate. You need it when you already have the phases and want the coordinates.

`CALL "rm_unitary_weyl_chamber"` with BY REFERENCE phases RM-CHAMBER-REDUCTION RM-ERROR-DETAIL. Inputs: four phases in radians. Result: three coordinates in radians, with the list of moves that made them (`RM-CHAMBER-REDUCTION`). A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### frobenius_distance

**In plain words:** Tells you how far apart two gates are, as a plain distance. A global phase counts as a difference. You need it when the phase matters.

`CALL "rm_unitary_frobenius_distance"` with as `trace_overlap`. Inputs: d, the matrix `u` and the matrix `v`, each as d*d complex numbers in row order, with their lengths. Result: one `COMP-2`, 0 or more. A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### phase_invariant_distance

**In plain words:** Tells you how far apart two gates are, and it ignores the global phase. You need it when two gates that differ only by a global phase are the same for you.

`CALL "rm_unitary_phase_invariant_distance"` with as `trace_overlap`. Inputs: d, the matrix `u` and the matrix `v`, each as d*d complex numbers in row order, with their lengths. Result: one `COMP-2`, 0 or more; a global phase does not change it. A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### zxz_angles

**In plain words:** Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. You need it when a machine can do only these turns.

`CALL "rm_unitary_zxz_angles"` with BY REFERENCE u RM-EULER-ANGLES RM-ERROR-DETAIL. Inputs: a 2 by 2 unitary matrix. Result: the four angles theta, phi, lambda and phase in radians (`RM-EULER-ANGLES`). A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### u3_angles

**In plain words:** Gives the three angles that you need for the `u3` gate to make the same gate. You need it when a machine takes gates as `u3`.

`CALL "rm_unitary_u3_angles"` with BY REFERENCE u RM-EULER-ANGLES RM-ERROR-DETAIL. Inputs: a 2 by 2 unitary matrix. Result: the four angles theta, phi, lambda and phase in radians (`RM-EULER-ANGLES`). A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### zyz_angles

**In plain words:** Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. You need it when a machine can do only these turns.

`CALL "rm_unitary_zyz_angles"` with BY REFERENCE u RM-EULER-ANGLES RM-ERROR-DETAIL. Inputs: a 2 by 2 unitary matrix. Result: the four angles theta, phi, lambda and phase in radians (`RM-EULER-ANGLES`). A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### average_gate_fidelity

**In plain words:** Gives the average score of a real gate over all input states. You need it when a paper or a machine report uses this score.

`CALL "rm_unitary_average_gate_fidelity"` with as `trace_overlap`. Inputs: d, the matrix `u` and the matrix `v`, each as d*d complex numbers in row order, with their lengths. Result: one `COMP-2` from 0 to 1. A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### average_gate_infidelity

**In plain words:** Gives the size of the error of a real gate, as a number near 0 when the gate is good. You need it for small errors, where a fidelity near 1 loses digits.

`CALL "rm_unitary_average_gate_infidelity"` with as `trace_overlap`. Inputs: d, the matrix `u` and the matrix `v`, each as d*d complex numbers in row order, with their lengths. Result: one `COMP-2` from 0 to 1 (1 minus the fidelity). A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### process_fidelity

**In plain words:** Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1. You need it to rate a gate that a machine did.

`CALL "rm_unitary_process_fidelity"` with as `trace_overlap`. Inputs: d, the matrix `u` and the matrix `v`, each as d*d complex numbers in row order, with their lengths. Result: one `COMP-2` from 0 to 1. A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### canonical_gate

**In plain words:** Builds the core part of a two-qubit gate from three numbers. You need it to make a test gate, or to put back the core part after a KAK decomposition.

`CALL "rm_unitary_canonical_gate"` with BY VALUE a b c, BY REFERENCE RM-MAT4, RM-ERROR-DETAIL. Inputs: three strengths in radians. Result: a 4 by 4 matrix (`RM-MAT4`). A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### kron

**In plain words:** Puts two one-qubit gates side by side and gives one two-qubit gate. You need it when two gates act at the same time on two different qubits.

`CALL "rm_unitary_kron"` with BY REFERENCE a b RM-MAT4 RM-ERROR-DETAIL. Inputs: two 2 by 2 matrices. Result: a 4 by 4 matrix (`RM-MAT4`). A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### rx

**In plain words:** Builds the gate that turns one qubit about the X axis by an angle that you give. You need it when you build a circuit from simple turns.

`CALL "rm_unitary_rx"` with BY VALUE theta, BY REFERENCE RM-MAT2, RM-ERROR-DETAIL. Inputs: `theta` in radians, a finite number. Result: a 2 by 2 matrix (`RM-MAT2`). A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### ry

**In plain words:** Builds the gate that turns one qubit about the Y axis by an angle that you give. You need it when you build a circuit from simple turns.

`CALL "rm_unitary_ry"` with BY VALUE theta, BY REFERENCE RM-MAT2, RM-ERROR-DETAIL. Inputs: `theta` in radians. Result: a 2 by 2 matrix (`RM-MAT2`). A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### rz

**In plain words:** Builds the gate that turns one qubit about the Z axis by an angle that you give. You need it when you build a circuit from simple turns.

`CALL "rm_unitary_rz"` with BY VALUE theta, BY REFERENCE RM-MAT2, RM-ERROR-DETAIL. Inputs: `theta` in radians. Result: a 2 by 2 matrix (`RM-MAT2`). A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### u3

**In plain words:** Builds any one-qubit gate from three angles. You need it when a machine takes gates in the form of three angles.

`CALL "rm_unitary_u3"` with BY VALUE theta phi lambda, BY REFERENCE RM-MAT2, RM-ERROR-DETAIL. Inputs: three angles in radians. Result: a 2 by 2 matrix (`RM-MAT2`). A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### makhlin_from_weyl

**In plain words:** Turns the three Weyl coordinates of a gate into its three Makhlin numbers. You need it when you have the coordinates and not the matrix.

`CALL "rm_unitary_makhlin_from_weyl"` with BY REFERENCE c out RM-ERROR-DETAIL. Inputs: three Weyl coordinates in radians. Result: three numbers (g1, g2, g3), in a table of 3 `COMP-2`. A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### makhlin_invariants

**In plain words:** Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference. You need it to test if two two-qubit gates are of the same kind.

`CALL "rm_unitary_makhlin_invariants"` with BY REFERENCE u out RM-ERROR-DETAIL. Inputs: a 4 by 4 unitary matrix. Result: three numbers (g1, g2, g3), in a table of 3 `COMP-2`. A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### kak_decompose

**In plain words:** Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. You need it to build a two-qubit gate from the simple parts that a machine can do.

`CALL "rm_unitary_kak_decompose"` with BY REFERENCE u RM-KAK-DECOMPOSITION RM-ERROR-DETAIL. Inputs: a 4 by 4 unitary matrix. Result: a phase, four one-qubit gates and three coordinates in radians (`RM-KAK-DECOMPOSITION`). A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### kron_factor

**In plain words:** Splits a two-qubit gate that does not entangle into its two one-qubit gates. You need it to find what each qubit does alone.

`CALL "rm_unitary_kron_factor"` with BY REFERENCE u RM-LOCAL-FACTORS RM-ERROR-DETAIL. Inputs: a 4 by 4 matrix that is a product of two one-qubit gates. Result: a phase and two 2 by 2 gates (`RM-LOCAL-FACTORS`). A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### trace_overlap

**In plain words:** Gives one complex number that tells how much two gates agree. You need it as a base for the other scores.

`CALL "rm_unitary_trace_overlap"` with BY VALUE d, BY REFERENCE u, BY VALUE length, BY REFERENCE v, BY VALUE length, BY REFERENCE out RM-ERROR-DETAIL. Inputs: d, the matrix `u` and the matrix `v`, each as d*d complex numbers in row order, with their lengths. Result: one complex number, the trace of u-dagger times v. A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### unitarity_defect

**In plain words:** Tells you how far a matrix is from a valid gate. You need it to see if a matrix is good enough before you use it.

`CALL "rm_unitary_unitarity_defect"` with BY VALUE d, BY REFERENCE u, BY VALUE length, BY REFERENCE out RM-ERROR-DETAIL. Inputs: d (the size, 1 to 16), the matrix `u` as d*d complex numbers in row order, its length d*d. Result: one `COMP-2`: how far `u` is from a unitary matrix (0 is exact). A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### from_magic_basis

**In plain words:** Takes a gate that is written in the magic basis and gives it back in the usual basis. You need it to undo `magic_basis`.

`CALL "rm_unitary_from_magic_basis"` with BY REFERENCE y RM-MAT4 RM-ERROR-DETAIL. Inputs: a 4 by 4 matrix in the magic basis. Result: a 4 by 4 matrix (`RM-MAT4`). A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### magic_basis

**In plain words:** Writes a two-qubit gate in the magic basis. You need it when you study how much a gate entangles the qubits.

`CALL "rm_unitary_magic_basis"` with BY REFERENCE u RM-MAT4 RM-ERROR-DETAIL. Inputs: a 4 by 4 matrix. Result: a 4 by 4 matrix (`RM-MAT4`). A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### special_unitary

**In plain words:** Removes the global phase of a two-qubit gate, so that its determinant is 1. You need it before work that needs this form. It also cleans a gate that has small rounding errors.

`CALL "rm_unitary_special_unitary"` with BY REFERENCE u x g RM-ERROR-DETAIL. Inputs: a 4 by 4 unitary matrix. Result: a 4 by 4 matrix `x` of determinant 1, and the phase factor `g` (one `COMP-2`). A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### symmetric_unitary_eigen

**In plain words:** Finds the hidden phases of a symmetric two-qubit matrix. You need it as a step to find the Weyl chamber point of a gate.

`CALL "rm_unitary_symmetric_unitary_eigen"` with BY REFERENCE m RM-SYMMETRIC-EIGEN RM-ERROR-DETAIL. Inputs: a 4 by 4 symmetric unitary matrix. Result: four phases in radians and a real 4 by 4 matrix of vectors (`RM-SYMMETRIC-EIGEN`). A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### weyl_coordinates

**In plain words:** Tells where a two-qubit gate is in the Weyl chamber. You need it to know how much the gate entangles the qubits, or to see if two gates are the same up to one-qubit gates.

`CALL "rm_unitary_weyl_coordinates"` with BY REFERENCE u out RM-ERROR-DETAIL. Inputs: a 4 by 4 unitary matrix. Result: three Weyl coordinates in radians, in a table of 3 `COMP-2`. A wrong input gives a status of kind 1 and `RM-DETAIL-FIELD` names it.

### More functions

These functions are in the C library and have the same call form. Each takes the input first and the result and `RM-ERROR-DETAIL` last (`RM-MAT4` for a 4 by 4 result). `c` and `e` are each three Weyl coordinates in radians (a table of 3 `COMP-2`). A matrix `u` is a 4 by 4 complex matrix (`RM-MAT4`) and `a` is a 2 by 2 complex matrix (`RM-MAT2`). `tol` is a small limit, a `COMP-2` that you pass `BY VALUE`. A wrong input (not a number, or not unitary, or a negative `tol`) gives a status of kind 1; the function that gives a count or a yes or no gives a `BINARY-LONG`.

Gates (result: `RM-MAT4`):
- `rxx`, `ryy`, `rzz` (`theta` in radians): turn two qubits about XX, YY or ZZ.
- `cphase` (`phi` in radians): adds a phase to the state 11.
- `fsim` (`theta`, `phi` in radians): the fSim gate.
- `controlled` (`a`): a gate `a` on the second qubit, that works when the first qubit is 1.
- `three_cnot_circuit` (three angles in radians): the circuit with three CNOT gates.
- `synthesize` (`u`): a circuit with three CNOT gates for `u`.

One-qubit angles (input: `a`, result: four `COMP-2` in a table, or `RM-EULER-ANGLES`, in radians):
- `xyx_angles`, `xzx_angles`, `yzy_angles` give theta, phi, lambda and phase for the turn order of the name.
- `zsx_angles` and `psx_angles` give four numbers for the gate set Z, square root of X.

Weyl coordinates and counts:
- `mirror_weyl_coordinates` (`u`) and `mirror_from_weyl` (`c`): three coordinates in radians of the mirror gate.
- `three_cnot_angles` (`c`): three angles in radians for `three_cnot_circuit`.
- `cnot_count` (`u`, `tol`) and `cnot_count_from_weyl` (`c`, `tol`): how many CNOT gates a circuit needs (0 to 3, a `BINARY-LONG`).
- `is_perfect_entangler` (`c`): 1 when the gate can make a maximally entangled state, else 0.
- `locally_equivalent` (`u`, `v`, `tol`): 1 when one-qubit gates alone make the difference, else 0.
- `weyl_chamber` is above.

Entanglement and distance (result: one `COMP-2` unless noted):
- `entangling_power` (`u`) and `entangling_power_from_weyl` (`c`): how much the gate entangles, 0 to 2/9.
- `operator_entanglement` (`u`) and `operator_entanglement_from_weyl` (`c`): the operator entanglement, 0 to 1.
- `operator_schmidt_from_weyl` (`c`): four operator Schmidt numbers.
- `canonical_overlap` (`c`, `e`): a complex number (`RM-COMPLEX`).
- `canonical_process_fidelity` (`c`, `e`) and `canonical_average_gate_infidelity` (`c`, `e`): from 0 to 1.
- `diamond_distance_one_qubit` (`a`, `b`): the diamond distance of two one-qubit gates, 0 to 2.
- `diamond_distance_from_phases` (a table of phases in radians, with its length as `BINARY-DOUBLE UNSIGNED`): the diamond distance from the phases of a gate.

Library:
- `rm_unitary_version` gives a pointer to the version text, as the example shows.

Not in this language: frobenius_distance_batch, trace_overlap_batch, kron_batch, batch_kernel, force_scalar_kernel

The batch functions and the kernel switches are only in Rust: a COBOL program calls the single functions in a loop.

## Release notes

### Unreleased

The COBOL folder tests the whole C library against the reference files (30 more functions than before, with errors), and has this page.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
