# unitary, for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-unitary/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-unitary/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-unitary/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-unitary/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-unitary/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-unitary/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-unitary/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-unitary/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-unitary/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-unitary/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-unitary/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-unitary/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-unitary/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-unitary/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-unitary/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-unitary/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-unitary/blob/main/vb/README.md)

Quantum computers do their work with small steps called gates.
A gate is a table of numbers, and a computer program must often build, compare or take apart such tables.
This library does that work for gates on one quantum bit (a qubit) and on two qubits.
Engineers who write control software and compilers for quantum computers use it.
Scientists who test quantum hardware use it too.
Here is one example.
You ask a machine for a gate, and the machine does a slightly different gate.
This library tells you how close the real gate is to the gate that you wanted, as a number between 0 and 1.
It also splits a hard two-qubit gate into simple one-qubit gates and one core part.

The Fortran package is the module `ricemath_unitary`. It calls the C library of this project and works in double precision (`real(dp)`). It has 55 routines.

## Install

The Fortran module needs a Fortran compiler (gfortran 9 or newer), the [Fortran package manager](https://fpm.fortran-lang.org) `fpm`, and the C library of this project. No package is published yet, so you build from a checkout of the repository.

```sh
git clone https://github.com/ricemath/ricemath-unitary
cd ricemath-unitary
cargo build --release -p ricemath-unitary-capi
cd fortran
bash run_tests.sh
```

- **Use it in a program:** put your `.f90` file in the folder `fortran/example` and compile it with the module and the C library. Replace `quickstart` with the name of your file:

```sh
gfortran -o quickstart src/ricemath_unitary.f90 example/quickstart.f90 -L../target/release -lricemath_unitary_capi -Wl,-rpath,$PWD/../target/release
./quickstart
```

- **Use it as an fpm dependency:** add `ricemath_unitary = { path = "../ricemath-unitary/fortran" }` to the `[dependencies]` table of your `fpm.toml`, and give `fpm` the flag `--link-flag "-L<folder of the C library> -lricemath_unitary_capi"`.
- **Version:** `rm_version()` gives the version text of the C library.

## Quick start

A matrix is a Fortran array: `a(i,j)` is row `i`, column `j`. Every routine ends with an integer `status` (0 is success) and an optional `message`. No routine stops your program.

This program builds a gate and shows an error. The first call turns one qubit about the X axis by pi/2 radians. The second call has a NaN (not a number) angle, so it gives a status that is not 0.

```fortran
program quickstart
  use ricemath_unitary
  implicit none
  complex(dp) :: x(2, 2)
  real(dp) :: nan, zero
  integer :: status
  character(len=128) :: message

  ! A gate: turn one qubit about the X axis by pi/2 radians.
  call rm_rx(1.5707963267948966_dp, x, status)
  print '(a,i0)', 'status: ', status
  print '(a,f9.6,a,f9.6)', 'x(1,1) real: ', real(x(1, 1), dp), '  x(1,2) imaginary: ', aimag(x(1, 2))

  ! An error: the angle is NaN, so the call gives a status that is not 0.
  zero = 0.0_dp
  nan = zero / zero
  call rm_rx(nan, x, status, message)
  print '(a,i0)', 'status: ', status
  print '(a,a)', 'message: ', trim(message)
end program quickstart
```

Output:

```text
status: 0
x(1,1) real:  0.707107  x(1,2) imaginary: -0.707107
status: 257
message: must be finite
```

The file is `fortran/example/quickstart.f90`.

## How to read an error

- **`status`:** 0 means success. Any other value means that the call failed, and the result is not valid. The value 257 means that an argument is not valid (for example NaN or infinite, or a matrix that is not unitary). Other values mean that no result exists for valid inputs, or that the C library had an internal fault.
- **`message`:** text that says why. Give a `character(len=128)` variable to read it. It is blank when the call worked.
- Test the status and go on: `if (status /= 0) then ... end if`. Do not test the text.

## Functions

Each section has the plain words, the call, the inputs with units, the result and the cases where it fails. The last argument pair of every call is `status` and the optional `message`. A matrix of `complex(dp)` is column-major in Fortran, and the routine reads it as `a(row, column)`.

### rx

**In plain words:** Builds the gate that turns one qubit about the X axis by an angle that you give. You need it when you build a circuit from simple turns.

**Call:** `call rm_rx(theta, out, status, message)`

**Inputs:** `theta` in radians, any finite number (not NaN, not infinite).

**Result:** `out`. A 2 by 2 unitary matrix.

**It fails when:** `theta` is NaN or infinite.

### ry

**In plain words:** Builds the gate that turns one qubit about the Y axis by an angle that you give. You need it when you build a circuit from simple turns.

**Call:** `call rm_ry(theta, out, status, message)`

**Inputs:** `theta` in radians, any finite number.

**Result:** `out`. A 2 by 2 unitary matrix with real entries.

**It fails when:** `theta` is NaN or infinite.

### rz

**In plain words:** Builds the gate that turns one qubit about the Z axis by an angle that you give. You need it when you build a circuit from simple turns.

**Call:** `call rm_rz(theta, out, status, message)`

**Inputs:** `theta` in radians, any finite number.

**Result:** `out`. A 2 by 2 unitary matrix. Only its diagonal has values.

**It fails when:** `theta` is NaN or infinite.

### u3

**In plain words:** Builds any one-qubit gate from three angles. You need it when a machine takes gates in the form of three angles.

**Call:** `call rm_u3(theta, phi, lambda, out, status, message)`

**Inputs:** - `theta` in radians, any finite number. It sets how far the gate turns. - `phi` in radians, any finite number. It is the angle of the first phase. - `lambda` in radians, any finite number. It is the angle of the second phase.

**Result:** `out`. A 2 by 2 unitary matrix.

**It fails when:** one of the three angles is NaN or infinite.

### canonical_gate

**In plain words:** Builds the core part of a two-qubit gate from three numbers. You need it to make a test gate, or to put back the core part after a KAK decomposition.

**Call:** `call rm_canonical_gate(a, b, c, out, status, message)`

**Inputs:** - `a` in radians, any finite number. It is the strength of the XX interaction. - `b` in radians, any finite number. It is the strength of the YY interaction. - `c` in radians, any finite number. It is the strength of the ZZ interaction.

**Result:** `out`. A 4 by 4 unitary matrix.

**It fails when:** one of the three numbers is NaN or infinite.

### kron

**In plain words:** Puts two one-qubit gates side by side and gives one two-qubit gate. You need it when two gates act at the same time on two different qubits.

**Call:** `call rm_kron(a, b, out, status, message)`

**Inputs:** - `a`: a 2 by 2 matrix. It acts on the first qubit. Each entry must be finite. - `b`: a 2 by 2 matrix. It acts on the second qubit. Each entry must be finite.

**Result:** `out`. A 4 by 4 matrix, the Kronecker product of `a` and `b`.

**It fails when:** an entry of `a` or `b` is NaN or infinite. The function does not check that the matrices are unitary.

### special_unitary

**In plain words:** Removes the global phase of a two-qubit gate, so that its determinant is 1. You need it before work that needs this form. It also cleans a gate that has small rounding errors.

**Call:** `call rm_special_unitary(u, x, g, status, message)`

**Inputs:** `u`: a 4 by 4 matrix. Each entry must be finite. The matrix must be unitary within 2^-10.

**Result:** `x` (4 by 4 complex matrix) and `g` (real number, radians). A pair. The first item is the 4 by 4 matrix with determinant 1. The second item is the removed phase in radians, between -pi/4 and pi/4.

**It fails when:** an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when the clean-up does not converge.

### magic_basis

**In plain words:** Writes a two-qubit gate in the magic basis. You need it when you study how much a gate entangles the qubits.

**Call:** `call rm_magic_basis(u, out, status, message)`

**Inputs:** `u`: a 4 by 4 matrix. Each entry must be finite. It does not need to be unitary.

**Result:** `out`. A 4 by 4 matrix, the same gate in the magic basis.

**It fails when:** an entry of `u` is NaN or infinite.

### from_magic_basis

**In plain words:** Takes a gate that is written in the magic basis and gives it back in the usual basis. You need it to undo `magic_basis`.

**Call:** `call rm_from_magic_basis(u, out, status, message)`

**Inputs:** `y`: a 4 by 4 matrix in the magic basis. Each entry must be finite.

**Result:** `out`. A 4 by 4 matrix in the usual basis.

**It fails when:** an entry of `y` is NaN or infinite.

### symmetric_unitary_eigen

**In plain words:** Finds the hidden phases of a symmetric two-qubit matrix. You need it as a step to find the Weyl chamber point of a gate.

**Call:** `call rm_symmetric_unitary_eigen(u, out, status, message)`

**Inputs:** `m`: a 4 by 4 matrix. It must be unitary within 2^-10. It must also be symmetric: each pair of mirror entries must differ by at most 2^-10.

**Result:** `type(symmetric_eigen)` with the fields `phases` and `o`. Four phases in radians, from small to large, between -pi and pi. Also a real 4 by 4 matrix whose columns are the matching directions.

**It fails when:** an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when it is not symmetric within 2^-10.

### unitarity_defect

**In plain words:** Tells you how far a matrix is from a valid gate. You need it to see if a matrix is good enough before you use it.

**Call:** `call rm_unitarity_defect(n, u, out, status, message)`

**Inputs:** `n` is the size of the matrices (1 to 16). - `d`: the side of the matrix, from 1 to 16. It is not the number of qubits. - `u`: a list of d times d complex numbers, row-major. Each entry must be finite.

**Result:** A number with no unit. 0 means the matrix is exactly unitary. The other functions accept a matrix when the number is at most 2^-10. Given as `out`.

**It fails when:** `d` is 0 or more than 16, when the length of `u` is not d times d, or when an entry is NaN or infinite.

### trace_overlap

**In plain words:** Gives one complex number that tells how much two gates agree. You need it as a base for the other scores.

**Call:** `call rm_trace_overlap(n, u, v, out, status, message)`

**Inputs:** `n` is the size of the matrices (1 to 16). - `d`: the side of the matrices, from 1 to 16. - `u`: a list of d times d complex numbers, row-major. It must be unitary within 2^-10. - `v`: a list of d times d complex numbers, row-major. It must be unitary within 2^-10.

**Result:** A complex number. Its size is between 0 and d. The size is d when the gates are the same up to a global phase. Given as `out`.

**It fails when:** `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10.

### process_fidelity

**In plain words:** Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1. You need it to rate a gate that a machine did.

**Call:** `call rm_process_fidelity(n, u, v, out, status, message)`

**Inputs:** `n` is the size of the matrices (1 to 16). - `d`: the side of the matrices, from 1 to 16. It is not the number of qubits. - `u`: the wanted gate, d times d complex numbers, row-major, unitary within 2^-10. - `v`: the real gate, in the same form.

**Result:** A number from 0 to 1. 1 means the gates are the same up to a global phase. Given as `out`.

**It fails when:** `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10.

### average_gate_fidelity

**In plain words:** Gives the average score of a real gate over all input states. You need it when a paper or a machine report uses this score.

**Call:** `call rm_average_gate_fidelity(n, u, v, out, status, message)`

**Inputs:** `n` is the size of the matrices (1 to 16). - `d`: the side of the matrices, from 1 to 16. It is not the number of qubits. - `u`: the wanted gate, d times d complex numbers, row-major, unitary within 2^-10. - `v`: the real gate, in the same form.

**Result:** A number from 0 to 1. 1 means the gates are the same up to a global phase. Given as `out`.

**It fails when:** `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10.

### average_gate_infidelity

**In plain words:** Gives the size of the error of a real gate, as a number near 0 when the gate is good. You need it for small errors, where a fidelity near 1 loses digits.

**Call:** `call rm_average_gate_infidelity(n, u, v, out, status, message)`

**Inputs:** `n` is the size of the matrices (1 to 16). - `d`: the side of the matrices, from 1 to 16. It is not the number of qubits. - `u`: the wanted gate, d times d complex numbers, row-major, unitary within 2^-10. - `v`: the real gate, in the same form.

**Result:** A number from 0 to 1. 0 means the gates are the same up to a global phase. Given as `out`.

**It fails when:** `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10.

### frobenius_distance

**In plain words:** Tells you how far apart two gates are, as a plain distance. A global phase counts as a difference. You need it when the phase matters.

**Call:** `call rm_frobenius_distance(n, u, v, out, status, message)`

**Inputs:** `n` is the size of the matrices (1 to 16). - `d`: the side of the matrices, from 1 to 16. - `u`: the first gate, d times d complex numbers, row-major, unitary within 2^-10. - `v`: the second gate, in the same form.

**Result:** A distance with no unit, 0 or more. It is 0 only when the matrices are equal. Given as `out`.

**It fails when:** `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10.

### phase_invariant_distance

**In plain words:** Tells you how far apart two gates are, and it ignores the global phase. You need it when two gates that differ only by a global phase are the same for you.

**Call:** `call rm_phase_invariant_distance(n, u, v, out, status, message)`

**Inputs:** `n` is the size of the matrices (1 to 16). - `d`: the side of the matrices, from 1 to 16. - `u`: the first gate, d times d complex numbers, row-major, unitary within 2^-10. - `v`: the second gate, in the same form.

**Result:** A distance with no unit, 0 or more. It is 0 when the gates are the same up to a global phase. Given as `out`.

**It fails when:** `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10.

### zyz_angles

**In plain words:** Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. You need it when a machine can do only these turns.

**Call:** `call rm_zyz_angles(u, out, status, message)`

**Inputs:** `u`: a 2 by 2 matrix. Each entry must be finite. The matrix must be unitary within 2^-10.

**Result:** `type(euler_angles)` with the fields `theta`, `phi`, `lambda` and `phase` (radians). Four angles in radians: `theta` from 0 to pi; `phi`, `lambda` and `phase` from -pi (not included) to pi.

**It fails when:** an entry is NaN or infinite, or when the matrix is not unitary within 2^-10.

### u3_angles

**In plain words:** Gives the three angles that you need for the `u3` gate to make the same gate. You need it when a machine takes gates as `u3`.

**Call:** `call rm_u3_angles(u, out, status, message)`

**Inputs:** `u`: a 2 by 2 matrix. Each entry must be finite. The matrix must be unitary within 2^-10.

**Result:** `type(euler_angles)` with the fields `theta`, `phi`, `lambda` and `phase` (radians). Four angles in radians. `theta`, `phi` and `lambda` go into `u3`. `phase` is the global phase that is left.

**It fails when:** an entry is NaN or infinite, or when the matrix is not unitary within 2^-10.

### zxz_angles

**In plain words:** Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. You need it when a machine can do only these turns.

**Call:** `call rm_zxz_angles(u, out, status, message)`

**Inputs:** `u`: a 2 by 2 matrix. Each entry must be finite. The matrix must be unitary within 2^-10.

**Result:** `type(euler_angles)` with the fields `theta`, `phi`, `lambda` and `phase` (radians). Four angles in radians: `theta`, `phi`, `lambda` and `phase`.

**It fails when:** an entry is NaN or infinite, or when the matrix is not unitary within 2^-10.

### weyl_chamber

**In plain words:** Moves four phases into the Weyl chamber and gives the three coordinates of the gate. You need it when you already have the phases and want the coordinates.

**Call:** `call rm_weyl_chamber(phases, out, status, message)`

**Inputs:** `phases`: four angles in radians, in any order. Each must be finite. Half of their sum must be within 2^-10 of a multiple of pi.

**Result:** `type(chamber_reduction)` with the fields `theta`, `raw`, `c`, `move_kind`, `move_a`, `move_b` and `count`. The three coordinates (largest first, each in radians), the steps of the move and some middle values.

**It fails when:** a phase is NaN or infinite, or when half of the sum is not within 2^-10 of a multiple of pi.

### weyl_coordinates

**In plain words:** Tells where a two-qubit gate is in the Weyl chamber. You need it to know how much the gate entangles the qubits, or to see if two gates are the same up to one-qubit gates.

**Call:** `call rm_weyl_coordinates(u, out, status, message)`

**Inputs:** `u`: a 4 by 4 matrix. Each entry must be finite. The matrix must be unitary within 2^-10.

**Result:** `out`. Three numbers in radians, `c0`, `c1` and `c2`, with c0 at most pi/4, c0 at least c1, and c1 at least the size of c2. The identity gives 0, 0, 0.

**It fails when:** an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when a step does not converge.

### makhlin_invariants

**In plain words:** Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference. You need it to test if two two-qubit gates are of the same kind.

**Call:** `call rm_makhlin_invariants(u, out, status, message)`

**Inputs:** `u`: a 4 by 4 matrix. Each entry must be finite. The matrix must be unitary within 2^-10.

**Result:** `out`. Three numbers with no unit: the real part of G1, the imaginary part of G1 and G2. The identity gives 1, 0, 3.

**It fails when:** an entry is NaN or infinite, or when the matrix is not unitary within 2^-10.

### makhlin_from_weyl

**In plain words:** Turns the three Weyl coordinates of a gate into its three Makhlin numbers. You need it when you have the coordinates and not the matrix.

**Call:** `call rm_makhlin_from_weyl(c, out, status, message)`

**Inputs:** `c`: three numbers in radians. Each must be finite.

**Result:** `out`. Three numbers with no unit: the real part of G1, the imaginary part of G1 and G2.

**It fails when:** one of the three numbers is NaN or infinite.

### kak_decompose

**In plain words:** Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. You need it to build a two-qubit gate from the simple parts that a machine can do.

**Call:** `call rm_kak_decompose(u, out, status, message)`

**Inputs:** `u`: a 4 by 4 matrix. Each entry must be finite. The matrix must be unitary within 2^-10.

**Result:** `type(kak_decomposition)` with the fields `phase`, `a0`, `a1`, `b0`, `b1` and `c`. A global phase in radians (from -pi, not included, to pi), four 2 by 2 matrices (`a0`, `a1`, `b0`, `b1`) and the three coordinates `c` of the core part.

**It fails when:** an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when a step does not converge.

### kron_factor

**In plain words:** Splits a two-qubit gate that does not entangle into its two one-qubit gates. You need it to find what each qubit does alone.

**Call:** `call rm_kron_factor(u, out, status, message)`

**Inputs:** `u`: a 4 by 4 matrix. Each entry must be finite. The matrix must be unitary within 2^-10. It must be a product of two one-qubit gates.

**Result:** `type(local_factors)` with the fields `phase`, `a` and `b`. A global phase in radians and two 2 by 2 matrices, `a` for the first qubit and `b` for the second. The pair (-a, -b) is also correct.

**It fails when:** an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when the gate is not a product of two one-qubit gates (for example the CNOT gate).

### Added functions

These routines are the Fortran form of more functions of the C library. Each one has a test against reference values in `fortran/test/reference_test.f90`. Each one gives a status that is not 0 for an invalid input.

### xyx_angles

**In plain words:** Splits a one-qubit gate into three turns about the X, Y and X axes and a global phase. Use it when a machine can turn only about these axes.

**Call:** `call rm_xyx_angles(u, out, status, message)`

**Inputs:** `u(2,2)` complex, a one-qubit gate.

**Result:** `out`, `type(euler_angles)`: `theta`, `phi`, `lambda` and `phase`, all in radians.

**It fails when:** `u` is not a unitary 2 by 2 matrix, or it has NaN or infinite entries.

### xzx_angles

**In plain words:** Splits a one-qubit gate into three turns about the X, Z and X axes and a global phase.

**Call:** `call rm_xzx_angles(u, out, status, message)`

**Inputs:** `u(2,2)` complex, a one-qubit gate.

**Result:** `out`, `type(euler_angles)`: `theta`, `phi`, `lambda` and `phase`, all in radians.

**It fails when:** `u` is not a unitary 2 by 2 matrix, or it has NaN or infinite entries.

### yzy_angles

**In plain words:** Splits a one-qubit gate into three turns about the Y, Z and Y axes and a global phase.

**Call:** `call rm_yzy_angles(u, out, status, message)`

**Inputs:** `u(2,2)` complex, a one-qubit gate.

**Result:** `out`, `type(euler_angles)`: `theta`, `phi`, `lambda` and `phase`, all in radians.

**It fails when:** `u` is not a unitary 2 by 2 matrix, or it has NaN or infinite entries.

### zsx_angles

**In plain words:** Writes a one-qubit gate with Z turns and the square-root-of-X gate (SX), the basis of many real machines. It gives the angles a2, a1, a0 and a global phase.

**Call:** `call rm_zsx_angles(u, out, status, message)`

**Inputs:** `u(2,2)` complex, a one-qubit gate.

**Result:** `out`, `type(sx_angles)`: `a2`, `a1`, `a0` and `phase`, all in radians.

**It fails when:** `u` is not a unitary 2 by 2 matrix, or it has NaN or infinite entries.

### psx_angles

**In plain words:** Writes a one-qubit gate with phase gates and the square-root-of-X gate (SX). It gives the angles a2, a1, a0 and a global phase.

**Call:** `call rm_psx_angles(u, out, status, message)`

**Inputs:** `u(2,2)` complex, a one-qubit gate.

**Result:** `out`, `type(sx_angles)`: `a2`, `a1`, `a0` and `phase`, all in radians.

**It fails when:** `u` is not a unitary 2 by 2 matrix, or it has NaN or infinite entries.

### rxx

**In plain words:** Builds the two-qubit gate that turns both qubits together about the X-X axis by an angle that you give.

**Call:** `call rm_rxx(theta, out, status, message)`

**Inputs:** `theta`, real, radians; finite.

**Result:** `out(4,4)` complex, a unitary matrix.

**It fails when:** `theta` is NaN or infinite.

### ryy

**In plain words:** Builds the two-qubit gate that turns both qubits together about the Y-Y axis by an angle that you give.

**Call:** `call rm_ryy(theta, out, status, message)`

**Inputs:** `theta`, real, radians; finite.

**Result:** `out(4,4)` complex, a unitary matrix.

**It fails when:** `theta` is NaN or infinite.

### rzz

**In plain words:** Builds the two-qubit gate that turns both qubits together about the Z-Z axis by an angle that you give.

**Call:** `call rm_rzz(theta, out, status, message)`

**Inputs:** `theta`, real, radians; finite.

**Result:** `out(4,4)` complex, a unitary matrix.

**It fails when:** `theta` is NaN or infinite.

### fsim

**In plain words:** Builds the fSim gate, a two-qubit gate that swaps part of the state and adds a phase. Many superconducting machines run it.

**Call:** `call rm_fsim(theta, phi, out, status, message)`

**Inputs:** `theta` and `phi`, real, radians; both finite.

**Result:** `out(4,4)` complex, a unitary matrix.

**It fails when:** `theta` or `phi` is NaN or infinite.

### cphase

**In plain words:** Builds the controlled-phase gate. It adds a phase to the state where both qubits are 1 and leaves the other states as they are.

**Call:** `call rm_cphase(phi, out, status, message)`

**Inputs:** `phi`, real, radians; finite.

**Result:** `out(4,4)` complex, a unitary matrix: the diagonal is 1, 1, 1 and exp(i phi).

**It fails when:** `phi` is NaN or infinite.

### controlled

**In plain words:** Builds the two-qubit gate that applies a one-qubit gate to the second qubit when the first qubit is 1.

**Call:** `call rm_controlled(u, out, status, message)`

**Inputs:** `u(2,2)` complex, a one-qubit gate.

**Result:** `out(4,4)` complex, a unitary matrix.

**It fails when:** `u` is not a unitary 2 by 2 matrix, or it has NaN or infinite entries.

### entangling_power_from_weyl

**In plain words:** Tells how much a two-qubit gate entangles the qubits, from its Weyl coordinates (the three numbers that name its kind).

**Call:** `call rm_entangling_power_from_weyl(c, out, status, message)`

**Inputs:** `c(3)`, real, radians; the Weyl coordinates.

**Result:** `out`, real, no unit; from 0 to 2/9.

**It fails when:** A coordinate is NaN or infinite.

### entangling_power

**In plain words:** Tells how much a two-qubit gate entangles the qubits. It is 0 for a gate that makes no entanglement.

**Call:** `call rm_entangling_power(u, out, status, message)`

**Inputs:** `u(4,4)` complex, a two-qubit gate.

**Result:** `out`, real, no unit; from 0 to 2/9.

**It fails when:** `u` is not a unitary 4 by 4 matrix, or it has NaN or infinite entries.

### locally_equivalent

**In plain words:** Tells if two two-qubit gates are the same kind of gate, that is, if they differ only by one-qubit gates before and after.

**Call:** `call rm_locally_equivalent(u, v, tol, out, status, message)`

**Inputs:** `u(4,4)` and `v(4,4)` complex; `tol` real, no unit, not negative and finite.

**Result:** `out`, logical: true when the gates are of the same kind within `tol`.

**It fails when:** `u` or `v` is not a unitary 4 by 4 matrix, or `tol` is negative, NaN or infinite.

### operator_schmidt_from_weyl

**In plain words:** Gives the four operator Schmidt weights of a two-qubit gate from its Weyl coordinates. They show how the gate splits into one-qubit parts.

**Call:** `call rm_operator_schmidt_from_weyl(c, out, status, message)`

**Inputs:** `c(3)`, real, radians; the Weyl coordinates.

**Result:** `out(4)`, real, no unit; the weights, which add up to 1.

**It fails when:** A coordinate is NaN or infinite.

### operator_entanglement_from_weyl

**In plain words:** Gives the operator entanglement of a two-qubit gate from its Weyl coordinates. It is 0 for a gate of two one-qubit gates.

**Call:** `call rm_operator_entanglement_from_weyl(c, out, status, message)`

**Inputs:** `c(3)`, real, radians; the Weyl coordinates.

**Result:** `out`, real, no unit.

**It fails when:** A coordinate is NaN or infinite.

### operator_entanglement

**In plain words:** Gives the operator entanglement of a two-qubit gate. It is 0 for a gate of two one-qubit gates.

**Call:** `call rm_operator_entanglement(u, out, status, message)`

**Inputs:** `u(4,4)` complex, a two-qubit gate.

**Result:** `out`, real, no unit.

**It fails when:** `u` is not a unitary 4 by 4 matrix, or it has NaN or infinite entries.

### diamond_distance_one_qubit

**In plain words:** Gives the diamond distance of two one-qubit gates: the largest difference that any input state can show between them. Use it for a worst-case error.

**Call:** `call rm_diamond_distance_one_qubit(u, v, out, status, message)`

**Inputs:** `u(2,2)` and `v(2,2)` complex, one-qubit gates.

**Result:** `out`, real, no unit; from 0 to 2.

**It fails when:** `u` or `v` is not a unitary 2 by 2 matrix.

### diamond_distance_from_phases

**In plain words:** Gives the diamond distance between a gate and the identity from the eigenphases of the gate.

**Call:** `call rm_diamond_distance_from_phases(phases, out, status, message)`

**Inputs:** `phases(:)`, real, radians; one or more finite numbers.

**Result:** `out`, real, no unit; from 0 to 2.

**It fails when:** The list is empty, or a phase is NaN or infinite.

### canonical_overlap

**In plain words:** Gives the overlap (the trace of U times the conjugate transpose of V) of two canonical two-qubit gates, from their Weyl coordinates.

**Call:** `call rm_canonical_overlap(c, e, out, status, message)`

**Inputs:** `c(3)` and `e(3)`, real, radians; the Weyl coordinates of the two gates.

**Result:** `out`, complex, no unit; its size is up to 4.

**It fails when:** A coordinate is NaN or infinite.

### canonical_process_fidelity

**In plain words:** Scores how close two canonical two-qubit gates are, from their Weyl coordinates, as a number from 0 to 1.

**Call:** `call rm_canonical_process_fidelity(c, e, out, status, message)`

**Inputs:** `c(3)` and `e(3)`, real, radians.

**Result:** `out`, real, no unit; from 0 to 1.

**It fails when:** A coordinate is NaN or infinite.

### canonical_average_gate_infidelity

**In plain words:** Gives the average error of one canonical two-qubit gate for another, from their Weyl coordinates. It stays exact when the error is very small.

**Call:** `call rm_canonical_average_gate_infidelity(c, e, out, status, message)`

**Inputs:** `c(3)` and `e(3)`, real, radians.

**Result:** `out`, real, no unit; 0 for equal gates.

**It fails when:** A coordinate is NaN or infinite.

### three_cnot_angles

**In plain words:** Gives the three angles of a circuit with three CNOT gates that makes the two-qubit gate with the Weyl coordinates that you give.

**Call:** `call rm_three_cnot_angles(c, out, status, message)`

**Inputs:** `c(3)`, real, radians; the Weyl coordinates.

**Result:** `out(3)`, real, radians.

**It fails when:** A coordinate is NaN or infinite.

### three_cnot_circuit

**In plain words:** Builds the matrix of the three-CNOT circuit from its three angles.

**Call:** `call rm_three_cnot_circuit(angles, out, status, message)`

**Inputs:** `angles(3)`, real, radians; finite.

**Result:** `out(4,4)` complex, a unitary matrix.

**It fails when:** An angle is NaN or infinite.

### synthesize

**In plain words:** Rebuilds a two-qubit gate from three CNOT gates and one-qubit gates, and gives the matrix of the circuit. Use it to check a decomposition.

**Call:** `call rm_synthesize(u, out, status, message)`

**Inputs:** `u(4,4)` complex, a two-qubit gate.

**Result:** `out(4,4)` complex, a unitary matrix equal to `u` up to rounding.

**It fails when:** `u` is not a unitary 4 by 4 matrix, or it has NaN or infinite entries.

### mirror_weyl_coordinates

**In plain words:** Gives the Weyl coordinates of a two-qubit gate followed by a SWAP gate (the mirror gate).

**Call:** `call rm_mirror_weyl_coordinates(u, out, status, message)`

**Inputs:** `u(4,4)` complex, a two-qubit gate.

**Result:** `out(3)`, real, radians.

**It fails when:** `u` is not a unitary 4 by 4 matrix, or it has NaN or infinite entries.

### mirror_from_weyl

**In plain words:** Gives the Weyl coordinates of a two-qubit gate followed by a SWAP gate, from the Weyl coordinates of the gate.

**Call:** `call rm_mirror_from_weyl(c, out, status, message)`

**Inputs:** `c(3)`, real, radians.

**Result:** `out(3)`, real, radians.

**It fails when:** A coordinate is NaN or infinite.

### cnot_count_from_weyl

**In plain words:** Tells how many CNOT gates a two-qubit gate needs (0 to 3), from its Weyl coordinates.

**Call:** `call rm_cnot_count_from_weyl(c, tol, out, status, message)`

**Inputs:** `c(3)`, real, radians; `tol`, real, no unit, not negative and finite.

**Result:** `out`, integer from 0 to 3.

**It fails when:** A coordinate is NaN or infinite, or `tol` is negative, NaN or infinite.

### cnot_count

**In plain words:** Tells how many CNOT gates a two-qubit gate needs (0 to 3).

**Call:** `call rm_cnot_count(u, tol, out, status, message)`

**Inputs:** `u(4,4)` complex; `tol`, real, no unit, not negative and finite.

**Result:** `out`, integer from 0 to 3.

**It fails when:** `u` is not a unitary 4 by 4 matrix, or `tol` is negative, NaN or infinite.

### is_perfect_entangler

**In plain words:** Tells if a two-qubit gate can turn a product state into a maximally entangled state, from its Weyl coordinates.

**Call:** `call rm_is_perfect_entangler(c, out, status, message)`

**Inputs:** `c(3)`, real, radians.

**Result:** `out`, logical.

**It fails when:** A coordinate is NaN or infinite.

Here is one program that calls some of these routines. It is the file `fortran/example/added.f90`.

```fortran

program added
  use ricemath_unitary
  implicit none
  complex(dp) :: g(4, 4)
  real(dp) :: c(3), r, m(3)
  integer :: status, n
  logical :: flag
  type(sx_angles) :: s
  complex(dp) :: x(2, 2)
  real(dp) :: bad(3)

  c = [0.7853981633974483_dp, 0.0_dp, 0.0_dp]
  call rm_cnot_count_from_weyl(c, 1.0e-9_dp, n, status)
  print '(a,i0,a,i0)', 'cnot_count_from_weyl: ', n, ' status ', status
  call rm_is_perfect_entangler(c, flag, status)
  print '(a,l1)', 'is_perfect_entangler: ', flag
  call rm_entangling_power_from_weyl(c, r, status)
  print '(a,f9.6)', 'entangling_power_from_weyl: ', r
  call rm_mirror_from_weyl(c, m, status)
  print '(a,3f9.6)', 'mirror_from_weyl: ', m
  call rm_rzz(1.5707963267948966_dp, g, status)
  print '(a,f9.6,a,f9.6)', 'rzz(pi/2) entry (1,1): ', real(g(1, 1), dp), ' ', aimag(g(1, 1))
  call rm_rx(1.5707963267948966_dp, x, status)
  call rm_zsx_angles(x, s, status)
  print '(a,4f10.6)', 'zsx_angles of rx(pi/2): ', s%a2, s%a1, s%a0, s%phase
  call rm_canonical_process_fidelity(c, [0.0_dp, 0.0_dp, 0.0_dp], r, status)
  print '(a,f9.6)', 'canonical_process_fidelity: ', r
  bad = 0.0_dp
  bad(1) = bad(1) / bad(2)
  call rm_cnot_count_from_weyl(bad, 0.0_dp, n, status)
  print '(a,i0)', 'cnot_count_from_weyl with NaN: status ', status
end program added
```

Output:

```text
cnot_count_from_weyl: 1 status 0
is_perfect_entangler: T
entangling_power_from_weyl:  0.222222
mirror_from_weyl:  0.785398 0.785398 0.000000
rzz(pi/2) entry (1,1):  0.707107 -0.707107
zsx_angles of rx(pi/2):   1.570796 -1.570796  1.570796 -1.570796
canonical_process_fidelity:  0.500000
cnot_count_from_weyl with NaN: status 257
```

### Other routines

- `rm_version()` is a function. It gives the version text of the C library.

## Number types

- **`dp`:** the kind of the real and complex numbers, double precision (`c_double`).
- **`complex(dp) :: a(2,2)`:** a one-qubit gate. **`a(4,4)`:** a two-qubit gate. The row index is 2 times the first qubit plus the second qubit, plus 1.
- **Result types with fields:** `euler_angles`, `sx_angles`, `local_factors`, `kak_decomposition`, `symmetric_eigen` and `chamber_reduction`. Each function section lists the fields.
- This module has no single-precision (`real(sp)`) form.

## Accuracy

Each routine gives the result of the C library without change. The tests of the Fortran folder compare each routine with reference values that were computed with mpmath (a library for numbers with many digits) at 60 digits, and with a second calculation. A result must be inside the bound of its test row. The bound is `k * eps * scale` with `eps` of 2.2e-16.

## Release notes

The notes are from the [full CHANGELOG.md](https://github.com/ricemath/ricemath-unitary/blob/main/CHANGELOG.md). They show only what a user of Fortran can see. The newest note is first.

- **Unreleased:** the Fortran module has 29 more routines: the Euler angles in the X-Y-X, X-Z-X, Y-Z-Y, Z-SX and P-SX forms, the gates `rxx`, `ryy`, `rzz`, `fsim` and `controlled`, the entangling power, the operator entanglement, the diamond distance, the canonical fidelities, the three-CNOT circuit and `synthesize`, the mirror gate, the CNOT count and the test for a perfect entangler. This page is new.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-unitary/issues).

## Technical notes

- The module is `fortran/src/ricemath_unitary.f90`. It uses `iso_c_binding` and calls the functions `rm_unitary_*` of the C library. A matrix is packed to row-major pairs of doubles for the call, and read back to a Fortran array.
- The tests are in `fortran/test/`. `unitary_test.f90` checks identities. `replay_test.f90` compares the bits of the results with the C library. `reference_test.f90` reads the files of `tests/data/` in place.
- This page is checked by `tools/check_pages.py`.

Not in this language: batch_kernel, force_scalar_kernel, frobenius_distance_batch, kron_batch, trace_overlap_batch.
The batch functions are in the Rust library only.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
