# ricemath-unitary, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-unitary/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-unitary/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-unitary/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-unitary/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-unitary/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-unitary/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-unitary/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-unitary/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#vb)

Quantum computers do their work with small steps called gates.
A gate is a table of numbers, and a computer program must often build, compare or take apart such tables.
This library does that work for gates on one quantum bit (a qubit) and on two qubits.
Engineers who write control software and compilers for quantum computers use it.
Scientists who test quantum hardware use it too.
Here is one example.
You ask a machine for a gate, and the machine does a slightly different gate.
This library tells you how close the real gate is to the gate that you wanted, as a number between 0 and 1.
It also splits a hard two-qubit gate into simple one-qubit gates and one core part.

The package name is `ricemath-unitary`. You call every function as `ricemath.unitary.<name>`.
This page is for MATLAB and Octave. Each function has its own section below.

## Install

The package is not in a registry and is not on the MATLAB File Exchange. You build it from a checkout of the repository.

- **Octave:** version 8.0.0 or newer. The gate builds and tests the package on Linux with Octave.
- **MATLAB:** build the MEX file with `mex -R2017b`. The gate has no MATLAB licence, so no MATLAB version is tested here.
- **Build tools:** a Rust toolchain (`cargo`), a C compiler and, for Octave, `mkoctfile`.

Build the C library and the MEX file from the repository root (Octave):

```sh
cargo build --offline --locked -j 2 --release -p ricemath-unitary-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_unitary_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_unitary_mex.mex
```

For MATLAB, run the same `cargo` build and then:

```sh
mex -R2017b CFLAGS="-std=c99 -Wall -Wextra -Werror" -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_unitary_capi.a -ldl -lpthread -lm -output target/matlab/ricemath_unitary_mex
```

The import line adds the folders to the path (MATLAB and Octave):

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

## Quick start

Words used on this page are explained in [Words to know](#words-to-know).

A complete program that gets a result:

```matlab
x = ricemath.unitary.rx(0.5);
fidelity = ricemath.unitary.process_fidelity(2, ...
    reshape(transpose(x.m), 1, []), reshape(transpose(eye(2)), 1, []));
fprintf('process fidelity: %.12g\n', fidelity);
```

Printed result:

```text
process fidelity: 0.938791280945
```

A complete program that shows an error. The first call throws, and the program catches it. The second call uses the two-output form and does not throw:

```matlab
try
    ricemath.unitary.rx(Inf);
catch err
    disp(err.identifier);
    disp(err.message);
end
[result, err] = ricemath.unitary.rx(Inf);
disp(isempty(result));
disp(err.kind_name);
disp(err.field);
```

Printed result:

```text
ricemath:unitary:invalid_input
invalid input theta: must be finite
1
invalid_input
theta
```

A longer program. It is the file `matlab/examples/example.m`. A test runs it and compares its printed result with the block after it.

```matlab
% EXAMPLE Gates, Weyl coordinates, KAK, fidelity, and a two-output error.
% Copyright (c) 2026 Kevin J. Rice
x = ricemath.unitary.rx(0.5);
gate = ricemath.unitary.canonical_gate(0.1, 0.2, 0.3);
coords = ricemath.unitary.weyl_coordinates(gate.m);
kak = ricemath.unitary.kak_decompose(gate.m);
flat = reshape(transpose(x.m), 1, []);
identity = reshape(transpose(eye(2)), 1, []);
fidelity = ricemath.unitary.process_fidelity(2, flat, identity);
[empty_result, err] = ricemath.unitary.process_fidelity(17, flat, identity);
fprintf('rx: %.12g %.12g %.12g %.12g\n', ...
        real(x.m(1, 1)), imag(x.m(1, 1)), real(x.m(1, 2)), imag(x.m(1, 2)));
fprintf('weyl: %.12g %.12g %.12g\n', coords(1), coords(2), coords(3));
fprintf('kak: %.12g %.12g %.12g %.12g\n', ...
        kak.phase, kak.c(1), kak.c(2), kak.c(3));
fprintf('process fidelity: %.12g\n', fidelity);
fprintf('error: %.12g %.12g %s %s %s\n', ...
        err.status, err.code, err.kind_name, err.field, err.reason);
if ~isempty(empty_result)
    error('ricemath:pkg:example', 'error result was not empty');
end
```

<!-- expected output of matlab/examples/example.m -->
```text
rx: 0.968912421711 0 0 -0.247403959255
weyl: 0.3 0.2 0.1
kak: -2.55895928745e-20 0.3 0.2 0.1
process fidelity: 0.938791280945
error: 257 257 invalid_input d must be in 1 ..= MAX_DIM
```

## Functions

The index lists every function. Each name links to its section.

| Function | Call |
|---|---|
| [`rx`](#rx) | `ricemath.unitary.rx(theta)` |
| [`ry`](#ry) | `ricemath.unitary.ry(theta)` |
| [`rz`](#rz) | `ricemath.unitary.rz(theta)` |
| [`u3`](#u3) | `ricemath.unitary.u3(theta, phi, lambda)` |
| [`canonical_gate`](#canonical_gate) | `ricemath.unitary.canonical_gate(a, b, c)` |
| [`kron`](#kron) | `ricemath.unitary.kron(a, b)` |
| [`zyz_angles`](#zyz_angles) | `ricemath.unitary.zyz_angles(u)` |
| [`u3_angles`](#u3_angles) | `ricemath.unitary.u3_angles(u)` |
| [`zxz_angles`](#zxz_angles) | `ricemath.unitary.zxz_angles(u)` |
| [`magic_basis`](#magic_basis) | `ricemath.unitary.magic_basis(u)` |
| [`from_magic_basis`](#from_magic_basis) | `ricemath.unitary.from_magic_basis(y)` |
| [`symmetric_unitary_eigen`](#symmetric_unitary_eigen) | `ricemath.unitary.symmetric_unitary_eigen(m)` |
| [`weyl_chamber`](#weyl_chamber) | `ricemath.unitary.weyl_chamber(phases)` |
| [`weyl_coordinates`](#weyl_coordinates) | `ricemath.unitary.weyl_coordinates(u)` |
| [`makhlin_invariants`](#makhlin_invariants) | `ricemath.unitary.makhlin_invariants(u)` |
| [`makhlin_from_weyl`](#makhlin_from_weyl) | `ricemath.unitary.makhlin_from_weyl(c)` |
| [`kak_decompose`](#kak_decompose) | `ricemath.unitary.kak_decompose(u)` |
| [`kron_factor`](#kron_factor) | `ricemath.unitary.kron_factor(u)` |
| [`unitarity_defect`](#unitarity_defect) | `ricemath.unitary.unitarity_defect(d, u)` |
| [`trace_overlap`](#trace_overlap) | `ricemath.unitary.trace_overlap(d, u, v)` |
| [`process_fidelity`](#process_fidelity) | `ricemath.unitary.process_fidelity(d, u, v)` |
| [`average_gate_fidelity`](#average_gate_fidelity) | `ricemath.unitary.average_gate_fidelity(d, u, v)` |
| [`average_gate_infidelity`](#average_gate_infidelity) | `ricemath.unitary.average_gate_infidelity(d, u, v)` |
| [`frobenius_distance`](#frobenius_distance) | `ricemath.unitary.frobenius_distance(d, u, v)` |
| [`phase_invariant_distance`](#phase_invariant_distance) | `ricemath.unitary.phase_invariant_distance(d, u, v)` |
| [`special_unitary`](#special_unitary) | `ricemath.unitary.special_unitary(u)` |
| [`xyx_angles`](#xyx_angles) | `ricemath.unitary.xyx_angles(u)` |
| [`xzx_angles`](#xzx_angles) | `ricemath.unitary.xzx_angles(u)` |
| [`yzy_angles`](#yzy_angles) | `ricemath.unitary.yzy_angles(u)` |
| [`zsx_angles`](#zsx_angles) | `ricemath.unitary.zsx_angles(u)` |
| [`psx_angles`](#psx_angles) | `ricemath.unitary.psx_angles(u)` |
| [`rxx`](#rxx) | `ricemath.unitary.rxx(theta)` |
| [`ryy`](#ryy) | `ricemath.unitary.ryy(theta)` |
| [`rzz`](#rzz) | `ricemath.unitary.rzz(theta)` |
| [`cphase`](#cphase) | `ricemath.unitary.cphase(phi)` |
| [`fsim`](#fsim) | `ricemath.unitary.fsim(theta, phi)` |
| [`controlled`](#controlled) | `ricemath.unitary.controlled(u)` |
| [`entangling_power_from_weyl`](#entangling_power_from_weyl) | `ricemath.unitary.entangling_power_from_weyl(c)` |
| [`entangling_power`](#entangling_power) | `ricemath.unitary.entangling_power(u)` |
| [`locally_equivalent`](#locally_equivalent) | `ricemath.unitary.locally_equivalent(u, v, tol)` |
| [`operator_schmidt_from_weyl`](#operator_schmidt_from_weyl) | `ricemath.unitary.operator_schmidt_from_weyl(c)` |
| [`operator_entanglement_from_weyl`](#operator_entanglement_from_weyl) | `ricemath.unitary.operator_entanglement_from_weyl(c)` |
| [`operator_entanglement`](#operator_entanglement) | `ricemath.unitary.operator_entanglement(u)` |
| [`diamond_distance_one_qubit`](#diamond_distance_one_qubit) | `ricemath.unitary.diamond_distance_one_qubit(u, v)` |
| [`canonical_overlap`](#canonical_overlap) | `ricemath.unitary.canonical_overlap(c, e)` |
| [`canonical_process_fidelity`](#canonical_process_fidelity) | `ricemath.unitary.canonical_process_fidelity(c, e)` |
| [`canonical_average_gate_infidelity`](#canonical_average_gate_infidelity) | `ricemath.unitary.canonical_average_gate_infidelity(c, e)` |
| [`three_cnot_angles`](#three_cnot_angles) | `ricemath.unitary.three_cnot_angles(c)` |
| [`three_cnot_circuit`](#three_cnot_circuit) | `ricemath.unitary.three_cnot_circuit(angles)` |
| [`synthesize`](#synthesize) | `ricemath.unitary.synthesize(u)` |
| [`mirror_weyl_coordinates`](#mirror_weyl_coordinates) | `ricemath.unitary.mirror_weyl_coordinates(u)` |
| [`mirror_from_weyl`](#mirror_from_weyl) | `ricemath.unitary.mirror_from_weyl(c)` |
| [`cnot_count_from_weyl`](#cnot_count_from_weyl) | `ricemath.unitary.cnot_count_from_weyl(c, tol)` |
| [`cnot_count`](#cnot_count) | `ricemath.unitary.cnot_count(u, tol)` |
| [`is_perfect_entangler`](#is_perfect_entangler) | `ricemath.unitary.is_perfect_entangler(c)` |
| [`diamond_distance_from_phases`](#diamond_distance_from_phases) | `ricemath.unitary.diamond_distance_from_phases(phases)` |
| [`version`](#version) | `ricemath.unitary.version()` |

### `rx`

- **In plain words:** Builds the gate that turns one qubit about the X axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `ricemath.unitary.rx(theta)` or `[result, err] = ricemath.unitary.rx(theta)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | double or single; 1-by-1 | radian | turn angle | finite |

- **Result:** A struct with the field `m`: a complex matrix of class double or single. A 2 by 2 unitary matrix.
- **Errors:** `theta` is NaN or infinite. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
r = ricemath.unitary.rx(0.5);
disp(mat2str(r.m, 4));
```

Printed result:

```text
[0.9689+0i 0-0.2474i;0-0.2474i 0.9689+0i]
```

- **Method:** It forms cos(theta/2) and sin(theta/2) and puts them in the matrix of the X turn.

### `ry`

- **In plain words:** Builds the gate that turns one qubit about the Y axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `ricemath.unitary.ry(theta)` or `[result, err] = ricemath.unitary.ry(theta)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | double or single; 1-by-1 | radian | turn angle | finite |

- **Result:** A struct with the field `m`: a complex matrix of class double or single. A 2 by 2 unitary matrix with real entries.
- **Errors:** `theta` is NaN or infinite. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
r = ricemath.unitary.ry(0.5);
disp(mat2str(r.m, 4));
```

Printed result:

```text
[0.9689+0i -0.2474+0i;0.2474+0i 0.9689+0i]
```

- **Method:** It forms cos(theta/2) and sin(theta/2) and puts them in the matrix of the Y turn.

### `rz`

- **In plain words:** Builds the gate that turns one qubit about the Z axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `ricemath.unitary.rz(theta)` or `[result, err] = ricemath.unitary.rz(theta)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | double or single; 1-by-1 | radian | turn angle | finite |

- **Result:** A struct with the field `m`: a complex matrix of class double or single. A 2 by 2 unitary matrix. Only its diagonal has values.
- **Errors:** `theta` is NaN or infinite. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
r = ricemath.unitary.rz(0.5);
disp(mat2str(r.m, 4));
```

Printed result:

```text
[0.9689-0.2474i 0+0i;0+0i 0.9689+0.2474i]
```

- **Method:** It forms cos(theta/2) and sin(theta/2) and puts them on the diagonal as a phase pair.

### `u3`

- **In plain words:** Builds any one-qubit gate from three angles. You need it when a machine takes gates in the form of three angles.

- **Call:** `ricemath.unitary.u3(theta, phi, lambda)` or `[result, err] = ricemath.unitary.u3(theta, phi, lambda)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | double or single; 1-by-1 | radian | turn angle | finite |
  | `phi` | double or single; 1-by-1 | radian | angle | finite |
  | `lambda` | double or single; 1-by-1 | radian | angle | finite |

- **Result:** A struct with the field `m`: a complex matrix of class double or single. A 2 by 2 unitary matrix.
- **Errors:** One of the three angles is NaN or infinite. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
r = ricemath.unitary.u3(0.5, 0.2, 0.1);
disp(mat2str(r.m, 4));
```

Printed result:

```text
[0.9689+0i -0.2462-0.0247i;0.2425+0.04915i 0.9256+0.2863i]
```

- **Method:** It writes the standard three-angle matrix with cos(theta/2), sin(theta/2) and the two phases.

### `canonical_gate`

- **In plain words:** Builds the core part of a two-qubit gate from three numbers. You need it to make a test gate, or to put back the core part after a KAK decomposition.

- **Call:** `ricemath.unitary.canonical_gate(a, b, c)` or `[result, err] = ricemath.unitary.canonical_gate(a, b, c)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | double or single; 1-by-1 | radian | canonical coordinate | finite |
  | `b` | double or single; 1-by-1 | radian | canonical coordinate | finite |
  | `c` | double or single; 1-by-1 | radian | canonical coordinate | finite |

- **Result:** A struct with the field `m`: a complex matrix of class double or single. A 4 by 4 unitary matrix.
- **Errors:** One of the three numbers is NaN or infinite. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
r = ricemath.unitary.canonical_gate(0.1, 0.2, 0.3);
disp(mat2str(r.m, 4));
```

Printed result:

```text
[0.9506+0.294i 0+0i 0+0i 0.0295-0.09537i;0+0i 0.9127-0.2823i 0.08733+0.2823i 0+0i;0+0i 0.08733+0.2823i 0.9127-0.2823i 0+0i;0.0295-0.09537i 0+0i 0+0i 0.9506+0.294i]
```

- **Method:** It writes the matrix of exp(i (a XX + b YY + c ZZ)) in closed form.

### `kron`

- **In plain words:** Puts two one-qubit gates side by side and gives one two-qubit gate. You need it when two gates act at the same time on two different qubits.

- **Call:** `ricemath.unitary.kron(a, b)` or `[result, err] = ricemath.unitary.kron(a, b)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | double or single; 2-by-2, complex entries allowed | none | one-qubit gate matrix | finite entries; unitary within 2^-10 |
  | `b` | double or single; 2-by-2, complex entries allowed | none | one-qubit gate matrix | finite entries; unitary within 2^-10 |

- **Result:** A struct with the field `m`: a complex matrix of class double or single. A 4 by 4 matrix, the Kronecker product of `a` and `b`.
- **Errors:** An entry of `a` or `b` is NaN or infinite. The function does not check that the matrices are unitary. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
a = ricemath.unitary.rx(0.5);
a = a.m;
b = ricemath.unitary.ry(0.25);
b = b.m;
r = ricemath.unitary.kron(a, b);
disp(mat2str(r.m, 4));
```

Printed result:

```text
[0.9614+0i -0.1208+0i 0-0.2455i 0+0.03085i;0.1208+0i 0.9614+0i 0-0.03085i 0-0.2455i;0-0.2455i 0+0.03085i 0.9614+0i -0.1208+0i;0-0.03085i 0-0.2455i 0.1208+0i 0.9614+0i]
```

- **Method:** It multiplies each entry of `a` by the whole matrix `b`.

### `zyz_angles`

- **In plain words:** Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. You need it when a machine can do only these turns.

- **Call:** `ricemath.unitary.zyz_angles(u)` or `[result, err] = ricemath.unitary.zyz_angles(u)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | double or single; 2-by-2, complex entries allowed | none | gate matrix | finite entries; unitary within 2^-10 |

- **Result:** A struct with the fields `theta`, `phi`, `lambda`, `phase`. Four angles in radians: `theta` from 0 to pi; `phi`, `lambda` and `phase` from -pi (not included) to pi.
- **Errors:** An entry is NaN or infinite, or when the matrix is not unitary within 2^-10. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
u = ricemath.unitary.u3(0.5, 0.2, 0.1);
u = u.m;
r = ricemath.unitary.zyz_angles(u);
names = fieldnames(r);
for k = 1:numel(names)
    x = r.(names{k});
    if isstruct(x), x = x.m; end
    if iscell(x), x = numel(x); end
    fprintf('%s: %s\n', names{k}, mat2str(x, 6));
end
```

Printed result:

```text
theta: 0.5
phi: 0.2
lambda: 0.1
phase: 0.15
```

- **Method:** It removes the global phase with the determinant and reads the angles from the entries.

### `u3_angles`

- **In plain words:** Gives the three angles that you need for the `u3` gate to make the same gate. You need it when a machine takes gates as `u3`.

- **Call:** `ricemath.unitary.u3_angles(u)` or `[result, err] = ricemath.unitary.u3_angles(u)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | double or single; 2-by-2, complex entries allowed | none | gate matrix | finite entries; unitary within 2^-10 |

- **Result:** A struct with the fields `theta`, `phi`, `lambda`, `phase`. Four angles in radians. `theta`, `phi` and `lambda` go into `u3`. `phase` is the global phase that is left.
- **Errors:** An entry is NaN or infinite, or when the matrix is not unitary within 2^-10. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
u = ricemath.unitary.u3(0.5, 0.2, 0.1);
u = u.m;
r = ricemath.unitary.u3_angles(u);
names = fieldnames(r);
for k = 1:numel(names)
    x = r.(names{k});
    if isstruct(x), x = x.m; end
    if iscell(x), x = numel(x); end
    fprintf('%s: %s\n', names{k}, mat2str(x, 6));
end
```

Printed result:

```text
theta: 0.5
phi: 0.2
lambda: 0.1
phase: 0
```

- **Method:** It takes the Z-Y-Z angles and moves a part of the phase into the global phase.

### `zxz_angles`

- **In plain words:** Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. You need it when a machine can do only these turns.

- **Call:** `ricemath.unitary.zxz_angles(u)` or `[result, err] = ricemath.unitary.zxz_angles(u)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | double or single; 2-by-2, complex entries allowed | none | gate matrix | finite entries; unitary within 2^-10 |

- **Result:** A struct with the fields `theta`, `phi`, `lambda`, `phase`. Four angles in radians: `theta`, `phi`, `lambda` and `phase`.
- **Errors:** An entry is NaN or infinite, or when the matrix is not unitary within 2^-10. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
u = ricemath.unitary.u3(0.5, 0.2, 0.1);
u = u.m;
r = ricemath.unitary.zxz_angles(u);
names = fieldnames(r);
for k = 1:numel(names)
    x = r.(names{k});
    if isstruct(x), x = x.m; end
    if iscell(x), x = numel(x); end
    fprintf('%s: %s\n', names{k}, mat2str(x, 6));
end
```

Printed result:

```text
theta: 0.5
phi: 1.7708
lambda: -1.4708
phase: 0.15
```

- **Method:** It uses the Z-Y-Z split and moves the axis of the middle turn from Y to X.

### `magic_basis`

- **In plain words:** Writes a two-qubit gate in the magic basis. You need it when you study how much a gate entangles the qubits.

- **Call:** `ricemath.unitary.magic_basis(u)` or `[result, err] = ricemath.unitary.magic_basis(u)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | double or single; 4-by-4, complex entries allowed | none | gate matrix | finite entries; unitary within 2^-10 |

- **Result:** A struct with the field `m`: a complex matrix of class double or single. A 4 by 4 matrix, the same gate in the magic basis.
- **Errors:** An entry of `u` is NaN or infinite. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
g = ricemath.unitary.canonical_gate(0.1, 0.2, 0.3);
g = g.m;
r = ricemath.unitary.magic_basis(g);
disp(mat2str(r.m, 4));
```

Printed result:

```text
[0.9801+0.1987i 0+0i 0+0i 0+0i;0+0i 1+5.551e-17i 0+0i 0+0i;0+0i 0+0i 0.8253-0.5646i 0+0i;0+0i 0+0i 0+0i 0.9211+0.3894i]
```

- **Method:** It multiplies by the fixed change-of-basis matrix on the left and its inverse on the right.

### `from_magic_basis`

- **In plain words:** Takes a gate that is written in the magic basis and gives it back in the usual basis. You need it to undo `magic_basis`.

- **Call:** `ricemath.unitary.from_magic_basis(y)` or `[result, err] = ricemath.unitary.from_magic_basis(y)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `y` | double or single; 4-by-4, complex entries allowed | none | gate matrix in the magic basis | finite entries; unitary within 2^-10 |

- **Result:** A struct with the field `m`: a complex matrix of class double or single. A 4 by 4 matrix in the usual basis.
- **Errors:** An entry of `y` is NaN or infinite. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
g = ricemath.unitary.canonical_gate(0.1, 0.2, 0.3);
g = g.m;
y = ricemath.unitary.magic_basis(g);
y = y.m;
r = ricemath.unitary.from_magic_basis(y);
disp(mat2str(r.m, 4));
```

Printed result:

```text
[0.9506+0.294i 0+0i 0+0i 0.0295-0.09537i;0+0i 0.9127-0.2823i 0.08733+0.2823i 0+0i;0+0i 0.08733+0.2823i 0.9127-0.2823i 0+0i;0.0295-0.09537i 0+0i 0+0i 0.9506+0.294i]
```

- **Method:** It multiplies by the inverse of the change-of-basis matrix on the left and the matrix itself on the right.

### `symmetric_unitary_eigen`

- **In plain words:** Finds the hidden phases of a symmetric two-qubit matrix. You need it as a step to find the Weyl chamber point of a gate.

- **Call:** `ricemath.unitary.symmetric_unitary_eigen(m)` or `[result, err] = ricemath.unitary.symmetric_unitary_eigen(m)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | double or single; 4-by-4, complex entries allowed | none | symmetric unitary matrix | finite entries; unitary within 2^-10 |

- **Result:** A struct with the fields `phases`, `o`. Four phases in radians, from small to large, between -pi and pi. Also a real 4 by 4 matrix whose columns are the matching directions.
- **Errors:** An entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when it is not symmetric within 2^-10. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
m = diag(exp(1i * [0.1 0.2 0.3 -0.6]));
r = ricemath.unitary.symmetric_unitary_eigen(m);
names = fieldnames(r);
for k = 1:numel(names)
    x = r.(names{k});
    if isstruct(x), x = x.m; end
    if iscell(x), x = numel(x); end
    fprintf('%s: %s\n', names{k}, mat2str(x, 6));
end
```

Printed result:

```text
phases: [-0.6;0.1;0.2;0.3]
o: [-0 1 0 0;-0 0 1 0;-0 0 0 1;-1 0 0 0]
```

- **Method:** It runs a joint Jacobi method on the real part and the imaginary part at the same time.

### `weyl_chamber`

- **In plain words:** Moves four phases into the Weyl chamber and gives the three coordinates of the gate. You need it when you already have the phases and want the coordinates.

- **Call:** `ricemath.unitary.weyl_chamber(phases)` or `[result, err] = ricemath.unitary.weyl_chamber(phases)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `phases` | double or single; 4 elements | radian | phases | finite; half of their sum within 2^-10 of a multiple of pi |

- **Result:** A struct with the fields `theta`, `raw`, `c`, `moves`, `count`. The three coordinates (largest first, each in radians), the steps of the move and some middle values.
- **Errors:** A phase is NaN or infinite, or when half of the sum is not within 2^-10 of a multiple of pi. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
r = ricemath.unitary.weyl_chamber([0.3 0.2 0.1 -0.6]);
names = fieldnames(r);
for k = 1:numel(names)
    x = r.(names{k});
    if isstruct(x), x = x.m; end
    if iscell(x), x = numel(x); end
    fprintf('%s: %s\n', names{k}, mat2str(x, 6));
end
```

Printed result:

```text
theta: [0.15;0.1;0.05;-0.3]
raw: [0.125;-0.1;-0.075]
c: [0.125;0.1;0.075]
moves: 10
count: 1
```

- **Method:** It applies a short list of steps that fold the point into the chamber.

### `weyl_coordinates`

- **In plain words:** Tells where a two-qubit gate is in the Weyl chamber. You need it to know how much the gate entangles the qubits, or to see if two gates are the same up to one-qubit gates.

- **Call:** `ricemath.unitary.weyl_coordinates(u)` or `[result, err] = ricemath.unitary.weyl_coordinates(u)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | double or single; 4-by-4, complex entries allowed | none | gate matrix | finite entries; unitary within 2^-10 |

- **Result:** A real vector of 3 (double or single). Three numbers in radians, `c0`, `c1` and `c2`, with c0 at most pi/4, c0 at least c1, and c1 at least the size of c2. The identity gives 0, 0, 0.
- **Errors:** An entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when a step does not converge. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input` for a bad input and `ricemath:unitary:no_value` when no result exists. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
g = ricemath.unitary.canonical_gate(0.1, 0.2, 0.3);
g = g.m;
r = ricemath.unitary.weyl_coordinates(g);
disp(mat2str(r, 6));
```

Printed result:

```text
[0.3;0.2;0.1]
```

- **Method:** It removes the global phase, changes to the magic basis, finds the phases of the matrix and folds them into the chamber.

### `makhlin_invariants`

- **In plain words:** Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference. You need it to test if two two-qubit gates are of the same kind.

- **Call:** `ricemath.unitary.makhlin_invariants(u)` or `[result, err] = ricemath.unitary.makhlin_invariants(u)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | double or single; 4-by-4, complex entries allowed | none | gate matrix | finite entries; unitary within 2^-10 |

- **Result:** A real vector of 3 (double or single). Three numbers with no unit: the real part of G1, the imaginary part of G1 and G2. The identity gives 1, 0, 3.
- **Errors:** An entry is NaN or infinite, or when the matrix is not unitary within 2^-10. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
g = ricemath.unitary.canonical_gate(0.1, 0.2, 0.3);
g = g.m;
r = ricemath.unitary.makhlin_invariants(g);
disp(mat2str(r, 6));
```

Printed result:

```text
[0.553163;0.0650917;1.98013]
```

- **Method:** It forms the matrix in the magic basis and takes two traces of its symmetric product.

### `makhlin_from_weyl`

- **In plain words:** Turns the three Weyl coordinates of a gate into its three Makhlin numbers. You need it when you have the coordinates and not the matrix.

- **Call:** `ricemath.unitary.makhlin_from_weyl(c)` or `[result, err] = ricemath.unitary.makhlin_from_weyl(c)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | double or single; 3 elements | radian | Weyl coordinates | finite |

- **Result:** A real vector of 3 (double or single). Three numbers with no unit: the real part of G1, the imaginary part of G1 and G2.
- **Errors:** One of the three numbers is NaN or infinite. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
r = ricemath.unitary.makhlin_from_weyl([0.3 0.2 0.1]);
disp(mat2str(r, 6));
```

Printed result:

```text
[0.553163;0.0650917;1.98013]
```

- **Method:** It puts the coordinates in the closed formulas for G1 and G2.

### `kak_decompose`

- **In plain words:** Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. You need it to build a two-qubit gate from the simple parts that a machine can do.

- **Call:** `ricemath.unitary.kak_decompose(u)` or `[result, err] = ricemath.unitary.kak_decompose(u)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | double or single; 4-by-4, complex entries allowed | none | gate matrix | finite entries; unitary within 2^-10 |

- **Result:** A struct with the fields `phase`, `a0`, `a1`, `c`, `b0`, `b1`. A global phase in radians (from -pi, not included, to pi), four 2 by 2 matrices (`a0`, `a1`, `b0`, `b1`) and the three coordinates `c` of the core part.
- **Errors:** An entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when a step does not converge. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input` for a bad input and `ricemath:unitary:no_value` when no result exists. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
g = ricemath.unitary.canonical_gate(0.1, 0.2, 0.3);
g = g.m;
r = ricemath.unitary.kak_decompose(g);
names = fieldnames(r);
for k = 1:numel(names)
    x = r.(names{k});
    if isstruct(x), x = x.m; end
    if iscell(x), x = numel(x); end
    fprintf('%s: %s\n', names{k}, mat2str(x, 6));
end
```

Printed result:

```text
phase: -2.55896e-20
a0: [0.707107+0i 0.707107+0i;-0.707107+0i 0.707107+0i]
a1: [0.707107+0i 0.707107+0i;-0.707107+0i 0.707107+0i]
c: [0.3;0.2;0.1]
b0: [0.707107+0i -0.707107+0i;0.707107+0i 0.707107+0i]
b1: [0.707107+0i -0.707107+0i;0.707107+0i 0.707107+0i]
```

- **Method:** It removes the global phase, finds the Weyl coordinates and then solves for the one-qubit gates on each side.

### `kron_factor`

- **In plain words:** Splits a two-qubit gate that does not entangle into its two one-qubit gates. You need it to find what each qubit does alone.

- **Call:** `ricemath.unitary.kron_factor(u)` or `[result, err] = ricemath.unitary.kron_factor(u)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | double or single; 4-by-4, complex entries allowed | none | gate matrix | finite entries; unitary within 2^-10 |

- **Result:** A struct with the fields `phase`, `a`, `b`. A global phase in radians and two 2 by 2 matrices, `a` for the first qubit and `b` for the second. The pair (-a, -b) is also correct.
- **Errors:** An entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when the gate is not a product of two one-qubit gates (for example the CNOT gate). Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input` for a bad input and `ricemath:unitary:no_value` when no result exists. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
a = ricemath.unitary.rx(0.5);
a = a.m;
b = ricemath.unitary.ry(0.25);
b = b.m;
u = ricemath.unitary.kron(a, b);
u = u.m;
r = ricemath.unitary.kron_factor(u);
names = fieldnames(r);
for k = 1:numel(names)
    x = r.(names{k});
    if isstruct(x), x = x.m; end
    if iscell(x), x = numel(x); end
    fprintf('%s: %s\n', names{k}, mat2str(x, 6));
end
```

Printed result:

```text
phase: 0
a: [0.968912+0i 0-0.247404i;0-0.247404i 0.968912+0i]
b: [0.992198+0i -0.124675+0i;0.124675+0i 0.992198+0i]
```

- **Method:** It picks the largest block of the matrix, reads one factor from it and then finds the other factor.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### `unitarity_defect`

- **In plain words:** Tells you how far a matrix is from a valid gate. You need it to see if a matrix is good enough before you use it.

- **Call:** `ricemath.unitary.unitarity_defect(d, u)` or `[result, err] = ricemath.unitary.unitarity_defect(d, u)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double or single, integer value; 1-by-1 | none | side of the matrices (not the number of qubits) | 1 through 16 |
  | `u` | double or single; 1-by-(d*d) or (d*d)-by-1, complex | none | gate matrix, row-major | finite entries |

- **Result:** A real scalar (double or single). A number with no unit. 0 means the matrix is exactly unitary. The other functions accept a matrix when the number is at most 2^-10.
- **Errors:** `d` is 0 or more than 16, when the length of `u` is not d times d, or when an entry is NaN or infinite. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
x = ricemath.unitary.rx(0.5);
x = x.m;
y = ricemath.unitary.ry(0.45);
y = y.m;
u = reshape(transpose(x), 1, []);
v = reshape(transpose(y), 1, []);
r = ricemath.unitary.unitarity_defect(2, u);
disp(mat2str(r, 6));
```

Printed result:

```text
1.11022e-16
```

- **Method:** It finds the largest real or imaginary part of the matrix (U-dagger times U) minus the identity.

### `trace_overlap`

- **In plain words:** Gives one complex number that tells how much two gates agree. You need it as a base for the other scores.

- **Call:** `ricemath.unitary.trace_overlap(d, u, v)` or `[result, err] = ricemath.unitary.trace_overlap(d, u, v)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double or single, integer value; 1-by-1 | none | side of the matrices (not the number of qubits) | 1 through 16 |
  | `u` | double or single; 1-by-(d*d) or (d*d)-by-1, complex | none | gate matrix, row-major | finite entries; unitary within 2^-10 |
  | `v` | double or single; 1-by-(d*d) or (d*d)-by-1, complex | none | second gate matrix, row-major | finite entries; unitary within 2^-10 |

- **Result:** A struct with the fields `re` and `im`, the real and imaginary parts (double or single). A complex number. Its size is between 0 and d. The size is d when the gates are the same up to a global phase.
- **Errors:** `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
x = ricemath.unitary.rx(0.5);
x = x.m;
y = ricemath.unitary.ry(0.45);
y = y.m;
u = reshape(transpose(x), 1, []);
v = reshape(transpose(y), 1, []);
r = ricemath.unitary.trace_overlap(2, u, v);
names = fieldnames(r);
for k = 1:numel(names)
    x = r.(names{k});
    if isstruct(x), x = x.m; end
    if iscell(x), x = numel(x); end
    fprintf('%s: %s\n', names{k}, mat2str(x, 6));
end
```

Printed result:

```text
re: 1.88898
im: 0
```

- **Method:** It sums the diagonal of (U-dagger times V).

### `process_fidelity`

- **In plain words:** Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1. You need it to rate a gate that a machine did.

- **Call:** `ricemath.unitary.process_fidelity(d, u, v)` or `[result, err] = ricemath.unitary.process_fidelity(d, u, v)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double or single, integer value; 1-by-1 | none | side of the matrices (not the number of qubits) | 1 through 16 |
  | `u` | double or single; 1-by-(d*d) or (d*d)-by-1, complex | none | gate matrix, row-major | finite entries; unitary within 2^-10 |
  | `v` | double or single; 1-by-(d*d) or (d*d)-by-1, complex | none | second gate matrix, row-major | finite entries; unitary within 2^-10 |

- **Result:** A real scalar (double or single). A number from 0 to 1. 1 means the gates are the same up to a global phase.
- **Errors:** `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
x = ricemath.unitary.rx(0.5);
x = x.m;
y = ricemath.unitary.ry(0.45);
y = y.m;
u = reshape(transpose(x), 1, []);
v = reshape(transpose(y), 1, []);
r = ricemath.unitary.process_fidelity(2, u, v);
disp(mat2str(r, 6));
```

Printed result:

```text
0.892062
```

- **Method:** It squares the size of the trace overlap and divides by d squared.

### `average_gate_fidelity`

- **In plain words:** Gives the average score of a real gate over all input states. You need it when a paper or a machine report uses this score.

- **Call:** `ricemath.unitary.average_gate_fidelity(d, u, v)` or `[result, err] = ricemath.unitary.average_gate_fidelity(d, u, v)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double or single, integer value; 1-by-1 | none | side of the matrices (not the number of qubits) | 1 through 16 |
  | `u` | double or single; 1-by-(d*d) or (d*d)-by-1, complex | none | gate matrix, row-major | finite entries; unitary within 2^-10 |
  | `v` | double or single; 1-by-(d*d) or (d*d)-by-1, complex | none | second gate matrix, row-major | finite entries; unitary within 2^-10 |

- **Result:** A real scalar (double or single). A number from 0 to 1. 1 means the gates are the same up to a global phase.
- **Errors:** `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
x = ricemath.unitary.rx(0.5);
x = x.m;
y = ricemath.unitary.ry(0.45);
y = y.m;
u = reshape(transpose(x), 1, []);
v = reshape(transpose(y), 1, []);
r = ricemath.unitary.average_gate_fidelity(2, u, v);
disp(mat2str(r, 6));
```

Printed result:

```text
0.928041
```

- **Method:** It uses the formula (d times the process fidelity plus 1) divided by (d plus 1).

### `average_gate_infidelity`

- **In plain words:** Gives the size of the error of a real gate, as a number near 0 when the gate is good. You need it for small errors, where a fidelity near 1 loses digits.

- **Call:** `ricemath.unitary.average_gate_infidelity(d, u, v)` or `[result, err] = ricemath.unitary.average_gate_infidelity(d, u, v)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double or single, integer value; 1-by-1 | none | side of the matrices (not the number of qubits) | 1 through 16 |
  | `u` | double or single; 1-by-(d*d) or (d*d)-by-1, complex | none | gate matrix, row-major | finite entries; unitary within 2^-10 |
  | `v` | double or single; 1-by-(d*d) or (d*d)-by-1, complex | none | second gate matrix, row-major | finite entries; unitary within 2^-10 |

- **Result:** A real scalar (double or single). A number from 0 to 1. 0 means the gates are the same up to a global phase.
- **Errors:** `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
x = ricemath.unitary.rx(0.5);
x = x.m;
y = ricemath.unitary.ry(0.45);
y = y.m;
u = reshape(transpose(x), 1, []);
v = reshape(transpose(y), 1, []);
r = ricemath.unitary.average_gate_infidelity(2, u, v);
disp(mat2str(r, 6));
```

Printed result:

```text
0.0719589
```

- **Method:** It computes 1 minus the average gate fidelity in a way that keeps the digits when the error is small.

### `frobenius_distance`

- **In plain words:** Tells you how far apart two gates are, as a plain distance. A global phase counts as a difference. You need it when the phase matters.

- **Call:** `ricemath.unitary.frobenius_distance(d, u, v)` or `[result, err] = ricemath.unitary.frobenius_distance(d, u, v)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double or single, integer value; 1-by-1 | none | side of the matrices (not the number of qubits) | 1 through 16 |
  | `u` | double or single; 1-by-(d*d) or (d*d)-by-1, complex | none | gate matrix, row-major | finite entries; unitary within 2^-10 |
  | `v` | double or single; 1-by-(d*d) or (d*d)-by-1, complex | none | second gate matrix, row-major | finite entries; unitary within 2^-10 |

- **Result:** A real scalar (double or single). A distance with no unit, 0 or more. It is 0 only when the matrices are equal.
- **Errors:** `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
x = ricemath.unitary.rx(0.5);
x = x.m;
y = ricemath.unitary.ry(0.45);
y = y.m;
u = reshape(transpose(x), 1, []);
v = reshape(transpose(y), 1, []);
r = ricemath.unitary.frobenius_distance(2, u, v);
disp(mat2str(r, 6));
```

Printed result:

```text
0.471211
```

- **Method:** It takes the square root of the sum of the squared sizes of the entries of U minus V.

### `phase_invariant_distance`

- **In plain words:** Tells you how far apart two gates are, and it ignores the global phase. You need it when two gates that differ only by a global phase are the same for you.

- **Call:** `ricemath.unitary.phase_invariant_distance(d, u, v)` or `[result, err] = ricemath.unitary.phase_invariant_distance(d, u, v)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | double or single, integer value; 1-by-1 | none | side of the matrices (not the number of qubits) | 1 through 16 |
  | `u` | double or single; 1-by-(d*d) or (d*d)-by-1, complex | none | gate matrix, row-major | finite entries; unitary within 2^-10 |
  | `v` | double or single; 1-by-(d*d) or (d*d)-by-1, complex | none | second gate matrix, row-major | finite entries; unitary within 2^-10 |

- **Result:** A real scalar (double or single). A distance with no unit, 0 or more. It is 0 when the gates are the same up to a global phase.
- **Errors:** `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
x = ricemath.unitary.rx(0.5);
x = x.m;
y = ricemath.unitary.ry(0.45);
y = y.m;
u = reshape(transpose(x), 1, []);
v = reshape(transpose(y), 1, []);
r = ricemath.unitary.phase_invariant_distance(2, u, v);
disp(mat2str(r, 6));
```

Printed result:

```text
0.471211
```

- **Method:** It computes the square root of 2 times (d minus the size of the trace overlap) in a way that keeps the digits near 0.

### `special_unitary`

- **In plain words:** Removes the global phase of a two-qubit gate, so that its determinant is 1. You need it before work that needs this form. It also cleans a gate that has small rounding errors.

- **Call:** `ricemath.unitary.special_unitary(u)` or `[result, err] = ricemath.unitary.special_unitary(u)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | double or single; 4-by-4, complex entries allowed | none | gate matrix | finite entries; unitary within 2^-10 |

- **Result:** A struct with the fields `out_x` (a struct with the field `m`, the 4-by-4 matrix) and `out_g` (a real scalar). A pair. The first item is the 4 by 4 matrix with determinant 1. The second item is the removed phase in radians, between -pi/4 and pi/4.
- **Errors:** An entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when the clean-up does not converge. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input` for a bad input and `ricemath:unitary:no_value` when no result exists. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
g = ricemath.unitary.canonical_gate(0.1, 0.2, 0.3);
g = g.m;
r = ricemath.unitary.special_unitary(g);
names = fieldnames(r);
for k = 1:numel(names)
    x = r.(names{k});
    if isstruct(x), x = x.m; end
    if iscell(x), x = numel(x); end
    fprintf('%s: %s\n', names{k}, mat2str(x, 6));
end
```

Printed result:

```text
out_x: [0.950564+0.294044i 0+0i 0+0i 0.0295028-0.0953745i;0+0i 0.912668-0.282321i 0.0873322+0.282321i 0+0i;0+0i 0.0873322+0.282321i 0.912668-0.282321i 0+0i;0.0295028-0.0953745i 0+0i 0+0i 0.950564+0.294044i]
out_g: -2.55896e-20
```

- **Method:** It cleans the matrix with a repeated step and then divides by the fourth root of its determinant.

### `xyx_angles`

- **In plain words:** Splits a one-qubit gate into a turn about X, a turn about Y and a second turn about X. You need it when a machine can do only these turns.

- **Call:** `ricemath.unitary.xyx_angles(u)` or `[result, err] = ricemath.unitary.xyx_angles(u)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | double or single; 2-by-2, complex entries allowed | none | gate matrix | finite entries; unitary within 2^-10 |

- **Result:** A struct with the fields `theta`, `phi`, `lambda`, `phase`. Four angles in radians: `theta` from 0 to pi; `phi`, `lambda` and `phase` from -pi (not included) to pi.
- **Errors:** An entry is NaN or infinite, or the matrix is not unitary within 2^-10. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
u = ricemath.unitary.u3(0.5, 0.2, 0.1);
u = u.m;
r = ricemath.unitary.xyx_angles(u);
names = fieldnames(r);
for k = 1:numel(names)
    x = r.(names{k});
    if isstruct(x), x = x.m; end
    if iscell(x), x = numel(x); end
    fprintf('%s: %s\n', names{k}, mat2str(x, 6));
end
```

Printed result:

```text
theta: 0.580919
phi: 0.517141
lambda: -0.542952
phase: 0.15
```

- **Method:** It turns the gate with a fixed one-qubit change of basis and then reads the angles as for the Z, Y, Z split.

### `xzx_angles`

- **In plain words:** Splits a one-qubit gate into a turn about X, a turn about Z and a second turn about X. You need it when a machine can do only these turns.

- **Call:** `ricemath.unitary.xzx_angles(u)` or `[result, err] = ricemath.unitary.xzx_angles(u)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | double or single; 2-by-2, complex entries allowed | none | gate matrix | finite entries; unitary within 2^-10 |

- **Result:** A struct with the fields `theta`, `phi`, `lambda`, `phase`. Four angles in radians: `theta` from 0 to pi; `phi`, `lambda` and `phase` from -pi (not included) to pi.
- **Errors:** An entry is NaN or infinite, or the matrix is not unitary within 2^-10. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
u = ricemath.unitary.u3(0.5, 0.2, 0.1);
u = u.m;
r = ricemath.unitary.xzx_angles(u);
names = fieldnames(r);
for k = 1:numel(names)
    x = r.(names{k});
    if isstruct(x), x = x.m; end
    if iscell(x), x = numel(x); end
    fprintf('%s: %s\n', names{k}, mat2str(x, 6));
end
```

Printed result:

```text
theta: 0.580919
phi: -1.05366
lambda: 1.02784
phase: 0.15
```

- **Method:** It turns the gate with a fixed one-qubit change of basis and then reads the angles as for the Z, Y, Z split.

### `yzy_angles`

- **In plain words:** Splits a one-qubit gate into a turn about Y, a turn about Z and a second turn about Y. You need it when a machine can do only these turns.

- **Call:** `ricemath.unitary.yzy_angles(u)` or `[result, err] = ricemath.unitary.yzy_angles(u)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | double or single; 2-by-2, complex entries allowed | none | gate matrix | finite entries; unitary within 2^-10 |

- **Result:** A struct with the fields `theta`, `phi`, `lambda`, `phase`. Four angles in radians: `theta` from 0 to pi; `phi`, `lambda` and `phase` from -pi (not included) to pi.
- **Errors:** An entry is NaN or infinite, or the matrix is not unitary within 2^-10. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
u = ricemath.unitary.u3(0.5, 0.2, 0.1);
u = u.m;
r = ricemath.unitary.yzy_angles(u);
names = fieldnames(r);
for k = 1:numel(names)
    x = r.(names{k});
    if isstruct(x), x = x.m; end
    if iscell(x), x = numel(x); end
    fprintf('%s: %s\n', names{k}, mat2str(x, 6));
end
```

Printed result:

```text
theta: 0.291672
phi: 0.167226
lambda: 0.33761
phase: 0.15
```

- **Method:** It turns the gate with a fixed one-qubit change of basis and then reads the angles as for the Z, Y, Z split.

### `zsx_angles`

- **In plain words:** Writes a one-qubit gate as a circuit of Z turns and two square-root-of-X gates. You need it when a machine has only these gates.

- **Call:** `ricemath.unitary.zsx_angles(u)` or `[result, err] = ricemath.unitary.zsx_angles(u)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | double or single; 2-by-2, complex entries allowed | none | gate matrix | finite entries; unitary within 2^-10 |

- **Result:** A real vector of 4 (double or single). A vector of four angles in radians, each from -pi (not included) to pi. They are the three Z angles of the circuit and the global phase.
- **Errors:** An entry is NaN or infinite, or the matrix is not unitary within 2^-10. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
u = ricemath.unitary.u3(0.5, 0.2, 0.1);
u = u.m;
r = ricemath.unitary.zsx_angles(u);
disp(mat2str(r, 6));
```

Printed result:

```text
[-2.94159;-2.64159;0.1;1.7208]
```

- **Method:** It finds the U3 angles of the gate and wraps three shifted angles into the range of -pi to pi.

### `psx_angles`

- **In plain words:** Writes a one-qubit gate as a circuit of phase gates and two square-root-of-X gates. You need it when a machine has only these gates.

- **Call:** `ricemath.unitary.psx_angles(u)` or `[result, err] = ricemath.unitary.psx_angles(u)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | double or single; 2-by-2, complex entries allowed | none | gate matrix | finite entries; unitary within 2^-10 |

- **Result:** A real vector of 4 (double or single). A vector of four angles in radians, each from -pi (not included) to pi. They are the three phase angles of the circuit and the global phase.
- **Errors:** An entry is NaN or infinite, or the matrix is not unitary within 2^-10. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
u = ricemath.unitary.u3(0.5, 0.2, 0.1);
u = u.m;
r = ricemath.unitary.psx_angles(u);
disp(mat2str(r, 6));
```

Printed result:

```text
[-2.94159;-2.64159;0.1;-1.8208]
```

- **Method:** It finds the U3 angles of the gate and wraps three shifted angles into the range of -pi to pi.

### `rxx`

- **In plain words:** Builds the two-qubit gate that turns both qubits about the X axis together by an angle that you give.

- **Call:** `ricemath.unitary.rxx(theta)` or `[result, err] = ricemath.unitary.rxx(theta)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | double or single; 1-by-1 | radian | turn angle | finite |

- **Result:** A struct with the field `m`: a complex matrix of class double or single. A 4 by 4 unitary matrix.
- **Errors:** `theta` is NaN or infinite. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
r = ricemath.unitary.rxx(0.5);
disp(mat2str(r.m, 4));
```

Printed result:

```text
[0.9689+0i 0+0i 0+0i 0-0.2474i;0+0i 0.9689+0i 0-0.2474i 0+0i;0+0i 0-0.2474i 0.9689+0i 0+0i;0-0.2474i 0+0i 0+0i 0.9689+0i]
```

- **Method:** It uses the formula cos(t/2) I - i sin(t/2) kron(X, X).

### `ryy`

- **In plain words:** Builds the two-qubit gate that turns both qubits about the Y axis together by an angle that you give.

- **Call:** `ricemath.unitary.ryy(theta)` or `[result, err] = ricemath.unitary.ryy(theta)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | double or single; 1-by-1 | radian | turn angle | finite |

- **Result:** A struct with the field `m`: a complex matrix of class double or single. A 4 by 4 unitary matrix.
- **Errors:** `theta` is NaN or infinite. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
r = ricemath.unitary.ryy(0.5);
disp(mat2str(r.m, 4));
```

Printed result:

```text
[0.9689+0i 0+0i 0+0i 0+0.2474i;0+0i 0.9689+0i 0-0.2474i 0+0i;0+0i 0-0.2474i 0.9689+0i 0+0i;0+0.2474i 0+0i 0+0i 0.9689+0i]
```

- **Method:** It uses the formula cos(t/2) I - i sin(t/2) kron(Y, Y).

### `rzz`

- **In plain words:** Builds the two-qubit gate that turns both qubits about the Z axis together by an angle that you give.

- **Call:** `ricemath.unitary.rzz(theta)` or `[result, err] = ricemath.unitary.rzz(theta)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | double or single; 1-by-1 | radian | turn angle | finite |

- **Result:** A struct with the field `m`: a complex matrix of class double or single. A 4 by 4 unitary matrix.
- **Errors:** `theta` is NaN or infinite. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
r = ricemath.unitary.rzz(0.5);
disp(mat2str(r.m, 4));
```

Printed result:

```text
[0.9689-0.2474i 0+0i 0+0i 0+0i;0+0i 0.9689+0.2474i 0+0i 0+0i;0+0i 0+0i 0.9689+0.2474i 0+0i;0+0i 0+0i 0+0i 0.9689-0.2474i]
```

- **Method:** It uses the formula cos(t/2) I - i sin(t/2) kron(Z, Z).

### `cphase`

- **In plain words:** Builds the two-qubit gate that adds a phase to the state where both qubits are 1.

- **Call:** `ricemath.unitary.cphase(phi)` or `[result, err] = ricemath.unitary.cphase(phi)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `phi` | double or single; 1-by-1 | radian | angle | finite |

- **Result:** A struct with the field `m`: a complex matrix of class double or single. A 4 by 4 unitary matrix. It is diagonal, and its last diagonal entry is exp(i phi).
- **Errors:** `phi` is NaN or infinite. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
r = ricemath.unitary.cphase(0.5);
disp(mat2str(r.m, 4));
```

Printed result:

```text
[1+0i 0+0i 0+0i 0+0i;0+0i 1+0i 0+0i 0+0i;0+0i 0+0i 1+0i 0+0i;0+0i 0+0i 0+0i 0.8776+0.4794i]
```

- **Method:** It puts exp(i phi) as the last entry of the diagonal matrix diag(1, 1, 1, e^(i phi)).

### `fsim`

- **In plain words:** Builds the fSim gate. It mixes the states 01 and 10 by an angle and adds a phase to the state 11.

- **Call:** `ricemath.unitary.fsim(theta, phi)` or `[result, err] = ricemath.unitary.fsim(theta, phi)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | double or single; 1-by-1 | radian | turn angle | finite |
  | `phi` | double or single; 1-by-1 | radian | angle | finite |

- **Result:** A struct with the field `m`: a complex matrix of class double or single. A 4 by 4 unitary matrix.
- **Errors:** `theta` or `phi` is NaN or infinite. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
r = ricemath.unitary.fsim(0.5, 0.25);
disp(mat2str(r.m, 4));
```

Printed result:

```text
[1+0i 0+0i 0+0i 0+0i;0+0i 0.8776+0i 0-0.4794i 0+0i;0+0i 0-0.4794i 0.8776+0i 0+0i;0+0i 0+0i 0+0i 0.9689-0.2474i]
```

- **Method:** It puts cos(theta), -i sin(theta) and e^(-i phi) in the matrix of the fSim gate.

### `controlled`

- **In plain words:** Builds the two-qubit gate that applies a one-qubit gate to the second qubit when the first qubit is 1.

- **Call:** `ricemath.unitary.controlled(u)` or `[result, err] = ricemath.unitary.controlled(u)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | double or single; 2-by-2, complex entries allowed | none | gate matrix | finite entries; unitary within 2^-10 |

- **Result:** A struct with the field `m`: a complex matrix of class double or single. A 4 by 4 unitary matrix. The first 2 by 2 block is the identity and the second block is `u`.
- **Errors:** An entry is NaN or infinite, or the matrix is not unitary within 2^-10. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
a = ricemath.unitary.rx(0.5);
a = a.m;
r = ricemath.unitary.controlled(a);
disp(mat2str(r.m, 4));
```

Printed result:

```text
[1+0i 0+0i 0+0i 0+0i;0+0i 1+0i 0+0i 0+0i;0+0i 0+0i 0.9689+0i 0-0.2474i;0+0i 0+0i 0-0.2474i 0.9689+0i]
```

- **Method:** It builds the block matrix diag(I, u).

### `entangling_power_from_weyl`

- **In plain words:** Tells how much a two-qubit gate entangles the qubits, from its three Weyl coordinates. A value of 0 means that the gate does not entangle.

- **Call:** `ricemath.unitary.entangling_power_from_weyl(c)` or `[result, err] = ricemath.unitary.entangling_power_from_weyl(c)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | double or single; 3 elements | radian | Weyl coordinates | finite |

- **Result:** A real scalar (double or single). A number with no unit.
- **Errors:** A coordinate is NaN or infinite. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
r = ricemath.unitary.entangling_power_from_weyl([0.3 0.2 0.1]);
disp(mat2str(r, 6));
```

Printed result:

```text
0.0984489
```

- **Method:** It adds sine terms of the coordinates: ep = (2/9)(sum s_i - sum s_i s_j) with s_i = sin(2 c_i)^2.

### `entangling_power`

- **In plain words:** Tells how much a two-qubit gate entangles the qubits, from the matrix of the gate. A value of 0 means that the gate does not entangle.

- **Call:** `ricemath.unitary.entangling_power(u)` or `[result, err] = ricemath.unitary.entangling_power(u)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | double or single; 4-by-4, complex entries allowed | none | gate matrix | finite entries; unitary within 2^-10 |

- **Result:** A real scalar (double or single). A number with no unit.
- **Errors:** An entry is NaN or infinite, or the matrix is not unitary within 2^-10. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
g = ricemath.unitary.canonical_gate(0.1, 0.2, 0.3);
g = g.m;
r = ricemath.unitary.entangling_power(g);
disp(mat2str(r, 6));
```

Printed result:

```text
0.0984489
```

- **Method:** It uses ep = (2/9)(1 - |G1|), where G1 is the first Makhlin number.

### `locally_equivalent`

- **In plain words:** Tells if two two-qubit gates are the same up to one-qubit gates around them.

- **Call:** `ricemath.unitary.locally_equivalent(u, v, tol)` or `[result, err] = ricemath.unitary.locally_equivalent(u, v, tol)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | double or single; 4-by-4, complex entries allowed | none | gate matrix | finite entries; unitary within 2^-10 |
  | `v` | double or single; 4-by-4, complex entries allowed | none | second gate matrix | finite entries; unitary within 2^-10 |
  | `tol` | double or single; 1-by-1 | none | tolerance of the test | finite, 0 or more |

- **Result:** A real scalar (double or single). A real scalar: 1 when the gates are equivalent and 0 when they are not.
- **Errors:** An entry is NaN or infinite, a matrix is not unitary within 2^-10, or `tol` is NaN, infinite or negative. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
a = ricemath.unitary.rx(0.5);
a = a.m;
b = ricemath.unitary.ry(0.25);
b = b.m;
g = ricemath.unitary.canonical_gate(0.1, 0.2, 0.3);
g = g.m;
k = ricemath.unitary.kron(a, b);
v = k.m * g;
r = ricemath.unitary.locally_equivalent(g, v, 1e-9);
disp(mat2str(r, 6));
```

Printed result:

```text
1
```

- **Method:** It compares the Makhlin numbers of the two gates and accepts them when the largest difference is at most `tol`.

### `operator_schmidt_from_weyl`

- **In plain words:** Gives the four operator Schmidt coefficients of a two-qubit gate from its Weyl coordinates. They tell how the gate splits into one-qubit parts.

- **Call:** `ricemath.unitary.operator_schmidt_from_weyl(c)` or `[result, err] = ricemath.unitary.operator_schmidt_from_weyl(c)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | double or single; 3 elements | radian | Weyl coordinates | finite |

- **Result:** A real vector of 4 (double or single). A vector of four numbers with no unit. They go from the largest to the smallest, none is negative, and the sum of their squares is 1.
- **Errors:** A coordinate is NaN or infinite. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
r = ricemath.unitary.operator_schmidt_from_weyl([0.3 0.2 0.1]);
disp(mat2str(r, 6));
```

Printed result:

```text
[0.931634;0.288805;0.191049;0.110226]
```

- **Method:** It takes the square roots of the squared sizes of the Pauli coefficients of the canonical gate, sorted.

### `operator_entanglement_from_weyl`

- **In plain words:** Tells how much a two-qubit gate entangles the qubits as an operator, from its three Weyl coordinates.

- **Call:** `ricemath.unitary.operator_entanglement_from_weyl(c)` or `[result, err] = ricemath.unitary.operator_entanglement_from_weyl(c)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | double or single; 3 elements | radian | Weyl coordinates | finite |

- **Result:** A real scalar (double or single). A number with no unit from 0 to 3/4 (up to rounding).
- **Errors:** A coordinate is NaN or infinite. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
r = ricemath.unitary.operator_entanglement_from_weyl([0.3 0.2 0.1]);
disp(mat2str(r, 6));
```

Printed result:

```text
0.238239
```

- **Method:** It uses E = 1 - sum s^4 with the operator Schmidt coefficients s.

### `operator_entanglement`

- **In plain words:** Tells how much a two-qubit gate entangles the qubits as an operator, from the matrix of the gate.

- **Call:** `ricemath.unitary.operator_entanglement(u)` or `[result, err] = ricemath.unitary.operator_entanglement(u)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | double or single; 4-by-4, complex entries allowed | none | gate matrix | finite entries; unitary within 2^-10 |

- **Result:** A real scalar (double or single). A number with no unit from 0 to 3/4 (up to rounding).
- **Errors:** An entry is NaN or infinite, or the matrix is not unitary within 2^-10. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
g = ricemath.unitary.canonical_gate(0.1, 0.2, 0.3);
g = g.m;
r = ricemath.unitary.operator_entanglement(g);
disp(mat2str(r, 6));
```

Printed result:

```text
0.238239
```

- **Method:** It reshuffles the matrix and uses E = 1 - Tr((R R-dagger)^2)/16.

### `diamond_distance_one_qubit`

- **In plain words:** Tells how far apart two one-qubit gates are, as a number from 0 to 2. It is the worst case over all input states.

- **Call:** `ricemath.unitary.diamond_distance_one_qubit(u, v)` or `[result, err] = ricemath.unitary.diamond_distance_one_qubit(u, v)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | double or single; 2-by-2, complex entries allowed | none | gate matrix | finite entries; unitary within 2^-10 |
  | `v` | double or single; 2-by-2, complex entries allowed | none | second gate matrix | finite entries; unitary within 2^-10 |

- **Result:** A real scalar (double or single). A number with no unit from 0 to 2. 0 means that the gates are the same up to a global phase.
- **Errors:** An entry is NaN or infinite, or a matrix is not unitary within 2^-10. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
a = ricemath.unitary.rx(0.5);
a = a.m;
b = ricemath.unitary.ry(0.25);
b = b.m;
r = ricemath.unitary.diamond_distance_one_qubit(a, b);
disp(mat2str(r, 6));
```

Printed result:

```text
0.55064
```

- **Method:** It finds the phases of U-dagger times V and uses 2 sin(a/2), with a = 2 pi minus the largest gap between the phases, or 2 when a is at least pi.

### `canonical_overlap`

- **In plain words:** Gives one complex number that tells how much two canonical gates agree. You give the Weyl coordinates, not the matrices.

- **Call:** `ricemath.unitary.canonical_overlap(c, e)` or `[result, err] = ricemath.unitary.canonical_overlap(c, e)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | double or single; 3 elements | radian | Weyl coordinates | finite |
  | `e` | double or single; 3 elements | radian | Weyl coordinates of the second gate | finite |

- **Result:** A struct with the fields `re` and `im`, the real and imaginary parts (double or single). A complex number. Its size is from 0 to 4.
- **Errors:** A coordinate is NaN or infinite. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
r = ricemath.unitary.canonical_overlap([0.3 0.2 0.1], [0.25 0.2 0.1]);
names = fieldnames(r);
for k = 1:numel(names)
    x = r.(names{k});
    if isstruct(x), x = x.m; end
    if iscell(x), x = numel(x); end
    fprintf('%s: %s\n', names{k}, mat2str(x, 6));
end
```

Printed result:

```text
re: 3.995
im: -0
```

- **Method:** It uses 4(prod cos d + i prod sin d), with d the difference of the coordinates.

### `canonical_process_fidelity`

- **In plain words:** Tells how much two canonical gates agree, as a score from 0 to 1. You give the Weyl coordinates, not the matrices.

- **Call:** `ricemath.unitary.canonical_process_fidelity(c, e)` or `[result, err] = ricemath.unitary.canonical_process_fidelity(c, e)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | double or single; 3 elements | radian | Weyl coordinates | finite |
  | `e` | double or single; 3 elements | radian | Weyl coordinates of the second gate | finite |

- **Result:** A real scalar (double or single). A number from 0 to 1. 1 means that the gates are the same.
- **Errors:** A coordinate is NaN or infinite. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
r = ricemath.unitary.canonical_process_fidelity([0.3 0.2 0.1], [0.25 0.2 0.1]);
disp(mat2str(r, 6));
```

Printed result:

```text
0.997502
```

- **Method:** It uses prod cos^2 d + prod sin^2 d, with d the difference of the coordinates.

### `canonical_average_gate_infidelity`

- **In plain words:** Tells the size of the error between two canonical gates, as a number near 0. You give the Weyl coordinates, not the matrices.

- **Call:** `ricemath.unitary.canonical_average_gate_infidelity(c, e)` or `[result, err] = ricemath.unitary.canonical_average_gate_infidelity(c, e)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | double or single; 3 elements | radian | Weyl coordinates | finite |
  | `e` | double or single; 3 elements | radian | Weyl coordinates of the second gate | finite |

- **Result:** A real scalar (double or single). A number with no unit. 0 means that the gates are the same.
- **Errors:** A coordinate is NaN or infinite. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
r = ricemath.unitary.canonical_average_gate_infidelity([0.3 0.2 0.1], [0.25 0.2 0.1]);
disp(mat2str(r, 6));
```

Printed result:

```text
0.00199833
```

- **Method:** It uses a closed formula of the sines and cosines of the coordinate differences.

### `three_cnot_angles`

- **In plain words:** Gives the three angles that a circuit with three CNOT gates needs to build the gate of the given Weyl coordinates.

- **Call:** `ricemath.unitary.three_cnot_angles(c)` or `[result, err] = ricemath.unitary.three_cnot_angles(c)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | double or single; 3 elements | radian | Weyl coordinates | finite |

- **Result:** A real vector of 3 (double or single). A vector of three angles in radians.
- **Errors:** A coordinate is NaN or infinite. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
r = ricemath.unitary.three_cnot_angles([0.3 0.2 0.1]);
disp(mat2str(r, 6));
```

Printed result:

```text
[1.3708;-0.970796;1.1708]
```

- **Method:** It uses t = [pi/2 - 2 c2, 2 c0 - pi/2, pi/2 - 2 c1].

### `three_cnot_circuit`

- **In plain words:** Builds the matrix of the circuit with three CNOT gates and the three given angles.

- **Call:** `ricemath.unitary.three_cnot_circuit(angles)` or `[result, err] = ricemath.unitary.three_cnot_circuit(angles)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `angles` | double or single; 3 elements | radian | circuit angles | finite |

- **Result:** A struct with the field `m`: a complex matrix of class double or single. A 4 by 4 unitary matrix. It equals exp(-i pi/4) times the canonical gate of the matching coordinates.
- **Errors:** An angle is NaN or infinite. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
r = ricemath.unitary.three_cnot_circuit([0.1 0.2 0.3]);
disp(mat2str(r.m, 4));
```

Printed result:

```text
[0.9677-0.04843i 0+0i 0+0i 0.01237+0.2471i;0+0i 0.002498-0.04992i 0.9975+0.04992i 0+0i;0+0i 0.9975+0.04992i 0.002498-0.04992i 0+0i;0.01237+0.2471i 0+0i 0+0i 0.9677-0.04843i]
```

- **Method:** It multiplies the one-qubit turns and the CNOT gates of the circuit.

### `synthesize`

- **In plain words:** Rebuilds a two-qubit gate from its KAK parts, with the three-CNOT circuit as the core. The result equals the input up to a global phase.

- **Call:** `ricemath.unitary.synthesize(u)` or `[result, err] = ricemath.unitary.synthesize(u)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | double or single; 4-by-4, complex entries allowed | none | gate matrix | finite entries; unitary within 2^-10 |

- **Result:** A struct with the field `m`: a complex matrix of class double or single. A 4 by 4 unitary matrix.
- **Errors:** An entry is NaN or infinite, the matrix is not unitary within 2^-10, or a step does not converge. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input` for a bad input and `ricemath:unitary:no_value` when no result exists. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
g = ricemath.unitary.canonical_gate(0.1, 0.2, 0.3);
g = g.m;
r = ricemath.unitary.synthesize(g);
disp(mat2str(r.m, 4));
```

Printed result:

```text
[0.8801-0.4642i -8.327e-17+2.131e-36i 1.11e-16+2.776e-17i -0.04658-0.0883i;-1.388e-16+3.551e-36i 0.4457-0.845i 0.2614+0.1379i 2.776e-17-2.776e-17i;-5.551e-17+5.551e-17i 0.2614+0.1379i 0.4457-0.845i -5.551e-17-5.551e-17i;-0.04658-0.0883i -5.551e-17+1.11e-16i -1.665e-16+5.551e-17i 0.8801-0.4642i]
```

- **Method:** It runs the KAK decomposition and puts the one-qubit gates around the three-CNOT circuit.

### `mirror_weyl_coordinates`

- **In plain words:** Gives the Weyl coordinates of a two-qubit gate after you swap the two qubits at the output.

- **Call:** `ricemath.unitary.mirror_weyl_coordinates(u)` or `[result, err] = ricemath.unitary.mirror_weyl_coordinates(u)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | double or single; 4-by-4, complex entries allowed | none | gate matrix | finite entries; unitary within 2^-10 |

- **Result:** A real vector of 3 (double or single). Three numbers in radians.
- **Errors:** An entry is NaN or infinite, the matrix is not unitary within 2^-10, or a step does not converge. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input` for a bad input and `ricemath:unitary:no_value` when no result exists. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
g = ricemath.unitary.canonical_gate(0.1, 0.2, 0.3);
g = g.m;
r = ricemath.unitary.mirror_weyl_coordinates(g);
disp(mat2str(r, 6));
```

Printed result:

```text
[0.685398;0.585398;-0.485398]
```

- **Method:** It takes the Weyl coordinates of the product of the gate and the SWAP gate.

### `mirror_from_weyl`

- **In plain words:** Gives the Weyl coordinates of the mirror gate from the coordinates of the gate itself.

- **Call:** `ricemath.unitary.mirror_from_weyl(c)` or `[result, err] = ricemath.unitary.mirror_from_weyl(c)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | double or single; 3 elements | radian | Weyl coordinates | finite; in the Weyl chamber |

- **Result:** A real vector of 3 (double or single). Three numbers in radians.
- **Errors:** A coordinate is NaN or infinite, or the point is not in the Weyl chamber. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
r = ricemath.unitary.mirror_from_weyl([0.3 0.2 0.1]);
disp(mat2str(r, 6));
```

Printed result:

```text
[0.685398;0.585398;-0.485398]
```

- **Method:** It takes the Weyl coordinates of the canonical gate times the SWAP gate.

### `cnot_count_from_weyl`

- **In plain words:** Tells how many CNOT gates a circuit needs for a two-qubit gate, from its Weyl coordinates. The answer is 0, 1, 2 or 3.

- **Call:** `ricemath.unitary.cnot_count_from_weyl(c, tol)` or `[result, err] = ricemath.unitary.cnot_count_from_weyl(c, tol)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | double or single; 3 elements | radian | Weyl coordinates | finite; in the Weyl chamber |
  | `tol` | double or single; 1-by-1 | none | tolerance of the test | finite, 0 or more |

- **Result:** A real scalar (double or single). A real scalar: 0, 1, 2 or 3.
- **Errors:** A coordinate is NaN or infinite, the point is not in the Weyl chamber, or `tol` is NaN, infinite or negative. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
r = ricemath.unitary.cnot_count_from_weyl([0.3 0.2 0.1], 1e-9);
disp(mat2str(r, 6));
```

Printed result:

```text
3
```

- **Method:** It tests the coordinates against 0 and pi/4 with the tolerance `tol`.

### `cnot_count`

- **In plain words:** Tells how many CNOT gates a circuit needs for a two-qubit gate, from its matrix. The answer is 0, 1, 2 or 3.

- **Call:** `ricemath.unitary.cnot_count(u, tol)` or `[result, err] = ricemath.unitary.cnot_count(u, tol)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | double or single; 4-by-4, complex entries allowed | none | gate matrix | finite entries; unitary within 2^-10 |
  | `tol` | double or single; 1-by-1 | none | tolerance of the test | finite, 0 or more |

- **Result:** A real scalar (double or single). A real scalar: 0, 1, 2 or 3.
- **Errors:** An entry is NaN or infinite, the matrix is not unitary within 2^-10, a step does not converge, or `tol` is NaN, infinite or negative. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input` for a bad input and `ricemath:unitary:no_value` when no result exists. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
g = ricemath.unitary.canonical_gate(0.1, 0.2, 0.3);
g = g.m;
r = ricemath.unitary.cnot_count(g, 1e-9);
disp(mat2str(r, 6));
```

Printed result:

```text
3
```

- **Method:** It finds the Weyl coordinates and tests them against 0 and pi/4 with the tolerance `tol`.

### `is_perfect_entangler`

- **In plain words:** Tells if a two-qubit gate can turn a state without entanglement into a state with the most entanglement.

- **Call:** `ricemath.unitary.is_perfect_entangler(c)` or `[result, err] = ricemath.unitary.is_perfect_entangler(c)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | double or single; 3 elements | radian | Weyl coordinates | finite; in the Weyl chamber |

- **Result:** A real scalar (double or single). A real scalar: 1 when the gate is a perfect entangler and 0 when it is not.
- **Errors:** A coordinate is NaN or infinite, or the point is not in the Weyl chamber. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
r = ricemath.unitary.is_perfect_entangler([pi/4 0 0]);
disp(mat2str(r, 6));
```

Printed result:

```text
1
```

- **Method:** It tests if 0 is in the convex hull of four points on the unit circle that the coordinates give.

### `diamond_distance_from_phases`

- **In plain words:** Tells how far apart two unitary gates are, as a number from 0 to 2, from the phases of U-dagger times V.

- **Call:** `ricemath.unitary.diamond_distance_from_phases(phases)` or `[result, err] = ricemath.unitary.diamond_distance_from_phases(phases)`
- **Inputs:**

  | Name | Class and size | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `phases` | double or single; 1 to 16 elements | radian | phases | finite |

- **Result:** A real scalar (double or single). A number with no unit from 0 to 2.
- **Errors:** The vector has no entry or more than 16 entries, or a phase is NaN or infinite. Correct the value and call again. The error identifier is `ricemath:unitary:invalid_input`. A sparse array, a class other than `single` or `double`, or a wrong size gives the same identifier before the C call.
- **Example:**

```matlab
r = ricemath.unitary.diamond_distance_from_phases([0 0.5]);
disp(mat2str(r, 6));
```

Printed result:

```text
0.494808
```

- **Method:** It uses 2 sin(a/2), with a = 2 pi minus the largest gap between the phases, or 2 when a is at least pi.

### `version`

- **In plain words:** Gives the version text of the library.

- **Call:** `ricemath.unitary.version()` or `[result, err] = ricemath.unitary.version()`
- **Inputs:** none.
- **Result:** A character vector. A character vector.
- **Errors:** none. This function takes no input.
- **Example:**

```matlab
r = ricemath.unitary.version();
disp(r);
```

Printed result:

```text
0.1.1
```

- **Method:** It returns the version string of the C library.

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

## Errors

A function gives an error in one of two forms.

```matlab
result = ricemath.unitary.rx(0.5);
[result, err] = ricemath.unitary.rx(0.5);
```

- **One output:** a bad call throws an error. Catch it with `try` and `catch`, and read `err.identifier` and `err.message`.
- **Two outputs:** the call does not throw. On success, `err` is empty. On an error, `result` is empty and `err` is a struct.
- **Identifiers:** `ricemath:unitary:invalid_input` means that an input is not valid. The message is `invalid input <field>: <reason>`. `ricemath:unitary:no_value` means that the input is valid and no result exists. The message is `no value: <reason>`.
- **Fields of `err`:** `status`, `kind_name`, `code`, `set`, `field`, `reason` and `message`. `status` is `kind + 256 * (position + 1)` when the C error names a zero-based argument, or the kind alone. `code` is the detail code.
- **Shape errors:** a sparse input, a class other than `single` or `double`, or a wrong fixed size throws `ricemath:unitary:invalid_input` before the C call. The two-output form throws too, and `err` stays unfilled.
- **Batches:** if one element of a batch fails, the call returns no partial result.

## Number types

- **Classes:** inputs are full (not sparse) `double` or `single` arrays. A call with only `double` inputs returns `double`. If any input is `single`, the whole call uses single precision and the numeric results are `single`.
- **Size rules:** inputs broadcast with the `bsxfun` size rules.
- **Units:** angles and phases are in radians. Other numeric results have no unit.
- **Matrices:** a 2-by-2 or 4-by-4 matrix is a normal MATLAB matrix in column-major layout, and the two-qubit basis index is `2 q0 + q1`.
- **Flat lists:** the functions with a dimension `d` take a row or column of `d * d` complex entries in row-major order. `d` is from 1 through 16. Make one from a matrix with `reshape(transpose(m), 1, [])`.
- **Results:** a function with one output returns a plain array or a struct. A function with two outputs in C returns a struct whose field names are the C output names. A matrix that is nested in a struct has the field `m`. `moves` is a cell column of structs.

| Struct | Fields |
|---|---|
| matrix | `m` |
| Euler angles | `theta`, `phi`, `lambda`, `phase` |
| `symmetric_unitary_eigen` | `phases`, `o` |
| `weyl_chamber` | `theta`, `raw`, `c`, `moves`, `count` (each move has `kind`, `a`, `b`) |
| `kron_factor` | `phase`, `a`, `b` |
| `kak_decompose` | `phase`, `a0`, `a1`, `c`, `b0`, `b1` |

## What differs between MATLAB and Octave

- Octave builds with `mkoctfile --mex`. MATLAB builds with `mex -R2017b`.
- Octave can install the package with `pkg install`. See the technical notes. MATLAB uses `addpath`.
- The gate runs the tests in Octave only. Nobody ran this package in MATLAB on the gate host.
- The examples on this page use only `fprintf`, `disp` and `mat2str`. They print the same text in both programs.

## Accuracy

A `double` call and a `single` call return the same bits as the Rust core at that precision, and signed zero is kept. A test replays 369 rows in `double` and 369 rows in `single` from the native result stream of the Rust core. It compares values, error codes and detail fields. The largest difference in those rows is 0: the bits are equal. This covers those rows, not every input. The test names the functions that its rows do not cover.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-unitary/blob/main/CHANGELOG.md).

- **Not released.** The MATLAB and Octave package has no release. It is in this repository only.
- **Rust crate 0.1.1 (2026-12-08).** The crates and the other language packages use the same version number.
- **Rust crate 0.1.0 (2026-12-08).** The first release. The MATLAB package calls the same functions through the C library, in `double` and in `single`, and gives the same results.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-unitary/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

This part is for maintainers. `ricemath.unitary` calls the C library through one MEX gateway.

### Build with Octave

From the repository root, build the static library and the MEX file with the
gate commands:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-unitary-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_unitary_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_unitary_mex.mex
```

A checkout session adds the gateway, the generated wrappers, and the MEX
directory:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

`matlab/pkg/build_pkg.m` writes an Octave package tarball and does not write
into the source tree. `out_dir` must sit outside the checkout. The staging
folder receives `matlab/src`, `matlab/generated/+ricemath`, the MEX file,
`DESCRIPTION`, an `INDEX` built from `python3 -I tools/matlab/gen_mex.py --list`,
both licence files, and `COPYING` (the MIT licence text). The archive name is
`ricemath-unitary-<version>.tar.gz`. `Version` is the first `version` field of
`Cargo.toml`. `Author` and `Maintainer` are the copyright line of `LICENSE-MIT`.
`License` is `MIT OR Apache-2.0`. `Depends` is `octave (>= 8.0.0)`. The `INDEX`
category line is `ricemath-unitary >> Unitary gate functions`, then one
`ricemath.unitary.<name>` entry per listed function.

Install that tarball with a temporary `pkg` prefix and a temporary local list,
then load it. The prefix keeps the install out of the source tree and out of
the default package directory:

```octave
addpath('matlab/pkg');
tarball = build_pkg(tempname(), fullfile(pwd, 'target/matlab/ricemath_unitary_mex.mex'));
prefix = tempname();
mkdir(prefix);
list_file = tempname();
pkg('prefix', prefix, prefix);
pkg('local_list', list_file);
pkg('install', '-local', tarball);
pkg('load', 'ricemath-unitary');
```

`matlab/tests/test_pkg.m` does this, calls `ricemath.unitary.rx(0)`, then
uninstalls the package and removes the temporary folders with `onCleanup`.

### Build with MATLAB

The gate does not run MATLAB. This host has no MATLAB licence. `checkcode` on
the `.m` files is an owner step (D54). After the same `cargo` build, the Linux
`mex` line uses the separate-complex API because the gateway calls
`mxGetImagData`:

```sh
mex -R2017b CFLAGS="-std=c99 -Wall -Wextra -Werror" -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_unitary_capi.a -ldl -lpthread -lm -output target/matlab/ricemath_unitary_mex
```

Then `addpath('matlab/src', 'matlab/generated', 'target/matlab')` as above.

### API

Every wrapper is `ricemath.unitary.<name>`. The f64 C export is
`rm_unitary_<name>` and the f32 export is `rm_unitary_<name>_f32`, except
`version`, which calls `rm_unitary_version` and takes no numeric input.
Angles and phases are in radians. Other numeric results are dimensionless.
Matrices use the MATLAB column-major layout of the C row-major field
`m[row][column]`; the two-qubit basis index is `2 q0 + q1`. A flat slice is a
row or column of `d * d` complex entries with `d` from 1 through 16.

Inputs are full (not sparse) `double` or `single` arrays and broadcast with
the `bsxfun` size rules. Any `single` input selects the `_f32` export for the
whole call, and the numeric results are `single`. A call of only `double`
inputs selects the unsuffixed export and returns `double`.

One C output is returned unwrapped: a real or complex array, or the C struct
itself. Two C outputs become one struct whose field names are the C output
names. Nested `mat2` and `mat4` values expose the field `m`. `moves` is a cell
column of structs.

| Struct | Fields |
|---|---|
| `mat2`, `mat4` | `m` |
| `euler_angles` | `theta`, `phi`, `lambda`, `phase` |
| `symmetric_eigen` | `phases`, `o` |
| `chamber_move` | `kind`, `a`, `b` |
| `chamber_reduction` | `theta`, `raw`, `c`, `moves`, `count` |
| `local_factors` | `phase`, `a`, `b` |
| `kak_decomposition` | `phase`, `a0`, `a1`, `c`, `b0`, `b1` |

Two output forms:

```octave
result = ricemath.unitary.rx(0.5);
[result, err] = ricemath.unitary.rx(0.5);
```

On success, `err` is empty. On a C error, the one-output form throws. The
identifier is `ricemath:unitary:invalid_input` or `ricemath:unitary:no_value`.
The message is `invalid input <field>: <reason>` or `no value: <reason>`.
The two-output form returns an empty `result` and does not throw. `err` has
`status`, `kind_name`, `code`, `set`, `field`, `reason`, and `message`.
`status` is the C status: `kind + 256 * (position + 1)` for a known zero-based
argument, or the kind alone. `code` is the detail code. A failing batch element
returns no partial result. Shape checks in the wrapper (sparse input, a type
other than single or double, or the wrong fixed size) throw
`ricemath:unitary:invalid_input` before the C call and do not fill `err`.

`ricemath:pkg:build` is the package builder. `ricemath:pkg:example` is the
example script's own check.

| MATLAB call | C export | Arguments | Result fields |
|---|---|---|---|
| `ricemath.unitary.rx(theta)` | `rm_unitary_rx`, `rm_unitary_rx_f32` | theta: real scalar | m |
| `ricemath.unitary.ry(theta)` | `rm_unitary_ry`, `rm_unitary_ry_f32` | theta: real scalar | m |
| `ricemath.unitary.rz(theta)` | `rm_unitary_rz`, `rm_unitary_rz_f32` | theta: real scalar | m |
| `ricemath.unitary.u3(theta, phi, lambda)` | `rm_unitary_u3`, `rm_unitary_u3_f32` | theta: real scalar; phi: real scalar; lambda: real scalar | m |
| `ricemath.unitary.canonical_gate(a, b, c)` | `rm_unitary_canonical_gate`, `rm_unitary_canonical_gate_f32` | a: real scalar; b: real scalar; c: real scalar | m |
| `ricemath.unitary.kron(a, b)` | `rm_unitary_kron`, `rm_unitary_kron_f32` | a: 2-by-2 matrix; b: 2-by-2 matrix | m |
| `ricemath.unitary.zyz_angles(u)` | `rm_unitary_zyz_angles`, `rm_unitary_zyz_angles_f32` | u: 2-by-2 matrix | theta, phi, lambda, phase |
| `ricemath.unitary.u3_angles(u)` | `rm_unitary_u3_angles`, `rm_unitary_u3_angles_f32` | u: 2-by-2 matrix | theta, phi, lambda, phase |
| `ricemath.unitary.zxz_angles(u)` | `rm_unitary_zxz_angles`, `rm_unitary_zxz_angles_f32` | u: 2-by-2 matrix | theta, phi, lambda, phase |
| `ricemath.unitary.magic_basis(u)` | `rm_unitary_magic_basis`, `rm_unitary_magic_basis_f32` | u: 4-by-4 matrix | m |
| `ricemath.unitary.from_magic_basis(y)` | `rm_unitary_from_magic_basis`, `rm_unitary_from_magic_basis_f32` | y: 4-by-4 matrix | m |
| `ricemath.unitary.symmetric_unitary_eigen(m)` | `rm_unitary_symmetric_unitary_eigen`, `rm_unitary_symmetric_unitary_eigen_f32` | m: 4-by-4 matrix | phases, o |
| `ricemath.unitary.weyl_chamber(phases)` | `rm_unitary_weyl_chamber`, `rm_unitary_weyl_chamber_f32` | phases: real vector of 4 | theta, raw, c, moves, count |
| `ricemath.unitary.weyl_coordinates(u)` | `rm_unitary_weyl_coordinates`, `rm_unitary_weyl_coordinates_f32` | u: 4-by-4 matrix | real vector of 3 |
| `ricemath.unitary.makhlin_invariants(u)` | `rm_unitary_makhlin_invariants`, `rm_unitary_makhlin_invariants_f32` | u: 4-by-4 matrix | real vector of 3 |
| `ricemath.unitary.makhlin_from_weyl(c)` | `rm_unitary_makhlin_from_weyl`, `rm_unitary_makhlin_from_weyl_f32` | c: real vector of 3 | real vector of 3 |
| `ricemath.unitary.kak_decompose(u)` | `rm_unitary_kak_decompose`, `rm_unitary_kak_decompose_f32` | u: 4-by-4 matrix | phase, a0, a1, c, b0, b1 |
| `ricemath.unitary.kron_factor(u)` | `rm_unitary_kron_factor`, `rm_unitary_kron_factor_f32` | u: 4-by-4 matrix | phase, a, b |
| `ricemath.unitary.unitarity_defect(d, u)` | `rm_unitary_unitarity_defect`, `rm_unitary_unitarity_defect_f32` | d: integer dimension 1 through 16; u: flat row-major complex vector | real scalar |
| `ricemath.unitary.trace_overlap(d, u, v)` | `rm_unitary_trace_overlap`, `rm_unitary_trace_overlap_f32` | d: integer dimension 1 through 16; u: flat row-major complex vector; v: flat row-major complex vector | complex scalar |
| `ricemath.unitary.process_fidelity(d, u, v)` | `rm_unitary_process_fidelity`, `rm_unitary_process_fidelity_f32` | d: integer dimension 1 through 16; u: flat row-major complex vector; v: flat row-major complex vector | real scalar |
| `ricemath.unitary.average_gate_fidelity(d, u, v)` | `rm_unitary_average_gate_fidelity`, `rm_unitary_average_gate_fidelity_f32` | d: integer dimension 1 through 16; u: flat row-major complex vector; v: flat row-major complex vector | real scalar |
| `ricemath.unitary.average_gate_infidelity(d, u, v)` | `rm_unitary_average_gate_infidelity`, `rm_unitary_average_gate_infidelity_f32` | d: integer dimension 1 through 16; u: flat row-major complex vector; v: flat row-major complex vector | real scalar |
| `ricemath.unitary.frobenius_distance(d, u, v)` | `rm_unitary_frobenius_distance`, `rm_unitary_frobenius_distance_f32` | d: integer dimension 1 through 16; u: flat row-major complex vector; v: flat row-major complex vector | real scalar |
| `ricemath.unitary.phase_invariant_distance(d, u, v)` | `rm_unitary_phase_invariant_distance`, `rm_unitary_phase_invariant_distance_f32` | d: integer dimension 1 through 16; u: flat row-major complex vector; v: flat row-major complex vector | real scalar |
| `ricemath.unitary.special_unitary(u)` | `rm_unitary_special_unitary`, `rm_unitary_special_unitary_f32` | u: 4-by-4 matrix | out_x (m); out_g (real scalar) |
| `ricemath.unitary.xyx_angles(u)` | `rm_unitary_xyx_angles`, `rm_unitary_xyx_angles_f32` | u: 2-by-2 matrix | theta, phi, lambda, phase |
| `ricemath.unitary.xzx_angles(u)` | `rm_unitary_xzx_angles`, `rm_unitary_xzx_angles_f32` | u: 2-by-2 matrix | theta, phi, lambda, phase |
| `ricemath.unitary.yzy_angles(u)` | `rm_unitary_yzy_angles`, `rm_unitary_yzy_angles_f32` | u: 2-by-2 matrix | theta, phi, lambda, phase |
| `ricemath.unitary.zsx_angles(u)` | `rm_unitary_zsx_angles`, `rm_unitary_zsx_angles_f32` | u: 2-by-2 matrix | real vector of 4 |
| `ricemath.unitary.psx_angles(u)` | `rm_unitary_psx_angles`, `rm_unitary_psx_angles_f32` | u: 2-by-2 matrix | real vector of 4 |
| `ricemath.unitary.rxx(theta)` | `rm_unitary_rxx`, `rm_unitary_rxx_f32` | theta: real scalar | m |
| `ricemath.unitary.ryy(theta)` | `rm_unitary_ryy`, `rm_unitary_ryy_f32` | theta: real scalar | m |
| `ricemath.unitary.rzz(theta)` | `rm_unitary_rzz`, `rm_unitary_rzz_f32` | theta: real scalar | m |
| `ricemath.unitary.cphase(phi)` | `rm_unitary_cphase`, `rm_unitary_cphase_f32` | phi: real scalar | m |
| `ricemath.unitary.fsim(theta, phi)` | `rm_unitary_fsim`, `rm_unitary_fsim_f32` | theta: real scalar; phi: real scalar | m |
| `ricemath.unitary.controlled(u)` | `rm_unitary_controlled`, `rm_unitary_controlled_f32` | u: 2-by-2 matrix | m |
| `ricemath.unitary.entangling_power_from_weyl(c)` | `rm_unitary_entangling_power_from_weyl`, `rm_unitary_entangling_power_from_weyl_f32` | c: real vector of 3 | real scalar |
| `ricemath.unitary.entangling_power(u)` | `rm_unitary_entangling_power`, `rm_unitary_entangling_power_f32` | u: 4-by-4 matrix | real scalar |
| `ricemath.unitary.locally_equivalent(u, v, tol)` | `rm_unitary_locally_equivalent`, `rm_unitary_locally_equivalent_f32` | u: 4-by-4 matrix; v: 4-by-4 matrix; tol: real scalar | real scalar |
| `ricemath.unitary.operator_schmidt_from_weyl(c)` | `rm_unitary_operator_schmidt_from_weyl`, `rm_unitary_operator_schmidt_from_weyl_f32` | c: real vector of 3 | real vector of 4 |
| `ricemath.unitary.operator_entanglement_from_weyl(c)` | `rm_unitary_operator_entanglement_from_weyl`, `rm_unitary_operator_entanglement_from_weyl_f32` | c: real vector of 3 | real scalar |
| `ricemath.unitary.operator_entanglement(u)` | `rm_unitary_operator_entanglement`, `rm_unitary_operator_entanglement_f32` | u: 4-by-4 matrix | real scalar |
| `ricemath.unitary.diamond_distance_one_qubit(u, v)` | `rm_unitary_diamond_distance_one_qubit`, `rm_unitary_diamond_distance_one_qubit_f32` | u: 2-by-2 matrix; v: 2-by-2 matrix | real scalar |
| `ricemath.unitary.canonical_overlap(c, e)` | `rm_unitary_canonical_overlap`, `rm_unitary_canonical_overlap_f32` | c: real vector of 3; e: real vector of 3 | complex scalar |
| `ricemath.unitary.canonical_process_fidelity(c, e)` | `rm_unitary_canonical_process_fidelity`, `rm_unitary_canonical_process_fidelity_f32` | c: real vector of 3; e: real vector of 3 | real scalar |
| `ricemath.unitary.canonical_average_gate_infidelity(c, e)` | `rm_unitary_canonical_average_gate_infidelity`, `rm_unitary_canonical_average_gate_infidelity_f32` | c: real vector of 3; e: real vector of 3 | real scalar |
| `ricemath.unitary.three_cnot_angles(c)` | `rm_unitary_three_cnot_angles`, `rm_unitary_three_cnot_angles_f32` | c: real vector of 3 | real vector of 3 |
| `ricemath.unitary.three_cnot_circuit(angles)` | `rm_unitary_three_cnot_circuit`, `rm_unitary_three_cnot_circuit_f32` | angles: real vector of 3 | m |
| `ricemath.unitary.synthesize(u)` | `rm_unitary_synthesize`, `rm_unitary_synthesize_f32` | u: 4-by-4 matrix | m |
| `ricemath.unitary.mirror_weyl_coordinates(u)` | `rm_unitary_mirror_weyl_coordinates`, `rm_unitary_mirror_weyl_coordinates_f32` | u: 4-by-4 matrix | real vector of 3 |
| `ricemath.unitary.mirror_from_weyl(c)` | `rm_unitary_mirror_from_weyl`, `rm_unitary_mirror_from_weyl_f32` | c: real vector of 3 | real vector of 3 |
| `ricemath.unitary.cnot_count_from_weyl(c, tol)` | `rm_unitary_cnot_count_from_weyl`, `rm_unitary_cnot_count_from_weyl_f32` | c: real vector of 3; tol: real scalar | real scalar |
| `ricemath.unitary.cnot_count(u, tol)` | `rm_unitary_cnot_count`, `rm_unitary_cnot_count_f32` | u: 4-by-4 matrix; tol: real scalar | real scalar |
| `ricemath.unitary.is_perfect_entangler(c)` | `rm_unitary_is_perfect_entangler`, `rm_unitary_is_perfect_entangler_f32` | c: real vector of 3 | real scalar |
| `ricemath.unitary.diamond_distance_from_phases(phases)` | `rm_unitary_diamond_distance_from_phases`, `rm_unitary_diamond_distance_from_phases_f32` | phases: real vector | real scalar |
| `ricemath.unitary.version()` | `rm_unitary_version` | (none) | char vector |

### Bits

A `double` call and a `single` call return the bits of the Rust core at that
precision, including signed zero. `matlab/tests/test_replay.m` reads
`RICEMATH_UNITARY_RESULTS`, the native result stream of 369 f64 rows and 369
f32 rows, and compares values, error codes, and detail fields. Functions that
this fixture file does not cover are named in that test. The comparison is for
those rows, not a claim about every input.

### Lint and tests

`tools/gate.sh` checks the generated files, then the style tools, then the
gateway, then the Octave tests:

```sh
python3 -I tools/matlab/gen_mex.py --check
```

`mh_style`, `mh_lint`, and `mh_metric` run on `matlab/` in `--ci` mode when
that flag exists, otherwise `--brief`. Do not edit `matlab/generated/`; its
miss_hit config sets `enable: false`. A style exception is a comment with a
reason:

```octave
% mh:ignore_style -- reason
%| pragma Justify(mh_metric, "metric", "reason");
```

The gate rejects either form without a reason. When `mkoctfile` is installed,
the gateway file `matlab/src/mex_core.c` is linted with `gcc`, `clang-tidy`,
and `cppcheck` if those tools are installed. The include path is
`-Icapi/include -Imatlab/src -Imatlab/generated` plus the Octave header
directory from `mkoctfile -p OCTINCLUDEDIR`.

The test step builds the MEX as in the Octave section, writes the native
result file, and runs every `matlab/tests/test_*.m` through
`matlab/tests/run_tests.m`:

```sh
RICEMATH_UNITARY_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`test_docs.m` checks this document. `test_pkg.m` installs the tarball.
`test_errors.m` checks both output forms. `test_replay.m` checks the fixture
bits. `test_part1.m` and `test_shapes.m` check the early binding behaviour.
