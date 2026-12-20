# Math::RiceMath::Unitary, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-unitary/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-unitary/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-unitary/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-unitary/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-unitary/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-unitary/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-unitary/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#fortran) | [COBOL](https://github.com/ricemath/ricemath-unitary/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-unitary/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-unitary/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#vb)

`ricemath-unitary` is a library for quantum gates, the steps of a quantum program.
Quantum computers do their work with small steps called gates. A gate is a table of numbers, and a computer program must often build, compare or take apart such tables. This library does that work for gates on one quantum bit (a qubit) and on two qubits. Engineers who write control software and compilers for quantum computers use it. Scientists who test quantum hardware use it too. 
Here is one example. You ask a machine for a gate, and the machine does a slightly different gate. This library tells you how close the real gate is to the gate that you wanted, as a number between 0 and 1. It also splits a hard two-qubit gate into simple one-qubit gates and one core part.

This page tells you how to use the library from Perl. The module is `Math::RiceMath::Unitary`.
It calls the C library of `ricemath-unitary` through `FFI::Platypus`.

## Install

The module is on CPAN. Install it with cpanm:

```text
cpanm Math::RiceMath::Unitary
```

The CPAN page is at https://metacpan.org/pod/Math::RiceMath::Unitary.

The module needs the C library `libricemath_unitary_capi`. Use one of these ways to give it to Perl:

- Download a prebuilt C library from https://github.com/ricemath/ricemath-unitary/releases. Set the environment variable `RICEMATH_UNITARY_LIB` to the path of the downloaded file.
- Install the C library into a system directory. Perl then finds it without `RICEMATH_UNITARY_LIB`.

To build from source instead, use these steps:

- Supported: Perl 5.20 or newer, on Linux and macOS. The module `FFI::Platypus` 2.00 or newer must be installed.
- Build the C library: `cargo build --release -p ricemath-unitary-capi`. This makes `target/release/libricemath_unitary_capi.so` (`.dylib` on macOS).
- The module loads that file. To use another file, set the environment variable `RICEMATH_UNITARY_LIB` to its path.
- Point Perl at the module: `perl -Iperl/lib your_program.pl`. You can also run `cd perl && perl Makefile.PL && make test`.
- Import the functions that you need. All of them are optional exports:

```perl
use Math::RiceMath::Unitary qw(rx zyz_angles);
```

## Quick start

A program that gets a result. A matrix is a hash reference with the key `m`. It holds the row-major real and imaginary parts.

```perl
use Math::RiceMath::Unitary qw(rx zyz_angles);
my $angles = zyz_angles( rx(0.5) );
printf "%.6f %.6f %.6f %.6f\n", @{$angles}{qw(theta phi lambda phase)};
```

```text
0.500000 -1.570796 1.570796 0.000000
```

A program that shows an error. A matrix with 8 zeros is not unitary, so the call throws an error object:

```perl
use Math::RiceMath::Unitary qw(zyz_angles);
my $result = eval { zyz_angles( { m => [ (0) x 8 ] } ) };
if ( !defined $result && ref $@ && $@->isa('Math::RiceMath::Unitary::Error') ) {
    print 'caught ', ref $@, ': ', $@->kind_name, q{ }, $@->field, "\n";
}
```

```text
caught Math::RiceMath::Unitary::Error::InvalidInput: invalid_input u
```

## Functions

Each function has a section below. Each function also has a single precision twin with the suffix `_f32`.

| Function | Group |
|---|---|
| [`rx`](#rx) | Build gates |
| [`ry`](#ry) | Build gates |
| [`rz`](#rz) | Build gates |
| [`u3`](#u3) | Build gates |
| [`canonical_gate`](#canonical_gate) | Build gates |
| [`kron`](#kron) | Build gates |
| [`special_unitary`](#special_unitary) | Change the form of a gate |
| [`magic_basis`](#magic_basis) | Change the form of a gate |
| [`from_magic_basis`](#from_magic_basis) | Change the form of a gate |
| [`symmetric_unitary_eigen`](#symmetric_unitary_eigen) | Change the form of a gate |
| [`unitarity_defect`](#unitarity_defect) | Check and compare gates |
| [`trace_overlap`](#trace_overlap) | Check and compare gates |
| [`process_fidelity`](#process_fidelity) | Check and compare gates |
| [`average_gate_fidelity`](#average_gate_fidelity) | Check and compare gates |
| [`average_gate_infidelity`](#average_gate_infidelity) | Check and compare gates |
| [`frobenius_distance`](#frobenius_distance) | Check and compare gates |
| [`phase_invariant_distance`](#phase_invariant_distance) | Check and compare gates |
| [`zyz_angles`](#zyz_angles) | Euler angles of a one-qubit gate |
| [`u3_angles`](#u3_angles) | Euler angles of a one-qubit gate |
| [`zxz_angles`](#zxz_angles) | Euler angles of a one-qubit gate |
| [`weyl_chamber`](#weyl_chamber) | Two-qubit gates |
| [`weyl_coordinates`](#weyl_coordinates) | Two-qubit gates |
| [`makhlin_invariants`](#makhlin_invariants) | Two-qubit gates |
| [`makhlin_from_weyl`](#makhlin_from_weyl) | Two-qubit gates |
| [`kak_decompose`](#kak_decompose) | Two-qubit gates |
| [`kron_factor`](#kron_factor) | Two-qubit gates |

More functions of the Perl module have no section yet: `xyx_angles`, `xzx_angles`, `yzy_angles`, `zsx_angles`, `psx_angles`, `rxx`, `ryy`, `rzz`, `cphase`, `fsim`, `controlled`, `entangling_power`, `entangling_power_from_weyl`, `locally_equivalent`, `operator_schmidt_from_weyl`, `operator_entanglement`, `operator_entanglement_from_weyl`, `canonical_overlap`, `canonical_process_fidelity`, `canonical_average_gate_infidelity`, `diamond_distance_from_phases`, `diamond_distance_one_qubit`, `three_cnot_angles`, `three_cnot_circuit`, `synthesize`, `mirror_weyl_coordinates`, `mirror_from_weyl`, `cnot_count`, `cnot_count_from_weyl` and `is_perfect_entangler`.
The `perldoc Math::RiceMath::Unitary` page lists the call and the result type of each one.

### `rx`

**In plain words:** Builds the gate that turns one qubit about the X axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `Math::RiceMath::Unitary::rx($theta)`. The single precision call is `rx_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | number | radians | The turn angle. | finite (not NaN, not infinite) |

- **Result:** A 2 by 2 unitary matrix. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when `theta` is NaN or infinite. Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(rx);
my $r = rx(0.5);
printf "%.6f %.6f %.6f %.6f\n", @{ $r->{m} }[0 .. 3];
```

```text
0.968912 0.000000 0.000000 -0.247404
```

- **Method:** It forms cos(theta/2) and sin(theta/2) and puts them in the matrix of the X turn.

### `ry`

**In plain words:** Builds the gate that turns one qubit about the Y axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `Math::RiceMath::Unitary::ry($theta)`. The single precision call is `ry_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | number | radians | The turn angle. | finite (not NaN, not infinite) |

- **Result:** A 2 by 2 unitary matrix with real entries. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when `theta` is NaN or infinite. Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(ry);
my $r = ry(0.25);
printf "%.6f %.6f %.6f %.6f\n", @{ $r->{m} }[0 .. 3];
```

```text
0.992198 0.000000 -0.124675 0.000000
```

- **Method:** It forms cos(theta/2) and sin(theta/2) and puts them in the matrix of the Y turn.

### `rz`

**In plain words:** Builds the gate that turns one qubit about the Z axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `Math::RiceMath::Unitary::rz($theta)`. The single precision call is `rz_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | number | radians | The turn angle. | finite (not NaN, not infinite) |

- **Result:** A 2 by 2 unitary matrix. Only its diagonal has values. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when `theta` is NaN or infinite. Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(rz);
my $r = rz(0.5);
printf "%.6f %.6f %.6f %.6f\n", @{ $r->{m} }[0 .. 3];
```

```text
0.968912 -0.247404 0.000000 0.000000
```

- **Method:** It forms cos(theta/2) and sin(theta/2) and puts them on the diagonal as a phase pair.

### `u3`

**In plain words:** Builds any one-qubit gate from three angles. You need it when a machine takes gates in the form of three angles.

- **Call:** `Math::RiceMath::Unitary::u3($theta, $phi, $lambda)`. The single precision call is `u3_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | number | radians | The turn angle. | finite (not NaN, not infinite) |
  | `phi` | number | radians | The second angle. | finite (not NaN, not infinite) |
  | `lambda` | number | radians | The third angle. | finite (not NaN, not infinite) |

- **Result:** A 2 by 2 unitary matrix. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when one of the three angles is NaN or infinite. Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(u3);
my $r = u3(0.5, 0.25, 0.125);
printf "%.6f %.6f %.6f %.6f\n", @{ $r->{m} }[0 .. 3];
```

```text
0.968912 0.000000 -0.245474 -0.030845
```

- **Method:** It writes the standard three-angle matrix with cos(theta/2), sin(theta/2) and the two phases.

### `canonical_gate`

**In plain words:** Builds the core part of a two-qubit gate from three numbers. You need it to make a test gate, or to put back the core part after a KAK decomposition.

- **Call:** `Math::RiceMath::Unitary::canonical_gate($a, $b, $c)`. The single precision call is `canonical_gate_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | number | radians | The first Weyl coordinate. | finite (not NaN, not infinite) |
  | `b` | number | radians | The second Weyl coordinate. | finite (not NaN, not infinite) |
  | `c` | number | radians | The third Weyl coordinate. | finite (not NaN, not infinite) |

- **Result:** A 4 by 4 unitary matrix. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when one of the three numbers is NaN or infinite. Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(canonical_gate);
my $r = canonical_gate(0.25, 0.125, 0.0625);
printf "%.6f %.6f %.6f %.6f\n", @{ $r->{m} }[0 .. 3];
```

```text
0.990260 0.061972 0.000000 0.000000
```

- **Method:** It writes the matrix of exp(i (a XX + b YY + c ZZ)) in closed form.

### `kron`

**In plain words:** Puts two one-qubit gates side by side and gives one two-qubit gate. You need it when two gates act at the same time on two different qubits.

- **Call:** `Math::RiceMath::Unitary::kron($a, $b)`. The single precision call is `kron_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | hash reference | none | The gate for the first qubit, as `{ m => [...] }` with 8 numbers (row-major real and imaginary parts). | finite; unitary within 2^-10 |
  | `b` | hash reference | none | The gate for the second qubit, as `{ m => [...] }` with 8 numbers. | finite; unitary within 2^-10 |

- **Result:** A 4 by 4 matrix, the Kronecker product of `a` and `b`. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when an entry of `a` or `b` is NaN or infinite. The function does not check that the matrices are unitary. Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(rx ry kron);
my $g = rx(0.5);
my $h = ry(0.25);
my $r = kron($g, $h);
printf "%.6f %.6f %.6f %.6f\n", @{ $r->{m} }[0 .. 3];
```

```text
0.961353 0.000000 -0.120799 0.000000
```

- **Method:** It multiplies each entry of `a` by the whole matrix `b`.

### `special_unitary`

**In plain words:** Removes the global phase of a two-qubit gate, so that its determinant is 1. You need it before work that needs this form. It also cleans a gate that has small rounding errors.

- **Call:** `Math::RiceMath::Unitary::special_unitary($u)`. The single precision call is `special_unitary_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | hash reference | none | The gate, as `{ m => [...] }` with 32 numbers (row-major real and imaginary parts). | finite; unitary within 2^-10 |

- **Result:** A pair. The first item is the 4 by 4 matrix with determinant 1. The second item is the removed phase in radians, between -pi/4 and pi/4. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when the clean-up does not converge. Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(canonical_gate special_unitary);
my $u = canonical_gate(0.25, 0.125, 0.0625);
my $r = special_unitary($u);
printf "%.6f %.6f %.6f %.6f %.6f\n", $r->{g}, @{ $r->{x}{m} }[0 .. 3];
```

```text
-0.000000 0.990260 0.061972 0.000000 0.000000
```

- **Method:** It cleans the matrix with a repeated step and then divides by the fourth root of its determinant.

### `magic_basis`

**In plain words:** Writes a two-qubit gate in the magic basis. You need it when you study how much a gate entangles the qubits.

- **Call:** `Math::RiceMath::Unitary::magic_basis($u)`. The single precision call is `magic_basis_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | hash reference | none | The gate, as `{ m => [...] }` with 32 numbers (row-major real and imaginary parts). | finite; unitary within 2^-10 |

- **Result:** A 4 by 4 matrix, the same gate in the magic basis. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when an entry of `u` is NaN or infinite. Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(canonical_gate magic_basis);
my $u = canonical_gate(0.25, 0.125, 0.0625);
my $r = magic_basis($u);
printf "%.6f %.6f %.6f %.6f\n", @{ $r->{m} }[0 .. 3];
```

```text
0.982473 0.186403 0.000000 0.000000
```

- **Method:** It multiplies by the fixed change-of-basis matrix on the left and its inverse on the right.

### `from_magic_basis`

**In plain words:** Takes a gate that is written in the magic basis and gives it back in the usual basis. You need it to undo `magic_basis`.

- **Call:** `Math::RiceMath::Unitary::from_magic_basis($y)`. The single precision call is `from_magic_basis_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `y` | hash reference | none | The gate in the magic basis, as `{ m => [...] }` with 32 numbers. | finite; unitary within 2^-10 |

- **Result:** A 4 by 4 matrix in the usual basis. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when an entry of `y` is NaN or infinite. Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(canonical_gate magic_basis from_magic_basis);
my $u = canonical_gate(0.25, 0.125, 0.0625);
my $r = from_magic_basis(magic_basis($u));
printf "%.6f %.6f %.6f %.6f\n", @{ $r->{m} }[0 .. 3];
```

```text
0.990260 0.061972 0.000000 0.000000
```

- **Method:** It multiplies by the inverse of the change-of-basis matrix on the left and the matrix itself on the right.

### `symmetric_unitary_eigen`

**In plain words:** Finds the hidden phases of a symmetric two-qubit matrix. You need it as a step to find the Weyl chamber point of a gate.

- **Call:** `Math::RiceMath::Unitary::symmetric_unitary_eigen($m)`. The single precision call is `symmetric_unitary_eigen_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | hash reference | none | The symmetric unitary matrix, as `{ m => [...] }` with 32 numbers. | finite; unitary within 2^-10 |

- **Result:** Four phases in radians, from small to large, between -pi and pi. Also a real 4 by 4 matrix whose columns are the matching directions. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when it is not symmetric within 2^-10. Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(canonical_gate magic_basis symmetric_unitary_eigen);
my $u = canonical_gate(0.25, 0.125, 0.0625);
my $r = symmetric_unitary_eigen(magic_basis($u));
printf "%.6f %.6f %.6f %.6f\n", @{ $r->{phases} };
```

```text
-0.437500 -0.062500 0.187500 0.312500
```

- **Method:** It runs a joint Jacobi method on the real part and the imaginary part at the same time.

### `unitarity_defect`

**In plain words:** Tells you how far a matrix is from a valid gate. You need it to see if a matrix is good enough before you use it.

- **Call:** `Math::RiceMath::Unitary::unitarity_defect($d, $u)`. The single precision call is `unitarity_defect_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | The size of the square matrices (2 for a one-qubit gate, 4 for a two-qubit gate). | 1 to 16; the matrices must hold d*d entries |
  | `u` | array reference | none | The matrix as a flat list of row-major real and imaginary parts. | 2*d*d finite numbers; unitary within 2^-10 |

- **Result:** A number with no unit. 0 means the matrix is exactly unitary. The other functions accept a matrix when the number is at most 2^-10. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when `d` is 0 or more than 16, when the length of `u` is not d times d, or when an entry is NaN or infinite. Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(rx unitarity_defect);
my $g = rx(0.5);
my $r = unitarity_defect(2, $g->{m});
printf "%.6f\n", $r;
```

```text
0.000000
```

- **Method:** It finds the largest real or imaginary part of the matrix (U-dagger times U) minus the identity.

### `trace_overlap`

**In plain words:** Gives one complex number that tells how much two gates agree. You need it as a base for the other scores.

- **Call:** `Math::RiceMath::Unitary::trace_overlap($d, $u, $v)`. The single precision call is `trace_overlap_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | The size of the square matrices (2 for a one-qubit gate, 4 for a two-qubit gate). | 1 to 16; the matrices must hold d*d entries |
  | `u` | array reference | none | The matrix as a flat list of row-major real and imaginary parts. | 2*d*d finite numbers; unitary within 2^-10 |
  | `v` | array reference | none | The second matrix, in the same form. | 2*d*d finite numbers; unitary within 2^-10 |

- **Result:** A complex number. Its size is between 0 and d. The size is d when the gates are the same up to a global phase. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(rx ry trace_overlap);
my $g = rx(0.5);
my $h = ry(0.25);
my $r = trace_overlap(2, $g->{m}, $h->{m});
printf "%.6f %.6f\n", $r->{re}, $r->{im};
```

```text
1.922705 0.000000
```

- **Method:** It sums the diagonal of (U-dagger times V).

### `process_fidelity`

**In plain words:** Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1. You need it to rate a gate that a machine did.

- **Call:** `Math::RiceMath::Unitary::process_fidelity($d, $u, $v)`. The single precision call is `process_fidelity_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | The size of the square matrices (2 for a one-qubit gate, 4 for a two-qubit gate). | 1 to 16; the matrices must hold d*d entries |
  | `u` | array reference | none | The matrix as a flat list of row-major real and imaginary parts. | 2*d*d finite numbers; unitary within 2^-10 |
  | `v` | array reference | none | The second matrix, in the same form. | 2*d*d finite numbers; unitary within 2^-10 |

- **Result:** A number from 0 to 1. 1 means the gates are the same up to a global phase. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(rx ry process_fidelity);
my $g = rx(0.5);
my $h = ry(0.25);
my $r = process_fidelity(2, $g->{m}, $h->{m});
printf "%.6f\n", $r;
```

```text
0.924199
```

- **Method:** It squares the size of the trace overlap and divides by d squared.

### `average_gate_fidelity`

**In plain words:** Gives the average score of a real gate over all input states. You need it when a paper or a machine report uses this score.

- **Call:** `Math::RiceMath::Unitary::average_gate_fidelity($d, $u, $v)`. The single precision call is `average_gate_fidelity_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | The size of the square matrices (2 for a one-qubit gate, 4 for a two-qubit gate). | 1 to 16; the matrices must hold d*d entries |
  | `u` | array reference | none | The matrix as a flat list of row-major real and imaginary parts. | 2*d*d finite numbers; unitary within 2^-10 |
  | `v` | array reference | none | The second matrix, in the same form. | 2*d*d finite numbers; unitary within 2^-10 |

- **Result:** A number from 0 to 1. 1 means the gates are the same up to a global phase. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(rx ry average_gate_fidelity);
my $g = rx(0.5);
my $h = ry(0.25);
my $r = average_gate_fidelity(2, $g->{m}, $h->{m});
printf "%.6f\n", $r;
```

```text
0.949466
```

- **Method:** It uses the formula (d times the process fidelity plus 1) divided by (d plus 1).

### `average_gate_infidelity`

**In plain words:** Gives the size of the error of a real gate, as a number near 0 when the gate is good. You need it for small errors, where a fidelity near 1 loses digits.

- **Call:** `Math::RiceMath::Unitary::average_gate_infidelity($d, $u, $v)`. The single precision call is `average_gate_infidelity_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | The size of the square matrices (2 for a one-qubit gate, 4 for a two-qubit gate). | 1 to 16; the matrices must hold d*d entries |
  | `u` | array reference | none | The matrix as a flat list of row-major real and imaginary parts. | 2*d*d finite numbers; unitary within 2^-10 |
  | `v` | array reference | none | The second matrix, in the same form. | 2*d*d finite numbers; unitary within 2^-10 |

- **Result:** A number from 0 to 1. 0 means the gates are the same up to a global phase. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(rx ry average_gate_infidelity);
my $g = rx(0.5);
my $h = ry(0.25);
my $r = average_gate_infidelity(2, $g->{m}, $h->{m});
printf "%.6f\n", $r;
```

```text
0.050534
```

- **Method:** It computes 1 minus the average gate fidelity in a way that keeps the digits when the error is small.

### `frobenius_distance`

**In plain words:** Tells you how far apart two gates are, as a plain distance. A global phase counts as a difference. You need it when the phase matters.

- **Call:** `Math::RiceMath::Unitary::frobenius_distance($d, $u, $v)`. The single precision call is `frobenius_distance_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | The size of the square matrices (2 for a one-qubit gate, 4 for a two-qubit gate). | 1 to 16; the matrices must hold d*d entries |
  | `u` | array reference | none | The matrix as a flat list of row-major real and imaginary parts. | 2*d*d finite numbers; unitary within 2^-10 |
  | `v` | array reference | none | The second matrix, in the same form. | 2*d*d finite numbers; unitary within 2^-10 |

- **Result:** A distance with no unit, 0 or more. It is 0 only when the matrices are equal. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(rx ry frobenius_distance);
my $g = rx(0.5);
my $h = ry(0.25);
my $r = frobenius_distance(2, $g->{m}, $h->{m});
printf "%.6f\n", $r;
```

```text
0.393179
```

- **Method:** It takes the square root of the sum of the squared sizes of the entries of U minus V.

### `phase_invariant_distance`

**In plain words:** Tells you how far apart two gates are, and it ignores the global phase. You need it when two gates that differ only by a global phase are the same for you.

- **Call:** `Math::RiceMath::Unitary::phase_invariant_distance($d, $u, $v)`. The single precision call is `phase_invariant_distance_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | integer | none | The size of the square matrices (2 for a one-qubit gate, 4 for a two-qubit gate). | 1 to 16; the matrices must hold d*d entries |
  | `u` | array reference | none | The matrix as a flat list of row-major real and imaginary parts. | 2*d*d finite numbers; unitary within 2^-10 |
  | `v` | array reference | none | The second matrix, in the same form. | 2*d*d finite numbers; unitary within 2^-10 |

- **Result:** A distance with no unit, 0 or more. It is 0 when the gates are the same up to a global phase. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(rx ry phase_invariant_distance);
my $g = rx(0.5);
my $h = ry(0.25);
my $r = phase_invariant_distance(2, $g->{m}, $h->{m});
printf "%.6f\n", $r;
```

```text
0.393179
```

- **Method:** It computes the square root of 2 times (d minus the size of the trace overlap) in a way that keeps the digits near 0.

### `zyz_angles`

**In plain words:** Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. You need it when a machine can do only these turns.

- **Call:** `Math::RiceMath::Unitary::zyz_angles($u)`. The single precision call is `zyz_angles_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | hash reference | none | The gate, as `{ m => [...] }` with 8 numbers (row-major real and imaginary parts). | finite; unitary within 2^-10 |

- **Result:** Four angles in radians: `theta` from 0 to pi; `phi`, `lambda` and `phase` from -pi (not included) to pi. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when an entry is NaN or infinite, or when the matrix is not unitary within 2^-10. Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(rx zyz_angles);
my $g = rx(0.5);
my $r = zyz_angles($g);
printf "%.6f %.6f %.6f %.6f\n", @{$r}{qw(theta phi lambda phase)};
```

```text
0.500000 -1.570796 1.570796 0.000000
```

- **Method:** It removes the global phase with the determinant and reads the angles from the entries.

### `u3_angles`

**In plain words:** Gives the three angles that you need for the `u3` gate to make the same gate. You need it when a machine takes gates as `u3`.

- **Call:** `Math::RiceMath::Unitary::u3_angles($u)`. The single precision call is `u3_angles_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | hash reference | none | The gate, as `{ m => [...] }` with 8 numbers (row-major real and imaginary parts). | finite; unitary within 2^-10 |

- **Result:** Four angles in radians. `theta`, `phi` and `lambda` go into `u3`. `phase` is the global phase that is left. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when an entry is NaN or infinite, or when the matrix is not unitary within 2^-10. Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(rx u3_angles);
my $g = rx(0.5);
my $r = u3_angles($g);
printf "%.6f %.6f %.6f %.6f\n", @{$r}{qw(theta phi lambda phase)};
```

```text
0.500000 -1.570796 1.570796 0.000000
```

- **Method:** It takes the Z-Y-Z angles and moves a part of the phase into the global phase.

### `zxz_angles`

**In plain words:** Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. You need it when a machine can do only these turns.

- **Call:** `Math::RiceMath::Unitary::zxz_angles($u)`. The single precision call is `zxz_angles_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | hash reference | none | The gate, as `{ m => [...] }` with 8 numbers (row-major real and imaginary parts). | finite; unitary within 2^-10 |

- **Result:** Four angles in radians: `theta`, `phi`, `lambda` and `phase`. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when an entry is NaN or infinite, or when the matrix is not unitary within 2^-10. Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(rx zxz_angles);
my $g = rx(0.5);
my $r = zxz_angles($g);
printf "%.6f %.6f %.6f %.6f\n", @{$r}{qw(theta phi lambda phase)};
```

```text
0.500000 0.000000 0.000000 0.000000
```

- **Method:** It uses the Z-Y-Z split and moves the axis of the middle turn from Y to X.

### `weyl_chamber`

**In plain words:** Moves four phases into the Weyl chamber and gives the three coordinates of the gate. You need it when you already have the phases and want the coordinates.

- **Call:** `Math::RiceMath::Unitary::weyl_chamber($phases)`. The single precision call is `weyl_chamber_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `phases` | array reference | radians | The four eigenvalue phases. | 4 finite numbers |

- **Result:** The three coordinates (largest first, each in radians), the steps of the move and some middle values. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when a phase is NaN or infinite, or when half of the sum is not within 2^-10 of a multiple of pi. Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(weyl_chamber);
my $r = weyl_chamber([0.4, 0.1, -0.2, -0.3]);
printf "%.6f %.6f %.6f %d\n", @{ $r->{c} }, $r->{count};
```

```text
0.125000 0.050000 -0.025000 1
```

- **Method:** It applies a short list of steps that fold the point into the chamber.

### `weyl_coordinates`

**In plain words:** Tells where a two-qubit gate is in the Weyl chamber. You need it to know how much the gate entangles the qubits, or to see if two gates are the same up to one-qubit gates.

- **Call:** `Math::RiceMath::Unitary::weyl_coordinates($u)`. The single precision call is `weyl_coordinates_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | hash reference | none | The gate, as `{ m => [...] }` with 32 numbers (row-major real and imaginary parts). | finite; unitary within 2^-10 |

- **Result:** Three numbers in radians, `c0`, `c1` and `c2`, with c0 at most pi/4, c0 at least c1, and c1 at least the size of c2. The identity gives 0, 0, 0. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when a step does not converge. Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(canonical_gate weyl_coordinates);
my $u = canonical_gate(0.25, 0.125, 0.0625);
my $r = weyl_coordinates($u);
printf "%.6f %.6f %.6f\n", @{$r};
```

```text
0.250000 0.125000 0.062500
```

- **Method:** It removes the global phase, changes to the magic basis, finds the phases of the matrix and folds them into the chamber.

### `makhlin_invariants`

**In plain words:** Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference. You need it to test if two two-qubit gates are of the same kind.

- **Call:** `Math::RiceMath::Unitary::makhlin_invariants($u)`. The single precision call is `makhlin_invariants_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | hash reference | none | The gate, as `{ m => [...] }` with 32 numbers (row-major real and imaginary parts). | finite; unitary within 2^-10 |

- **Result:** Three numbers with no unit: the real part of G1, the imaginary part of G1 and G2. The identity gives 1, 0, 3. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when an entry is NaN or infinite, or when the matrix is not unitary within 2^-10. Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(canonical_gate makhlin_invariants);
my $u = canonical_gate(0.25, 0.125, 0.0625);
my $r = makhlin_invariants($u);
printf "%.6f %.6f %.6f\n", @{$r};
```

```text
0.711554 0.024952 2.386797
```

- **Method:** It forms the matrix in the magic basis and takes two traces of its symmetric product.

### `makhlin_from_weyl`

**In plain words:** Turns the three Weyl coordinates of a gate into its three Makhlin numbers. You need it when you have the coordinates and not the matrix.

- **Call:** `Math::RiceMath::Unitary::makhlin_from_weyl($c)`. The single precision call is `makhlin_from_weyl_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | array reference | radians | The three Weyl coordinates. | 3 finite numbers |

- **Result:** Three numbers with no unit: the real part of G1, the imaginary part of G1 and G2. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when one of the three numbers is NaN or infinite. Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(makhlin_from_weyl);
my $r = makhlin_from_weyl([0.25, 0.125, 0.0625]);
printf "%.6f %.6f %.6f\n", @{$r};
```

```text
0.711554 0.024952 2.386797
```

- **Method:** It puts the coordinates in the closed formulas for G1 and G2.

### `kak_decompose`

**In plain words:** Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. You need it to build a two-qubit gate from the simple parts that a machine can do.

- **Call:** `Math::RiceMath::Unitary::kak_decompose($u)`. The single precision call is `kak_decompose_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | hash reference | none | The gate, as `{ m => [...] }` with 32 numbers (row-major real and imaginary parts). | finite; unitary within 2^-10 |

- **Result:** A global phase in radians (from -pi, not included, to pi), four 2 by 2 matrices (`a0`, `a1`, `b0`, `b1`) and the three coordinates `c` of the core part. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when a step does not converge. Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(canonical_gate kak_decompose);
my $u = canonical_gate(0.25, 0.125, 0.0625);
my $r = kak_decompose($u);
printf "%.6f %.6f %.6f %.6f\n", $r->{phase}, @{ $r->{c} };
```

```text
0.000000 0.250000 0.125000 0.062500
```

- **Method:** It removes the global phase, finds the Weyl coordinates and then solves for the one-qubit gates on each side.

### `kron_factor`

**In plain words:** Splits a two-qubit gate that does not entangle into its two one-qubit gates. You need it to find what each qubit does alone.

- **Call:** `Math::RiceMath::Unitary::kron_factor($u)`. The single precision call is `kron_factor_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | hash reference | none | The gate, as `{ m => [...] }` with 32 numbers (row-major real and imaginary parts). | finite; unitary within 2^-10 |

- **Result:** A global phase in radians and two 2 by 2 matrices, `a` for the first qubit and `b` for the second. The pair (-a, -b) is also correct. In Perl, a matrix is a hash reference `{ m => [...] }`, and a list of numbers is an array reference.
- **Errors:** The call throws an error object (see `## Errors`) when an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when the gate is not a product of two one-qubit gates (for example the CNOT gate). Correct the input and call again.
- **Example:** a short program and its printed result.

```perl
use Math::RiceMath::Unitary qw(rx ry kron kron_factor);
my $g = rx(0.5);
my $h = ry(0.25);
my $v = kron($g, $h);
my $r = kron_factor($v);
printf "%.6f %.6f %.6f\n", $r->{phase}, @{ $r->{a} }[0, 1];
```

```text
0.000000 0.968912 0.000000
```

- **Method:** It picks the largest block of the matrix, reads one factor from it and then finds the other factor.

## Errors

A function throws an object of the class `Math::RiceMath::Unitary::Error`. The object turns into its message when you print it.
The class of the object tells the kind of the error:

- `Math::RiceMath::Unitary::Error::InvalidInput`: an input is not valid (for example NaN, or a matrix that is not unitary).
- `Math::RiceMath::Unitary::Error::NoValue`: the input is valid, but the function has no answer for it (for example `kron_factor` of a gate that entangles).
- `Math::RiceMath::Unitary::Error::NullPointer`, `Panic` and `UnknownError`: a fault inside the library. Report it on the issues page.
- `Math::RiceMath::Unitary::Error::LibraryNotFound`: Perl could not find the C library. Build it, or set `RICEMATH_UNITARY_LIB`.

Each object has these methods: `status`, `kind` (a number), `kind_name` (a word such as `invalid_input`), `field` (the name of the input that is wrong), `reason` (the cause), and `position` (a number from 0, or `undef`).
The methods `expected`, `found`, `index`, `expected_value` and `found_value` give a number when the library sets it, and `undef` when it does not.
A wrong Perl shape (for example a matrix with the wrong count of numbers) throws before the library runs. A call with the wrong count of arguments does the same.

Catch an error with `eval`, as the second Quick start program shows. Test the class with `isa`.

## Number types

- Perl numbers are double precision floats. A function without suffix works in double precision.
- A function with the suffix `_f32` works in single precision (32 bits). It gives results with fewer correct digits.
- A matrix is a hash reference `{ m => [...] }`: 8 numbers for a 2 by 2 matrix and 32 numbers for a 4 by 4 matrix. Each complex number takes two places (real part, then imaginary part).
- A complex result is a hash reference with `re` and `im`. A list of numbers is an array reference.
- Angles are in radians.

## Accuracy

The tests compare each function with values from mpmath at 60 digits, in single and in double precision.
The tests cover 26 functions, with 369 test rows for each precision. Of these rows, 70 must give an error.
For 12 functions, numpy and scipy give a second set of values.
The largest allowed error for each function is 32 `eps * scale`. Here `eps` is the smallest step of the number type.
Two functions have a larger limit: `special_unitary` in double precision (64), and `average_gate_infidelity` (512 in single precision and 268435456 in double precision).
The Perl module gives the same bits as the C library for every test row.
See the [validation report](https://github.com/ricemath/ricemath-unitary/blob/main/docs/validation-report.json).

## Release notes

The newest release is first. This list holds only what a Perl user can see. The full list is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-unitary/blob/main/CHANGELOG.md).

- The Perl module is in the repository. No registry has it, so you build it from a checkout.
- It has the same version number as the Rust crate: 0.1.2.
- The Rust crate `ricemath-unitary` 0.1.1 (2026-12-08) and 0.1.0 (2026-12-08) are on crates.io. They give the same results as the Perl module.

## Help

If something is wrong or unclear, open a ticket on the [issues page](https://github.com/ricemath/ricemath-unitary/issues).

Not in this language: batch_kernel, force_scalar_kernel, frobenius_distance_batch, kron_batch, trace_overlap_batch.
The batch functions are in the Rust library only.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

These notes are for people who work on the binding.

- `perl/lib/Math/RiceMath/Unitary.pm` holds one table of functions. A loop makes the double and the `_f32` call of each row from it.
- `perl/lib/Math/RiceMath/Unitary/FFI.pm` loads the C library and defines the records of the C interface.
- `perl/lib/Math/RiceMath/Unitary/Error.pm` makes the error objects from the C error record.
- Each call makes its own result record and error record.
- The test `perl/t/10-replay.t` replays the results of the native test run. The test `perl/t/20-page.t` runs each example of this page and compares its output with the page. The Rust test `tests/perl_page.rs` replays the same examples with the library.
