# C library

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

The C interface has 56 functions. They work in `double` and in `float`. The library allocates no memory and keeps no state. The header also works in C++.

## Install

The C library is in this repository. It is in no package registry. Build it from a checkout of the repository. You need Rust (1.85 or newer) and a C compiler.

```sh
cargo build --release -p ricemath-unitary-capi
```

- Supported language: C99, with the standard library only.
- Platform that the tests run on: Linux with `cc`.
- Output: `target/release/libricemath_unitary_capi.a` (static) and `target/release/libricemath_unitary_capi.so` (shared).
- Import line: `#include "ricemath_unitary.h"`. The header is [capi/include/ricemath_unitary.h](https://github.com/ricemath/ricemath-unitary/blob/main/capi/include/ricemath_unitary.h).

Compile and link your program like this:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_unitary_capi.a -ldl -lpthread -lm -o prog
```

## Prebuilt archives

Get the archives from [GitHub Releases](https://github.com/ricemath/ricemath-unitary/releases).
A `v<version>` or `c-v<version>` tag builds the C archives.
A manual workflow run only builds workflow artifacts.
It does not upload release assets.

The archive name is `ricemath-unitary-capi-<version>-<target>.tar.gz`.
On Windows, the name is `ricemath-unitary-capi-<version>-<target>.zip`.
A build for a fixed processor level adds the level: `ricemath-unitary-capi-<version>-<target>-<level>`.
Use the normal archive first. It runs on every processor of its target.
These archives exist:

| Archive | Target | System | Level |
|---|---|---|---|
| normal, recommended | `x86_64-unknown-linux-gnu` | Linux, x86-64, glibc | baseline |
| normal, recommended | `aarch64-unknown-linux-gnu` | Linux, AArch64, glibc | baseline |
| normal, recommended | `x86_64-apple-darwin` | macOS, Intel | baseline |
| normal, recommended | `aarch64-apple-darwin` | macOS, Apple silicon | baseline |
| normal, recommended | `x86_64-pc-windows-msvc` | Windows, x86-64, MSVC | baseline |
| normal, recommended | `aarch64-pc-windows-msvc` | Windows on ARM64, MSVC | baseline |
| optional | `x86_64-unknown-linux-gnu` | Linux, x86-64, glibc | `x86-64-v3` |
| optional | `x86_64-unknown-linux-gnu` | Linux, x86-64, glibc | `x86-64-v4` |
| optional | `x86_64-pc-windows-msvc` | Windows, x86-64, MSVC | `x86-64-v3` |
| optional | `x86_64-pc-windows-msvc` | Windows, x86-64, MSVC | `x86-64-v4` |

The level builds use `-C target-cpu=<level> -C target-feature=-fma`.
No fused multiply-add is used, so the results have the same bits as the normal archive.
Each level archive is replayed against the baseline results on a processor with that level.
If the build machine has no `x86-64-v4` processor, the archive is built and not run.
The release text then has a line `<target> <level>: built and not run`.

To see the level of a Linux processor, run:

```sh
/lib64/ld-linux-x86-64.so.2 --help
```

The end of the output lists the levels, for example `x86-64-v3 (supported, searched)`.
A program of a level archive stops on a processor below that level.
Use the normal archive when you are not sure.

Each archive has one folder with the same name as the archive, without its extension.
The folder contains `include/ricemath_unitary.h`, the libraries in `lib/`,
and `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
Linux and macOS archives contain shared and static libraries.
The Windows archive contains the DLL and its `.dll.lib` import library.
It also contains the static `.lib` library when the build produces it.
Use the import library to link a program that loads the DLL.
Keep the DLL next to the program or on its library search path.

Download `SHA256SUMS.txt` and all ten archives from the same release into one folder.
Run this command in that folder:

```sh
sha256sum -c SHA256SUMS.txt
```

Each archive must show `OK`.
Do not use an archive if its checksum fails.
Extract the archive for your target.
Use its `include/` folder for headers and its `lib/` folder for linking.
The Linux archives are built on Ubuntu 24.04.
Use a system with compatible glibc and system libraries.

## Quick start

A program that gets a result. It finds the Weyl coordinates of a two-qubit gate:

<!-- program -->
```c
#include <stdio.h>
#include "ricemath_unitary.h"

int main(void) {
    rm_unitary_mat4 gate;
    double c[3] = {0.0, 0.0, 0.0};
    rm_unitary_canonical_gate(0.3, 0.2, 0.1, &gate, NULL);
    int32_t status = rm_unitary_weyl_coordinates(&gate, c, NULL);
    printf("status %d: %.17g %.17g %.17g\n", status, c[0], c[1], c[2]);
    return 0;
}
```

```text
status 0: 0.30000000000000004 0.19999999999999996 0.10000000000000009
```

A program that shows an error. It gives `rx` an infinite angle:

<!-- program -->
```c
#include <stdio.h>
#include <math.h>
#include "ricemath_unitary.h"

int main(void) {
    rm_unitary_mat2 gate;
    rm_unitary_error_detail detail;
    int32_t status = rm_unitary_rx(INFINITY, &gate, &detail);
    if (status != RM_UNITARY_OK) {
        printf("status %d, kind %s, field %s, reason %s\n", status,
               rm_unitary_error_kind_name(rm_unitary_error_kind(status)), detail.field, detail.reason);
    }
    return 0;
}
```

```text
status 257, kind invalid_input, field theta, reason must be finite
```

## Functions

The index has one row for each function. Each name links to its section. The name of the single-precision form adds `_f32`.

| Function | Group |
|---|---|
| [`rm_unitary_rx`](#rx) | Build gates |
| [`rm_unitary_ry`](#ry) | Build gates |
| [`rm_unitary_rz`](#rz) | Build gates |
| [`rm_unitary_u3`](#u3) | Build gates |
| [`rm_unitary_canonical_gate`](#canonical_gate) | Build gates |
| [`rm_unitary_kron`](#kron) | Build gates |
| [`rm_unitary_special_unitary`](#special_unitary) | Change the form of a gate |
| [`rm_unitary_magic_basis`](#magic_basis) | Change the form of a gate |
| [`rm_unitary_from_magic_basis`](#from_magic_basis) | Change the form of a gate |
| [`rm_unitary_symmetric_unitary_eigen`](#symmetric_unitary_eigen) | Change the form of a gate |
| [`rm_unitary_unitarity_defect`](#unitarity_defect) | Check and compare gates |
| [`rm_unitary_trace_overlap`](#trace_overlap) | Check and compare gates |
| [`rm_unitary_process_fidelity`](#process_fidelity) | Check and compare gates |
| [`rm_unitary_average_gate_fidelity`](#average_gate_fidelity) | Check and compare gates |
| [`rm_unitary_average_gate_infidelity`](#average_gate_infidelity) | Check and compare gates |
| [`rm_unitary_frobenius_distance`](#frobenius_distance) | Check and compare gates |
| [`rm_unitary_phase_invariant_distance`](#phase_invariant_distance) | Check and compare gates |
| [`rm_unitary_zyz_angles`](#zyz_angles) | Euler angles of a one-qubit gate |
| [`rm_unitary_u3_angles`](#u3_angles) | Euler angles of a one-qubit gate |
| [`rm_unitary_zxz_angles`](#zxz_angles) | Euler angles of a one-qubit gate |
| [`rm_unitary_weyl_chamber`](#weyl_chamber) | Two-qubit gates |
| [`rm_unitary_weyl_coordinates`](#weyl_coordinates) | Two-qubit gates |
| [`rm_unitary_makhlin_invariants`](#makhlin_invariants) | Two-qubit gates |
| [`rm_unitary_makhlin_from_weyl`](#makhlin_from_weyl) | Two-qubit gates |
| [`rm_unitary_kak_decompose`](#kak_decompose) | Two-qubit gates |
| [`rm_unitary_kron_factor`](#kron_factor) | Two-qubit gates |

### `rx`

- **In plain words:** Builds the gate that turns one qubit about the X axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `int32_t rm_unitary_rx(double theta, rm_unitary_mat2 *out, rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_rx_f32(float theta, rm_unitary_mat2_f32 *out, rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | `double` | radians | turn angle | finite (not NaN or infinite) |
  | `out` | `rm_unitary_mat2 *` | see result | output storage | not null; writable, aligned |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: A 2 by 2 unitary matrix. In C, that is 2 by 2 matrix, entries `re` and `im`.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: `theta` is NaN or infinite. Correct the input.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: rx -->
  ```c
  rm_unitary_mat2 m;
  int32_t s = rm_unitary_rx(0.5, &m, NULL);
  printf("%d %.17g %.17g\n", s, m.m[0][0].re, m.m[0][1].im);
  ```

  ```text
  0 0.96891242171064473 -0.24740395925452294
  ```

- **Method:** It forms cos(theta/2) and sin(theta/2) and puts them in the matrix of the X turn.

### `ry`

- **In plain words:** Builds the gate that turns one qubit about the Y axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `int32_t rm_unitary_ry(double theta, rm_unitary_mat2 *out, rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_ry_f32(float theta, rm_unitary_mat2_f32 *out, rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | `double` | radians | turn angle | finite (not NaN or infinite) |
  | `out` | `rm_unitary_mat2 *` | see result | output storage | not null; writable, aligned |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: A 2 by 2 unitary matrix with real entries. In C, that is 2 by 2 matrix.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: `theta` is NaN or infinite. Correct the input.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: ry -->
  ```c
  rm_unitary_mat2 m;
  int32_t s = rm_unitary_ry(0.5, &m, NULL);
  printf("%d %.17g %.17g\n", s, m.m[0][0].re, m.m[0][1].re);
  ```

  ```text
  0 0.96891242171064473 -0.24740395925452294
  ```

- **Method:** It forms cos(theta/2) and sin(theta/2) and puts them in the matrix of the Y turn.

### `rz`

- **In plain words:** Builds the gate that turns one qubit about the Z axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `int32_t rm_unitary_rz(double theta, rm_unitary_mat2 *out, rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_rz_f32(float theta, rm_unitary_mat2_f32 *out, rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | `double` | radians | turn angle | finite (not NaN or infinite) |
  | `out` | `rm_unitary_mat2 *` | see result | output storage | not null; writable, aligned |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: A 2 by 2 unitary matrix. Only its diagonal has values. In C, that is 2 by 2 matrix.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: `theta` is NaN or infinite. Correct the input.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: rz -->
  ```c
  rm_unitary_mat2 m;
  int32_t s = rm_unitary_rz(0.5, &m, NULL);
  printf("%d %.17g %.17g\n", s, m.m[0][0].re, m.m[0][0].im);
  ```

  ```text
  0 0.96891242171064473 -0.24740395925452294
  ```

- **Method:** It forms cos(theta/2) and sin(theta/2) and puts them on the diagonal as a phase pair.

### `u3`

- **In plain words:** Builds any one-qubit gate from three angles. You need it when a machine takes gates in the form of three angles.

- **Call:** `int32_t rm_unitary_u3(double theta, double phi, double lambda, rm_unitary_mat2 *out, rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_u3_f32(float theta, float phi, float lambda, rm_unitary_mat2_f32 *out, rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | `double` | radians | how far the gate turns | finite (not NaN or infinite) |
  | `phi` | `double` | radians | angle of the first phase | finite (not NaN or infinite) |
  | `lambda` | `double` | radians | angle of the second phase | finite (not NaN or infinite) |
  | `out` | `rm_unitary_mat2 *` | see result | output storage | not null; writable, aligned |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: A 2 by 2 unitary matrix. In C, that is 2 by 2 matrix.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: one of the three angles is NaN or infinite. Correct the input.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: u3 -->
  ```c
  rm_unitary_mat2 m;
  int32_t s = rm_unitary_u3(0.5, 0.3, 0.2, &m, NULL);
  printf("%d %.17g %.17g %.17g\n", s, m.m[0][0].re, m.m[1][0].re, m.m[1][0].im);
  ```

  ```text
  0 0.96891242171064473 0.23635402982999043 0.073112869167730243
  ```

- **Method:** It writes the standard three-angle matrix with cos(theta/2), sin(theta/2) and the two phases.

### `canonical_gate`

- **In plain words:** Builds the core part of a two-qubit gate from three numbers. You need it to make a test gate, or to put back the core part after a KAK decomposition.

- **Call:** `int32_t rm_unitary_canonical_gate(double a, double b, double c, rm_unitary_mat4 *out, rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_canonical_gate_f32(float a, float b, float c, rm_unitary_mat4_f32 *out, rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `double` | radians | strength of the XX interaction | finite (not NaN or infinite) |
  | `b` | `double` | radians | strength of the YY interaction | finite (not NaN or infinite) |
  | `c` | `double` | radians | strength of the ZZ interaction | finite (not NaN or infinite) |
  | `out` | `rm_unitary_mat4 *` | see result | output storage | not null; writable, aligned |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: A 4 by 4 unitary matrix. In C, that is 4 by 4 matrix.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: one of the three numbers is NaN or infinite. Correct the input.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: canonical_gate -->
  ```c
  rm_unitary_mat4 g;
  int32_t s = rm_unitary_canonical_gate(0.3, 0.2, 0.1, &g, NULL);
  printf("%d %.17g %.17g %.17g\n", s, g.m[0][0].re, g.m[0][0].im, g.m[0][3].im);
  ```

  ```text
  0 0.99003328892062092 0.099334665397530622 0.099334665397530594
  ```

- **Method:** It writes the matrix of exp(i (a XX + b YY + c ZZ)) in closed form.

### `kron`

- **In plain words:** Puts two one-qubit gates side by side and gives one two-qubit gate. You need it when two gates act at the same time on two different qubits.

- **Call:** `int32_t rm_unitary_kron(const rm_unitary_mat2 *a, const rm_unitary_mat2 *b, rm_unitary_mat4 *out, rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_kron_f32(const rm_unitary_mat2_f32 *a, const rm_unitary_mat2_f32 *b, rm_unitary_mat4_f32 *out, rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `const rm_unitary_mat2 *` | none | gate for the first qubit | not null; entries finite (not NaN or infinite); not checked for unitarity |
  | `b` | `const rm_unitary_mat2 *` | none | gate for the second qubit | not null; entries finite (not NaN or infinite); not checked for unitarity |
  | `out` | `rm_unitary_mat4 *` | see result | output storage | not null; writable, aligned |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: A 4 by 4 matrix, the Kronecker product of `a` and `b`. In C, that is 4 by 4 matrix.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: an entry of `a` or `b` is NaN or infinite. The function does not check that the matrices are unitary. Correct the input.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: kron -->
  ```c
  rm_unitary_mat2 a, b;
  rm_unitary_mat4 k;
  rm_unitary_rx(0.5, &a, NULL);
  rm_unitary_rz(0.3, &b, NULL);
  int32_t s = rm_unitary_kron(&a, &b, &k, NULL);
  printf("%d %.17g %.17g\n", s, k.m[0][0].re, k.m[0][0].im);
  ```

  ```text
  0 0.9580325796404553 -0.14479246283091116
  ```

- **Method:** It multiplies each entry of `a` by the whole matrix `b`.

### `special_unitary`

- **In plain words:** Removes the global phase of a two-qubit gate, so that its determinant is 1. You need it before work that needs this form. It also cleans a gate that has small rounding errors.

- **Call:** `int32_t rm_unitary_special_unitary(const rm_unitary_mat4 *u, rm_unitary_mat4 *out_x, double *out_g, rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_special_unitary_f32(const rm_unitary_mat4_f32 *u, rm_unitary_mat4_f32 *out_x, float *out_g, rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `const rm_unitary_mat4 *` | none | the gate | not null; 4 by 4; entries finite (not NaN or infinite); unitary within 2^-10 |
  | `out_x` | `rm_unitary_mat4 *` | none | output: matrix with determinant 1 | not null; writable |
  | `out_g` | `double *` | radians | output: removed phase | not null; writable |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: A pair. The first item is the 4 by 4 matrix with determinant 1. The second item is the removed phase in radians, between -pi/4 and pi/4. In C, that is `out_x` is the matrix with determinant 1; `out_g` is the removed phase in radians.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when the clean-up does not converge. Correct the input.
  - `RM_UNITARY_NO_VALUE` (2): a step does not converge. Check that the matrix is a real gate.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: special_unitary -->
  ```c
  rm_unitary_mat4 g;
  rm_unitary_canonical_gate(0.3, 0.2, 0.1, &g, NULL);
  rm_unitary_mat4 x;
  double phase;
  int32_t s = rm_unitary_special_unitary(&g, &x, &phase, NULL);
  printf("%d %.17g %.17g\n", s, phase, x.m[0][0].re);
  ```

  ```text
  0 6.0590303916938201e-18 0.99003328892062092
  ```

- **Method:** It cleans the matrix with a repeated step and then divides by the fourth root of its determinant.

### `magic_basis`

- **In plain words:** Writes a two-qubit gate in the magic basis. You need it when you study how much a gate entangles the qubits.

- **Call:** `int32_t rm_unitary_magic_basis(const rm_unitary_mat4 *u, rm_unitary_mat4 *out, rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_magic_basis_f32(const rm_unitary_mat4_f32 *u, rm_unitary_mat4_f32 *out, rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `const rm_unitary_mat4 *` | none | the gate | not null; entries finite (not NaN or infinite); need not be unitary |
  | `out` | `rm_unitary_mat4 *` | see result | output storage | not null; writable, aligned |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: A 4 by 4 matrix, the same gate in the magic basis. In C, that is 4 by 4 matrix.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: an entry of `u` is NaN or infinite. Correct the input.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: magic_basis -->
  ```c
  rm_unitary_mat4 g;
  rm_unitary_canonical_gate(0.3, 0.2, 0.1, &g, NULL);
  rm_unitary_mat4 y;
  int32_t s = rm_unitary_magic_basis(&g, &y, NULL);
  printf("%d %.17g %.17g %.17g\n", s, y.m[0][0].re, y.m[0][0].im, y.m[0][1].re);
  ```

  ```text
  0 0.98006657784124174 0.19866933079506122 0
  ```

- **Method:** It multiplies by the fixed change-of-basis matrix on the left and its inverse on the right.

### `from_magic_basis`

- **In plain words:** Takes a gate that is written in the magic basis and gives it back in the usual basis. You need it to undo `magic_basis`.

- **Call:** `int32_t rm_unitary_from_magic_basis(const rm_unitary_mat4 *y, rm_unitary_mat4 *out, rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_from_magic_basis_f32(const rm_unitary_mat4_f32 *y, rm_unitary_mat4_f32 *out, rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `y` | `const rm_unitary_mat4 *` | none | gate in the magic basis | not null; entries finite (not NaN or infinite) |
  | `out` | `rm_unitary_mat4 *` | see result | output storage | not null; writable, aligned |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: A 4 by 4 matrix in the usual basis. In C, that is 4 by 4 matrix.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: an entry of `y` is NaN or infinite. Correct the input.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: from_magic_basis -->
  ```c
  rm_unitary_mat4 g;
  rm_unitary_canonical_gate(0.3, 0.2, 0.1, &g, NULL);
  rm_unitary_mat4 y, back;
  rm_unitary_magic_basis(&g, &y, NULL);
  int32_t s = rm_unitary_from_magic_basis(&y, &back, NULL);
  printf("%d %.17g %.17g\n", s, back.m[0][0].re, back.m[0][0].im);
  ```

  ```text
  0 0.99003328892062092 0.099334665397530622
  ```

- **Method:** It multiplies by the inverse of the change-of-basis matrix on the left and the matrix itself on the right.

### `symmetric_unitary_eigen`

- **In plain words:** Finds the hidden phases of a symmetric two-qubit matrix. You need it as a step to find the Weyl chamber point of a gate.

- **Call:** `int32_t rm_unitary_symmetric_unitary_eigen(const rm_unitary_mat4 *m, rm_unitary_symmetric_eigen *out, rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_symmetric_unitary_eigen_f32(const rm_unitary_mat4_f32 *m, rm_unitary_symmetric_eigen_f32 *out, rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `const rm_unitary_mat4 *` | none | symmetric unitary matrix | not null; entries finite (not NaN or infinite); unitary and symmetric within 2^-10 |
  | `out` | `rm_unitary_symmetric_eigen *` | see result | output storage | not null; writable, aligned |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: Four phases in radians, from small to large, between -pi and pi. Also a real 4 by 4 matrix whose columns are the matching directions. In C, that is `phases[4]` in radians, ascending; `o[4][4]` real, row-major, eigenvectors in columns.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when it is not symmetric within 2^-10. Correct the input.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: symmetric_unitary_eigen -->
  ```c
  rm_unitary_mat4 g;
  rm_unitary_canonical_gate(0.3, 0.2, 0.1, &g, NULL);
  rm_unitary_mat4 y;
  rm_unitary_symmetric_eigen e;
  rm_unitary_magic_basis(&g, &y, NULL);
  int32_t s = rm_unitary_symmetric_unitary_eigen(&y, &e, NULL);
  printf("%d %.17g %.17g %.17g %.17g\n", s, e.phases[0], e.phases[1], e.phases[2], e.phases[3]);
  ```

  ```text
  0 -0.59999999999999998 2.7755575615628914e-17 0.19999999999999998 0.39999999999999997
  ```

- **Method:** It runs a joint Jacobi method on the real part and the imaginary part at the same time.

### `unitarity_defect`

- **In plain words:** Tells you how far a matrix is from a valid gate. You need it to see if a matrix is good enough before you use it.

- **Call:** `int32_t rm_unitary_unitarity_defect(size_t d, const rm_unitary_complex *u, size_t u_len, double *out, rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_unitarity_defect_f32(size_t d, const rm_unitary_complex_f32 *u, size_t u_len, float *out, rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | side of each matrix (not the number of qubits) | 1 to 16 |
  | `u` | `const rm_unitary_complex *` | none | the matrix | not null; d*d entries, row-major; entries finite (not NaN or infinite) |
  | `u_len` | `size_t` | entries | length of `u` | must equal d*d |
  | `out` | `double *` | see result | output storage | not null; writable, aligned |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: A number with no unit. 0 means the matrix is exactly unitary. The other functions accept a matrix when the number is at most 2^-10. In C, that is one number, no unit.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: `d` is 0 or more than 16, when the length of `u` is not d times d, or when an entry is NaN or infinite. Correct the input.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: unitarity_defect -->
  ```c
  rm_unitary_mat2 u;
  double r;
  rm_unitary_rx(0.5, &u, NULL);
  int32_t s = rm_unitary_unitarity_defect(2, &u.m[0][0], 4, &r, NULL);
  printf("%d %.17g\n", s, r);
  ```

  ```text
  0 1.1102230246251565e-16
  ```

- **Method:** It finds the largest real or imaginary part of the matrix (U-dagger times U) minus the identity.

### `trace_overlap`

- **In plain words:** Gives one complex number that tells how much two gates agree. You need it as a base for the other scores.

- **Call:** `int32_t rm_unitary_trace_overlap(size_t d, const rm_unitary_complex *u, size_t u_len, const rm_unitary_complex *v, size_t v_len, rm_unitary_complex *out, rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_trace_overlap_f32(size_t d, const rm_unitary_complex_f32 *u, size_t u_len, const rm_unitary_complex_f32 *v, size_t v_len, rm_unitary_complex_f32 *out, rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | side of each matrix (not the number of qubits) | 1 to 16 |
  | `u` | `const rm_unitary_complex *` | none | wanted (first) gate | not null; d*d entries, row-major; unitary within 2^-10 |
  | `u_len` | `size_t` | entries | length of `u` | must equal d*d |
  | `v` | `const rm_unitary_complex *` | none | real (second) gate | not null; d*d entries, row-major; unitary within 2^-10 |
  | `v_len` | `size_t` | entries | length of `v` | must equal d*d |
  | `out` | `rm_unitary_complex *` | see result | output storage | not null; writable, aligned |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: A complex number. Its size is between 0 and d. The size is d when the gates are the same up to a global phase. In C, that is fields `re` and `im`, no unit.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the input.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: trace_overlap -->
  ```c
  rm_unitary_mat2 u, v;
  rm_unitary_rx(0.5, &u, NULL);
  rm_unitary_rx(0.4, &v, NULL);
  rm_unitary_complex r;
  int32_t s = rm_unitary_trace_overlap(2, &u.m[0][0], 4, &v.m[0][0], 4, &r, NULL);
  printf("%d %.17g %.17g\n", s, r.re, r.im);
  ```

  ```text
  0 1.9975005207899323 0
  ```

- **Method:** It sums the diagonal of (U-dagger times V).

### `process_fidelity`

- **In plain words:** Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1. You need it to rate a gate that a machine did.

- **Call:** `int32_t rm_unitary_process_fidelity(size_t d, const rm_unitary_complex *u, size_t u_len, const rm_unitary_complex *v, size_t v_len, double *out, rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_process_fidelity_f32(size_t d, const rm_unitary_complex_f32 *u, size_t u_len, const rm_unitary_complex_f32 *v, size_t v_len, float *out, rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | side of each matrix (not the number of qubits) | 1 to 16 |
  | `u` | `const rm_unitary_complex *` | none | wanted (first) gate | not null; d*d entries, row-major; unitary within 2^-10 |
  | `u_len` | `size_t` | entries | length of `u` | must equal d*d |
  | `v` | `const rm_unitary_complex *` | none | real (second) gate | not null; d*d entries, row-major; unitary within 2^-10 |
  | `v_len` | `size_t` | entries | length of `v` | must equal d*d |
  | `out` | `double *` | see result | output storage | not null; writable, aligned |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: A number from 0 to 1. 1 means the gates are the same up to a global phase. In C, that is one number, no unit.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the input.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: process_fidelity -->
  ```c
  rm_unitary_mat2 u, v;
  rm_unitary_rx(0.5, &u, NULL);
  rm_unitary_rx(0.4, &v, NULL);
  double r;
  int32_t s = rm_unitary_process_fidelity(2, &u.m[0][0], 4, &v.m[0][0], 4, &r, NULL);
  printf("%d %.17g\n", s, r);
  ```

  ```text
  0 0.99750208263901274
  ```

- **Method:** It squares the size of the trace overlap and divides by d squared.

### `average_gate_fidelity`

- **In plain words:** Gives the average score of a real gate over all input states. You need it when a paper or a machine report uses this score.

- **Call:** `int32_t rm_unitary_average_gate_fidelity(size_t d, const rm_unitary_complex *u, size_t u_len, const rm_unitary_complex *v, size_t v_len, double *out, rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_average_gate_fidelity_f32(size_t d, const rm_unitary_complex_f32 *u, size_t u_len, const rm_unitary_complex_f32 *v, size_t v_len, float *out, rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | side of each matrix (not the number of qubits) | 1 to 16 |
  | `u` | `const rm_unitary_complex *` | none | wanted (first) gate | not null; d*d entries, row-major; unitary within 2^-10 |
  | `u_len` | `size_t` | entries | length of `u` | must equal d*d |
  | `v` | `const rm_unitary_complex *` | none | real (second) gate | not null; d*d entries, row-major; unitary within 2^-10 |
  | `v_len` | `size_t` | entries | length of `v` | must equal d*d |
  | `out` | `double *` | see result | output storage | not null; writable, aligned |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: A number from 0 to 1. 1 means the gates are the same up to a global phase. In C, that is one number, no unit.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the input.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: average_gate_fidelity -->
  ```c
  rm_unitary_mat2 u, v;
  rm_unitary_rx(0.5, &u, NULL);
  rm_unitary_rx(0.4, &v, NULL);
  double r;
  int32_t s = rm_unitary_average_gate_fidelity(2, &u.m[0][0], 4, &v.m[0][0], 4, &r, NULL);
  printf("%d %.17g\n", s, r);
  ```

  ```text
  0 0.9983347217593419
  ```

- **Method:** It uses the formula (d times the process fidelity plus 1) divided by (d plus 1).

### `average_gate_infidelity`

- **In plain words:** Gives the size of the error of a real gate, as a number near 0 when the gate is good. You need it for small errors, where a fidelity near 1 loses digits.

- **Call:** `int32_t rm_unitary_average_gate_infidelity(size_t d, const rm_unitary_complex *u, size_t u_len, const rm_unitary_complex *v, size_t v_len, double *out, rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_average_gate_infidelity_f32(size_t d, const rm_unitary_complex_f32 *u, size_t u_len, const rm_unitary_complex_f32 *v, size_t v_len, float *out, rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | side of each matrix (not the number of qubits) | 1 to 16 |
  | `u` | `const rm_unitary_complex *` | none | wanted (first) gate | not null; d*d entries, row-major; unitary within 2^-10 |
  | `u_len` | `size_t` | entries | length of `u` | must equal d*d |
  | `v` | `const rm_unitary_complex *` | none | real (second) gate | not null; d*d entries, row-major; unitary within 2^-10 |
  | `v_len` | `size_t` | entries | length of `v` | must equal d*d |
  | `out` | `double *` | see result | output storage | not null; writable, aligned |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: A number from 0 to 1. 0 means the gates are the same up to a global phase. In C, that is one number, no unit.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the input.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: average_gate_infidelity -->
  ```c
  rm_unitary_mat2 u, v;
  rm_unitary_rx(0.5, &u, NULL);
  rm_unitary_rx(0.4, &v, NULL);
  double r;
  int32_t s = rm_unitary_average_gate_infidelity(2, &u.m[0][0], 4, &v.m[0][0], 4, &r, NULL);
  printf("%d %.17g\n", s, r);
  ```

  ```text
  0 0.0016652782406580793
  ```

- **Method:** It computes 1 minus the average gate fidelity in a way that keeps the digits when the error is small.

### `frobenius_distance`

- **In plain words:** Tells you how far apart two gates are, as a plain distance. A global phase counts as a difference. You need it when the phase matters.

- **Call:** `int32_t rm_unitary_frobenius_distance(size_t d, const rm_unitary_complex *u, size_t u_len, const rm_unitary_complex *v, size_t v_len, double *out, rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_frobenius_distance_f32(size_t d, const rm_unitary_complex_f32 *u, size_t u_len, const rm_unitary_complex_f32 *v, size_t v_len, float *out, rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | side of each matrix (not the number of qubits) | 1 to 16 |
  | `u` | `const rm_unitary_complex *` | none | wanted (first) gate | not null; d*d entries, row-major; unitary within 2^-10 |
  | `u_len` | `size_t` | entries | length of `u` | must equal d*d |
  | `v` | `const rm_unitary_complex *` | none | real (second) gate | not null; d*d entries, row-major; unitary within 2^-10 |
  | `v_len` | `size_t` | entries | length of `v` | must equal d*d |
  | `out` | `double *` | see result | output storage | not null; writable, aligned |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: A distance with no unit, 0 or more. It is 0 only when the matrices are equal. In C, that is one number, no unit.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the input.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: frobenius_distance -->
  ```c
  rm_unitary_mat2 u, v;
  rm_unitary_rx(0.5, &u, NULL);
  rm_unitary_rx(0.4, &v, NULL);
  double r;
  int32_t s = rm_unitary_frobenius_distance(2, &u.m[0][0], 4, &v.m[0][0], 4, &r, NULL);
  printf("%d %.17g\n", s, r);
  ```

  ```text
  0 0.070703312653191977
  ```

- **Method:** It takes the square root of the sum of the squared sizes of the entries of U minus V.

### `phase_invariant_distance`

- **In plain words:** Tells you how far apart two gates are, and it ignores the global phase. You need it when two gates that differ only by a global phase are the same for you.

- **Call:** `int32_t rm_unitary_phase_invariant_distance(size_t d, const rm_unitary_complex *u, size_t u_len, const rm_unitary_complex *v, size_t v_len, double *out, rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_phase_invariant_distance_f32(size_t d, const rm_unitary_complex_f32 *u, size_t u_len, const rm_unitary_complex_f32 *v, size_t v_len, float *out, rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `size_t` | none | side of each matrix (not the number of qubits) | 1 to 16 |
  | `u` | `const rm_unitary_complex *` | none | wanted (first) gate | not null; d*d entries, row-major; unitary within 2^-10 |
  | `u_len` | `size_t` | entries | length of `u` | must equal d*d |
  | `v` | `const rm_unitary_complex *` | none | real (second) gate | not null; d*d entries, row-major; unitary within 2^-10 |
  | `v_len` | `size_t` | entries | length of `v` | must equal d*d |
  | `out` | `double *` | see result | output storage | not null; writable, aligned |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: A distance with no unit, 0 or more. It is 0 when the gates are the same up to a global phase. In C, that is one number, no unit.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the input.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: phase_invariant_distance -->
  ```c
  rm_unitary_mat2 u, v;
  rm_unitary_rx(0.5, &u, NULL);
  rm_unitary_rx(0.4, &v, NULL);
  double r;
  int32_t s = rm_unitary_phase_invariant_distance(2, &u.m[0][0], 4, &v.m[0][0], 4, &r, NULL);
  printf("%d %.17g\n", s, r);
  ```

  ```text
  0 0.070703312653191977
  ```

- **Method:** It computes the square root of 2 times (d minus the size of the trace overlap) in a way that keeps the digits near 0.

### `zyz_angles`

- **In plain words:** Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. You need it when a machine can do only these turns.

- **Call:** `int32_t rm_unitary_zyz_angles(const rm_unitary_mat2 *u, rm_unitary_euler_angles *out, rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_zyz_angles_f32(const rm_unitary_mat2_f32 *u, rm_unitary_euler_angles_f32 *out, rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `const rm_unitary_mat2 *` | none | the gate | not null; 2 by 2; entries finite (not NaN or infinite); unitary within 2^-10 |
  | `out` | `rm_unitary_euler_angles *` | see result | output storage | not null; writable, aligned |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: Four angles in radians: `theta` from 0 to pi; `phi`, `lambda` and `phase` from -pi (not included) to pi. In C, that is fields `theta`, `phi`, `lambda`, `phase` in radians.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: an entry is NaN or infinite, or when the matrix is not unitary within 2^-10. Correct the input.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: zyz_angles -->
  ```c
  rm_unitary_mat2 u;
  rm_unitary_u3(0.5, 0.3, 0.2, &u, NULL);
  rm_unitary_euler_angles a;
  int32_t s = rm_unitary_zyz_angles(&u, &a, NULL);
  printf("%d %.17g %.17g %.17g %.17g\n", s, a.theta, a.phi, a.lambda, a.phase);
  ```

  ```text
  0 0.5 0.29999999999999988 0.19999999999999998 0.25
  ```

- **Method:** It removes the global phase with the determinant and reads the angles from the entries.

### `u3_angles`

- **In plain words:** Gives the three angles that you need for the `u3` gate to make the same gate. You need it when a machine takes gates as `u3`.

- **Call:** `int32_t rm_unitary_u3_angles(const rm_unitary_mat2 *u, rm_unitary_euler_angles *out, rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_u3_angles_f32(const rm_unitary_mat2_f32 *u, rm_unitary_euler_angles_f32 *out, rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `const rm_unitary_mat2 *` | none | the gate | not null; 2 by 2; entries finite (not NaN or infinite); unitary within 2^-10 |
  | `out` | `rm_unitary_euler_angles *` | see result | output storage | not null; writable, aligned |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: Four angles in radians. `theta`, `phi` and `lambda` go into `u3`. `phase` is the global phase that is left. In C, that is fields `theta`, `phi`, `lambda`, `phase` in radians.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: an entry is NaN or infinite, or when the matrix is not unitary within 2^-10. Correct the input.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: u3_angles -->
  ```c
  rm_unitary_mat2 u;
  rm_unitary_u3(0.5, 0.3, 0.2, &u, NULL);
  rm_unitary_euler_angles a;
  int32_t s = rm_unitary_u3_angles(&u, &a, NULL);
  printf("%d %.17g %.17g %.17g %.17g\n", s, a.theta, a.phi, a.lambda, a.phase);
  ```

  ```text
  0 0.5 0.29999999999999988 0.19999999999999998 5.5511151231257827e-17
  ```

- **Method:** It takes the Z-Y-Z angles and moves a part of the phase into the global phase.

### `zxz_angles`

- **In plain words:** Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. You need it when a machine can do only these turns.

- **Call:** `int32_t rm_unitary_zxz_angles(const rm_unitary_mat2 *u, rm_unitary_euler_angles *out, rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_zxz_angles_f32(const rm_unitary_mat2_f32 *u, rm_unitary_euler_angles_f32 *out, rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `const rm_unitary_mat2 *` | none | the gate | not null; 2 by 2; entries finite (not NaN or infinite); unitary within 2^-10 |
  | `out` | `rm_unitary_euler_angles *` | see result | output storage | not null; writable, aligned |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: Four angles in radians: `theta`, `phi`, `lambda` and `phase`. In C, that is fields `theta`, `phi`, `lambda`, `phase` in radians.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: an entry is NaN or infinite, or when the matrix is not unitary within 2^-10. Correct the input.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: zxz_angles -->
  ```c
  rm_unitary_mat2 u;
  rm_unitary_u3(0.5, 0.3, 0.2, &u, NULL);
  rm_unitary_euler_angles a;
  int32_t s = rm_unitary_zxz_angles(&u, &a, NULL);
  printf("%d %.17g %.17g %.17g %.17g\n", s, a.theta, a.phi, a.lambda, a.phase);
  ```

  ```text
  0 0.5 1.8707963267948966 -1.3707963267948966 0.25
  ```

- **Method:** It uses the Z-Y-Z split and moves the axis of the middle turn from Y to X.

### `weyl_chamber`

- **In plain words:** Moves four phases into the Weyl chamber and gives the three coordinates of the gate. You need it when you already have the phases and want the coordinates.

- **Call:** `int32_t rm_unitary_weyl_chamber(const double phases[4], rm_unitary_chamber_reduction *out, rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_weyl_chamber_f32(const float phases[4], rm_unitary_chamber_reduction_f32 *out, rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `phases` | `const double[4]` | radians | four phases, in any order | not null; finite (not NaN or infinite); half of the sum within 2^-10 of a multiple of pi |
  | `out` | `rm_unitary_chamber_reduction *` | see result | output storage | not null; writable, aligned |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: The three coordinates (largest first, each in radians), the steps of the move and some middle values. In C, that is `c[3]` coordinates in radians; `theta[4]` adjusted half phases; `raw[3]` coordinates before the move; `moves[10]` and `count`: the steps of the move.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: a phase is NaN or infinite, or when half of the sum is not within 2^-10 of a multiple of pi. Correct the input.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: weyl_chamber -->
  ```c
  const double phases[4] = {0.5, 0.1, -0.2, -0.4};
  rm_unitary_chamber_reduction r;
  int32_t s = rm_unitary_weyl_chamber(phases, &r, NULL);
  printf("%d %.17g %.17g %.17g %u\n", s, r.c[0], r.c[1], r.c[2], (unsigned)r.count);
  ```

  ```text
  0 0.14999999999999999 0.075000000000000011 -0.024999999999999994 1
  ```

- **Method:** It applies a short list of steps that fold the point into the chamber.

### `weyl_coordinates`

- **In plain words:** Tells where a two-qubit gate is in the Weyl chamber. You need it to know how much the gate entangles the qubits, or to see if two gates are the same up to one-qubit gates.

- **Call:** `int32_t rm_unitary_weyl_coordinates(const rm_unitary_mat4 *u, const double out[3], rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_weyl_coordinates_f32(const rm_unitary_mat4_f32 *u, const float out[3], rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `const rm_unitary_mat4 *` | none | the gate | not null; 4 by 4; entries finite (not NaN or infinite); unitary within 2^-10 |
  | `out` | `double[3]` | see result | output storage | not null; writable, aligned |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: Three numbers in radians, `c0`, `c1` and `c2`, with c0 at most pi/4, c0 at least c1, and c1 at least the size of c2. The identity gives 0, 0, 0. In C, that is `c0`, `c1`, `c2` in radians.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when a step does not converge. Correct the input.
  - `RM_UNITARY_NO_VALUE` (2): a step does not converge. Check that the matrix is a real gate.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: weyl_coordinates -->
  ```c
  rm_unitary_mat4 g;
  rm_unitary_canonical_gate(0.3, 0.2, 0.1, &g, NULL);
  double c[3] = {0.0, 0.0, 0.0};
  int32_t s = rm_unitary_weyl_coordinates(&g, c, NULL);
  printf("%d %.17g %.17g %.17g\n", s, c[0], c[1], c[2]);
  ```

  ```text
  0 0.30000000000000004 0.19999999999999996 0.10000000000000009
  ```

- **Method:** It removes the global phase, changes to the magic basis, finds the phases of the matrix and folds them into the chamber.

### `makhlin_invariants`

- **In plain words:** Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference. You need it to test if two two-qubit gates are of the same kind.

- **Call:** `int32_t rm_unitary_makhlin_invariants(const rm_unitary_mat4 *u, const double out[3], rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_makhlin_invariants_f32(const rm_unitary_mat4_f32 *u, const float out[3], rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `const rm_unitary_mat4 *` | none | the gate | not null; 4 by 4; entries finite (not NaN or infinite); unitary within 2^-10 |
  | `out` | `double[3]` | see result | output storage | not null; writable, aligned |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: Three numbers with no unit: the real part of G1, the imaginary part of G1 and G2. The identity gives 1, 0, 3. In C, that is re G1, im G1, G2; no unit.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: an entry is NaN or infinite, or when the matrix is not unitary within 2^-10. Correct the input.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: makhlin_invariants -->
  ```c
  rm_unitary_mat4 g;
  rm_unitary_canonical_gate(0.3, 0.2, 0.1, &g, NULL);
  double m[3] = {0.0, 0.0, 0.0};
  int32_t s = rm_unitary_makhlin_invariants(&g, m, NULL);
  printf("%d %.17g %.17g %.17g\n", s, m[0], m[1], m[2]);
  ```

  ```text
  0 0.55316345642572051 0.065091657086867372 1.980125457826724
  ```

- **Method:** It forms the matrix in the magic basis and takes two traces of its symmetric product.

### `makhlin_from_weyl`

- **In plain words:** Turns the three Weyl coordinates of a gate into its three Makhlin numbers. You need it when you have the coordinates and not the matrix.

- **Call:** `int32_t rm_unitary_makhlin_from_weyl(const double c[3], const double out[3], rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_makhlin_from_weyl_f32(const float c[3], const float out[3], rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | `const double[3]` | radians | the three Weyl coordinates | not null; finite (not NaN or infinite) |
  | `out` | `double[3]` | see result | output storage | not null; writable, aligned |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: Three numbers with no unit: the real part of G1, the imaginary part of G1 and G2. In C, that is re G1, im G1, G2; no unit.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: one of the three numbers is NaN or infinite. Correct the input.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: makhlin_from_weyl -->
  ```c
  const double c[3] = {0.3, 0.2, 0.1};
  double m[3] = {0.0, 0.0, 0.0};
  int32_t s = rm_unitary_makhlin_from_weyl(c, m, NULL);
  printf("%d %.17g %.17g %.17g\n", s, m[0], m[1], m[2]);
  ```

  ```text
  0 0.55316345642572051 0.065091657086867358 1.9801254578267242
  ```

- **Method:** It puts the coordinates in the closed formulas for G1 and G2.

### `kak_decompose`

- **In plain words:** Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. You need it to build a two-qubit gate from the simple parts that a machine can do.

- **Call:** `int32_t rm_unitary_kak_decompose(const rm_unitary_mat4 *u, rm_unitary_kak_decomposition *out, rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_kak_decompose_f32(const rm_unitary_mat4_f32 *u, rm_unitary_kak_decomposition_f32 *out, rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `const rm_unitary_mat4 *` | none | the gate | not null; 4 by 4; entries finite (not NaN or infinite); unitary within 2^-10 |
  | `out` | `rm_unitary_kak_decomposition *` | see result | output storage | not null; writable, aligned |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: A global phase in radians (from -pi, not included, to pi), four 2 by 2 matrices (`a0`, `a1`, `b0`, `b1`) and the three coordinates `c` of the core part. In C, that is `phase` in radians; `a0`, `a1`, `b0`, `b1` 2 by 2 matrices; `c[3]` in radians.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when a step does not converge. Correct the input.
  - `RM_UNITARY_NO_VALUE` (2): a step does not converge. Check that the matrix is a real gate.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: kak_decompose -->
  ```c
  rm_unitary_mat4 g;
  rm_unitary_canonical_gate(0.3, 0.2, 0.1, &g, NULL);
  rm_unitary_kak_decomposition k;
  int32_t s = rm_unitary_kak_decompose(&g, &k, NULL);
  printf("%d %.17g %.17g %.17g %.17g\n", s, k.phase, k.c[0], k.c[1], k.c[2]);
  ```

  ```text
  0 0 0.30000000000000004 0.19999999999999996 0.10000000000000009
  ```

- **Method:** It removes the global phase, finds the Weyl coordinates and then solves for the one-qubit gates on each side.

### `kron_factor`

- **In plain words:** Splits a two-qubit gate that does not entangle into its two one-qubit gates. You need it to find what each qubit does alone.

- **Call:** `int32_t rm_unitary_kron_factor(const rm_unitary_mat4 *u, rm_unitary_local_factors *out, rm_unitary_error_detail *detail);`
- **Single precision:** `int32_t rm_unitary_kron_factor_f32(const rm_unitary_mat4_f32 *u, rm_unitary_local_factors_f32 *out, rm_unitary_error_detail *detail);`. The meaning is the same. Each `double` becomes `float`, and each struct has the `_f32` suffix.
- **Inputs:** the last argument is always `rm_unitary_error_detail *detail`. It may be null.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `const rm_unitary_mat4 *` | none | the gate | not null; 4 by 4; entries finite (not NaN or infinite); unitary within 2^-10 |
  | `out` | `rm_unitary_local_factors *` | see result | output storage | not null; writable, aligned |
  | `detail` | `rm_unitary_error_detail *` | none | error detail | may be null |

- **Result:** the status is an `int32_t`, and 0 is success. On success the function writes: A global phase in radians and two 2 by 2 matrices, `a` for the first qubit and `b` for the second. The pair (-a, -b) is also correct. In C, that is `phase` in radians; `a` (first qubit) and `b` (second qubit), 2 by 2 matrices.
- **Errors:** the kind of a status is `status & 255`.
  - `RM_UNITARY_INVALID_INPUT` (1): the core rejects the input. Cause: an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when the gate is not a product of two one-qubit gates (for example the CNOT gate). Correct the input.
  - `RM_UNITARY_NULL_POINTER` (3): a required pointer is null. Pass a valid pointer for each argument except `detail`.
- **Example:** each example is the body of `main`, after `#include <stdio.h>` and `#include "ricemath_unitary.h"`. The first number printed is the status.

  <!-- example: kron_factor -->
  ```c
  rm_unitary_mat2 a, b;
  rm_unitary_mat4 k;
  rm_unitary_local_factors f;
  rm_unitary_rx(0.5, &a, NULL);
  rm_unitary_rz(0.3, &b, NULL);
  rm_unitary_kron(&a, &b, &k, NULL);
  int32_t s = rm_unitary_kron_factor(&k, &f, NULL);
  printf("%d %.17g %.17g\n", s, f.phase, f.a.m[0][0].re);
  ```

  ```text
  0 0 0.96891242171064507
  ```

- **Method:** It picks the largest block of the matrix, reads one factor from it and then finds the other factor.

---

## Errors

Each function returns an `int32_t` status. 0 (`RM_UNITARY_OK`) means success.

- Kind: `rm_unitary_error_kind(status)` gives `status & 255`.
- Position: when the error is about one argument, the status is `kind + 256 * (position + 1)`. The position is zero-based in the C signature.
- Name: `rm_unitary_error_kind_name(kind)` gives a static text such as `invalid_input`. Do not free it.
- Detail: pass a `rm_unitary_error_detail` as the last argument. Its `field` text names the argument. Its `reason` text gives the cause. Pass `NULL` when you do not need it. On success the whole struct is zero.

| Constant | Kind | Meaning | What to correct |
|---|---|---|---|
| `RM_UNITARY_OK` | 0 | success | nothing |
| `RM_UNITARY_INVALID_INPUT` | 1 | the core rejects the input | use finite numbers, unitary matrices and a valid `d` |
| `RM_UNITARY_NO_VALUE` | 2 | no decomposition, or no convergence | check that the matrix is a real gate |
| `RM_UNITARY_NULL_POINTER` | 3 | a required pointer is null | pass a valid pointer |
| `RM_UNITARY_PANIC` | 4 | an internal error was caught | report it on the issues page |
| `RM_UNITARY_UNKNOWN_ERROR` | 5 | an error kind that this header does not know | update the header |

When a function fails, its result outputs keep their old values. The library has no stored error and no last-error call.

## Number types

- `double` is 64-bit floating point. `float` is 32-bit floating point. The `_f32` names and structs use `float`.
- Angles, phases and coordinates are in radians. Other results have no unit.
- A complex number is `rm_unitary_complex`, with `re` and `im`.
- A matrix is `rm_unitary_mat2` or `rm_unitary_mat4`. Entries are row-major: `m[row][column]`. The two-qubit basis index is `2 q0 + q1`, with the first qubit most significant.
- A matrix of side `d` is a flat array of `d * d` complex numbers. The length `u_len` counts entries, not bytes. `RM_UNITARY_MAX_DIM` is 16.
- Pointers must be valid and aligned. The library does not check overlap of inputs and outputs. Distinct outputs must not overlap.
- You own all memory that you pass. The library does not keep or free it. The strings from `rm_unitary_error_kind_name` and `rm_unitary_version` are static: do not free them.
- Calls may run at the same time on many threads. Each call needs its own output and detail memory.

## Accuracy

Each C function gives the same bits as the Rust function of the same precision for the same inputs. The tests compare the C results with the Rust results bit by bit. The Rust results are compared with reference values that were computed with mpmath at 60 digits. The largest allowed error is 32 times `eps` times a scale of the result. The exceptions are `special_unitary` in `double` (64) and `average_gate_infidelity` (512 in `float`, 268435456 in `double`). The test rows include inputs that must give an error.

## Release notes

Newest first. This list shows only what a C user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-unitary/blob/main/CHANGELOG.md).

- Unreleased: the C library is in this repository. It has all 56 functions in `double` and `float`. It is not in a package registry.
- 0.1.1 (2026-12-08): the C library has the same version number as the Rust crate.
- 0.1.0 (2026-12-08): first release of the Rust crate. The C library gives the same results as the crate.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-unitary/issues).

## Technical notes

This part is for maintainers. It holds the build checks and the layout details of the binding.

### Build and link

Build from the repository root. The default `std` feature produces static and shared libraries:

```sh
cargo build --release -p ricemath-unitary-capi
```

For a microcontroller, with the Rust target installed, build the no_std static library:

```sh
cargo rustc --release -p ricemath-unitary-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

Its archive is `target/thumbv7em-none-eabihf/release/libricemath_unitary_capi.a`.
Link it into the firmware using the target's C toolchain and linker script.
The no_std library supplies a panic handler that loops; use one Rust static library per image.

On Linux, include `ricemath_unitary.h` in `prog.c` and link the host static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_unitary_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link and run with the shared library. The library records its short name (`libricemath_unitary_capi.so`, or `@rpath/libricemath_unitary_capi.dylib` on macOS), so a program finds it through the library search path or an rpath, not through the build folder.

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_unitary_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The header [capi/include/ricemath_unitary.h](../capi/include/ricemath_unitary.h)
is generated, not edited by hand:

```sh
python3 -I tools/gen_capi.py --check
```

The gate checks the header, compiles C checks and compares the example below.

### Names, arguments and layout

The f64 name is `rm_unitary_<function>`; the f32 name appends `_f32`.
Structs with floating-point fields also have an `_f32` variant, replacing `double` with `float`.
`rm_unitary_chamber_move` and `rm_unitary_error_detail` are shared by both precisions.
Angles, phases and coordinates are in radians; all other numerical results are dimensionless.

Inputs follow the Rust argument order. Matrices are passed by `const` pointer.
Matrix layout and the limit `RM_UNITARY_MAX_DIM` are in Number types above.
A Rust array `[T; N]` is a pointer to N contiguous scalar values. A dimension-dependent
operator uses `size_t d`, a pointer to `d * d` complex entries, and a `size_t` length.
Outputs follow the inputs. The optional `rm_unitary_error_detail *detail` is last.
All 56 functions return an `int32_t` status, including the gate constructors.
The header spells coordinate and invariant output arrays as `const double out[3]`
(or `const float out[3]`); supply writable arrays, since these are result storage.

| Struct (prefix `rm_unitary_`) | Fields and meaning |
|---|---|
| `complex` | `re`, `im`: real and imaginary parts |
| `mat2`, `mat4` | `m[2][2]`, `m[4][4]`: complex entries |
| `euler_angles` | `theta`: middle angle; `phi`: left angle; `lambda`: right angle; `phase`: global phase |
| `symmetric_eigen` | `phases[4]`: ascending eigenvalue phases; `o[4][4]`: real orthogonal eigenvectors in columns, row-major |
| `chamber_move` | `int32_t kind`, `a`, `b`: reduction operation and its operands (below) |
| `chamber_reduction` | `theta[4]`: adjusted half phases summing to zero; `raw[3]`: coordinates before reduction; `c[3]`: chamber coordinates; `moves[RM_UNITARY_MAX_MOVES]`: ordered operations; `uint32_t count`: used operations |
| `local_factors` | `phase`, `a`, `b`: `u = exp(i phase) kron(a, b)` |
| `kak_decomposition` | `phase`, `a0`, `a1`, `c[3]`, `b0`, `b1`: `u = exp(i phase) kron(a0, a1) Can(c) kron(b0, b1)` |
| `error_detail` | Status, presence bits, optional numbers and terminated text; layout below |

`RM_UNITARY_MAX_MOVES` is 10. Only the first `count` moves are used.
Move codes and operands are:

| Constant | Value | Meaning |
|---|---|---|
| `RM_UNITARY_MOVE_NONE` | 0 | Unused entry |
| `RM_UNITARY_MOVE_SHIFT` | 1 | Shift coordinate `a` by `b * pi/2` |
| `RM_UNITARY_MOVE_SWAP` | 2 | Swap coordinates `a`, `b` |
| `RM_UNITARY_MOVE_FLIP` | 3 | Flip the signs of coordinates `a`, `b` |

Coordinate indices are zero-based. Unused move entries are zero.

### Unitarity limit

Each real and imaginary component of `U^dagger U - I` must have magnitude at most `2^-10`
(the unitarity defect). Non-finite entries are rejected. Near-unitary inputs are polished
to their unitary polar factor where the Rust function requires it.
`unitarity_defect` itself measures the defect.

### Status and error details

Success is `RM_UNITARY_OK` (0). An error with a known C argument position is encoded as
`kind + 256 * (position + 1)`, where `position` is zero-based in the C signature.
An error without a position is the kind alone. Outputs precede `detail`, which is last;
a null `detail` never produces a null pointer error.

| Constant | Kind | Name and meaning |
|---|---|---|
| `RM_UNITARY_OK` | 0 | `ok`: success |
| `RM_UNITARY_INVALID_INPUT` | 1 | `invalid_input`: rejected by the Rust core |
| `RM_UNITARY_NO_VALUE` | 2 | `no_value`: no decomposition or no convergence |
| `RM_UNITARY_NULL_POINTER` | 3 | `null_pointer`: a required pointer is null |
| `RM_UNITARY_PANIC` | 4 | `panic`: caught internal panic, with `std` |
| `RM_UNITARY_UNKNOWN_ERROR` | 5 | `unknown_error`: unrecognized core error variant |

`rm_unitary_error_kind(code)` returns `code & 255`.
`rm_unitary_error_kind_name(code)` returns its static NUL-terminated name
(`unknown` for an unrecognized kind). `rm_unitary_version()` returns the core version
as a static NUL-terminated string. Do not free these strings. These three helpers
have no `detail` argument.

The caller-owned `rm_unitary_error_detail` has size 208 bytes, with these fields in order:

| Field | C type | Byte offset | Meaning |
|---|---|---|---|
| `code` | `int32_t` | 0 | Same encoded status as the return value |
| `set` | `uint32_t` | 4 | Bit mask of available numeric fields |
| `expected` | `uint64_t` | 8 | Expected count |
| `found` | `uint64_t` | 16 | Observed count |
| `index` | `uint64_t` | 24 | Index |
| `expected_value` | `double` | 32 | Expected real value |
| `found_value` | `double` | 40 | Observed real value |
| `field` | `char[32]` | 48 | Core argument name (or C name for a null pointer) |
| `reason` | `char[128]` | 80 | Explanation |

Numeric values are valid only when their corresponding bit is present in `set`:
`RM_UNITARY_DETAIL_EXPECTED` (1), `RM_UNITARY_DETAIL_FOUND` (2),
`RM_UNITARY_DETAIL_INDEX` (4), `RM_UNITARY_DETAIL_EXPECTED_VALUE` (8),
`RM_UNITARY_DETAIL_FOUND_VALUE` (16). Otherwise their fields are zero. The core errors
of this crate hold no number, so `set` is 0 today for every result.

`field` preserves the core argument name; the encoded status identifies the C argument
position, including any inserted lengths. `reason` carries the core text,
`the pointer is null`, or the caught-panic text `the library had an internal error`.
Text is NUL-terminated UTF-8, truncated at a character boundary to fit its array.
On success the entire detail struct is zero. It is filled once after panic catching,
also on errors. Pass `NULL` if details are not needed.

### Outputs, pointers, panics and threads

Required pointers are checked for null first, in C argument order, even for length zero.
Core checks then run in Rust argument order. A null `detail` is allowed and never a
null pointer error; otherwise it must be aligned and writable for one whole struct,
with no overlap with any other argument. The library does not check overlap.
All other non-null pointers must be aligned and valid for their declared input or output
extent. Inputs are copied before outputs. Distinct outputs must not overlap each other.
Result outputs are written only on success and remain unchanged on error;
the optional detail is written on both success and error.

With `std`, internal panics are caught and returned as kind 4; they do not unwind
across the C boundary. Invalid non-null pointers cannot be caught this way.
Without `std`, the supplied panic handler loops instead of returning a panic code.
There is no last-error accessor. Calls may run concurrently on any threads, each with
its own detail struct and writable outputs; read-only inputs can be shared.

### Example

Source: [capi/examples/example.c](../capi/examples/example.c) (C99, standard library only).
The gate compares its output with this block. The final line shows the invalid dimension `d = 17`.

<!-- expected output of capi/examples/example.c -->
```text
rx: 0.96891242171064473 0 0 -0.24740395925452294
weyl: 0.29999999999999993 0.20000000000000001 0.09999999999999995
kak: -2.5589592874528697e-20 0.29999999999999993 0.20000000000000001 0.09999999999999995
process fidelity: 0.88132906917870368
weyl f32: 0.299999982 0.200000003 0.0999999791
error: 257 1 1 invalid_input d must be in 1 ..= MAX_DIM
```

### Additional binding exports

Both precisions use the same pointer, output and detail rules above.
Boolean results use `int32_t` (0 or 1); four-value arrays need four writable scalars.
| Module | Function | Inputs | Output |
|---|---|---|---|
| euler_zxz | `xyx_angles` | `u: Mat2` | `EulerAngles` |
| euler_zxz | `xzx_angles` | `u: Mat2` | `EulerAngles` |
| euler_zxz | `yzy_angles` | `u: Mat2` | `EulerAngles` |
| euler_zyz | `zsx_angles` | `u: Mat2` | `Out4` |
| euler_zyz | `psx_angles` | `u: Mat2` | `Out4` |
| gates | `rxx` | `theta: T` | `Mat4` |
| gates | `ryy` | `theta: T` | `Mat4` |
| gates | `rzz` | `theta: T` | `Mat4` |
| gates | `cphase` | `phi: T` | `Mat4` |
| gates | `fsim` | `theta: T, phi: T` | `Mat4` |
| gates | `controlled` | `u: Mat2` | `Mat4` |
| invariants | `entangling_power_from_weyl` | `c: In3` | `T` |
| invariants | `entangling_power` | `u: Mat4` | `T` |
| invariants | `locally_equivalent` | `u: Mat4, v: Mat4, tol: T` | `Bool` |
| local | `operator_schmidt_from_weyl` | `c: In3` | `Out4` |
| local | `operator_entanglement_from_weyl` | `c: In3` | `T` |
| local | `operator_entanglement` | `u: Mat4` | `T` |

The appended exports include `diamond_distance_from_phases(phases, phases_len)`, `diamond_distance_one_qubit(u, v)`,
`canonical_overlap(c, e)`, `canonical_process_fidelity(c, e)`, `canonical_average_gate_infidelity(c, e)`,
`three_cnot_angles(c)`, `three_cnot_circuit(angles)`, `synthesize(u)`, `mirror_weyl_coordinates(u)`,
`mirror_from_weyl(c)`, `cnot_count_from_weyl(c, tol)`, `cnot_count(u, tol)` and `is_perfect_entangler(c)`.
Each has an `_f32` twin. Phases holds 1 to 16 real scalars with a `size_t` length.
Counts write `uint32_t`, the predicate writes `int32_t` (0 or 1), and overlap writes `rm_unitary_complex`.

Not in this language: batch_kernel, force_scalar_kernel, frobenius_distance_batch, kron_batch, trace_overlap_batch.
The batch functions are in the Rust library only.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
