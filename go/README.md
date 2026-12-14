# unitary, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/unitary.svg)](https://pkg.go.dev/ricemath.com/unitary)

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

The Go package is `ricemath.com/unitary`. It is written in pure Go. It works with `float32` and with `float64`.

## Install

The Go module is not released yet. The command `go get` does not work yet. Build the package from a checkout of the repository.

- **Go version:** Go 1.24 or newer.
- **Platforms:** each platform that Go supports. The package uses only the Go standard library. It needs no cgo, no C compiler and no other module.
- **Steps:**

```sh
git clone https://github.com/ricemath/ricemath-unitary
cd ricemath-unitary/go
go test ./...
```

- **Use it in a program:** make a new folder inside the `go` folder of the checkout, for example `go/myprogram`. Put a file `main.go` in it and run `go run ./myprogram` from the `go` folder.
- **Import line:** `import unitary "ricemath.com/unitary"`
- **Version:** the constant `unitary.Version` holds the version of the library (`0.1.1`). It is the version of the Rust crate.

## Quick start

This program gets a result. It finds where the identity gate is in the Weyl chamber (a small region of space that holds one point for each two-qubit gate).

```go
package main

import (
	"fmt"

	unitary "ricemath.com/unitary"
)

func main() {
	reduction, err := unitary.WeylChamber([4]float64{0, 0, 0, 0})
	if err != nil {
		panic(err)
	}
	fmt.Printf("weyl: %.10g %.10g %.10g\n", reduction.C[0], reduction.C[1], reduction.C[2])
}
```

Output:

```text
weyl: 0 0 0
```

This program shows an error. The angle is NaN (not a number), so `Rx` gives an error.

```go
package main

import (
	"errors"
	"fmt"
	"math"

	unitary "ricemath.com/unitary"
)

func main() {
	_, err := unitary.Rx(math.NaN())
	fmt.Printf("invalid input: %t\n", errors.Is(err, unitary.ErrInvalidInput))
	var detail *unitary.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("argument: %s; reason: %s\n", detail.Name, detail.Reason)
		fmt.Printf("error: %s\n", detail)
	}
}
```

Output:

```text
invalid input: true
argument: theta; reason: must be finite
error: invalid input theta: must be finite
```

## Functions

Each function returns its result and an `error`. Check the error before you use the result. Angles are in radians. A matrix is stored row-major, and the first qubit is the most significant. Each function takes the type `T` (`float32` or `float64`) from its arguments. See [Number types](#number-types).

These functions have a section of their own. Click a name to go to its section.

- [`Rx`](#rx): Builds the gate that turns one qubit about the X axis by an angle that you give.
- [`Ry`](#ry): Builds the gate that turns one qubit about the Y axis by an angle that you give.
- [`Rz`](#rz): Builds the gate that turns one qubit about the Z axis by an angle that you give.
- [`U3`](#u3): Builds any one-qubit gate from three angles.
- [`CanonicalGate`](#canonicalgate): Builds the core part of a two-qubit gate from three numbers.
- [`Kron`](#kron): Puts two one-qubit gates side by side and gives one two-qubit gate.
- [`SpecialUnitary`](#specialunitary): Removes the global phase of a two-qubit gate, so that its determinant is 1.
- [`MagicBasis`](#magicbasis): Writes a two-qubit gate in the magic basis.
- [`FromMagicBasis`](#frommagicbasis): Takes a gate that is written in the magic basis and gives it back in the usual basis.
- [`SymmetricUnitaryEigen`](#symmetricunitaryeigen): Finds the hidden phases of a symmetric two-qubit matrix.
- [`UnitarityDefect`](#unitaritydefect): Tells you how far a matrix is from a valid gate.
- [`TraceOverlap`](#traceoverlap): Gives one complex number that tells how much two gates agree.
- [`ProcessFidelity`](#processfidelity): Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1.
- [`AverageGateFidelity`](#averagegatefidelity): Gives the average score of a real gate over all input states.
- [`AverageGateInfidelity`](#averagegateinfidelity): Gives the size of the error of a real gate, as a number near 0 when the gate is good.
- [`FrobeniusDistance`](#frobeniusdistance): Tells you how far apart two gates are, as a plain distance.
- [`PhaseInvariantDistance`](#phaseinvariantdistance): Tells you how far apart two gates are, and it ignores the global phase.
- [`ZyzAngles`](#zyzangles): Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z.
- [`U3Angles`](#u3angles): Gives the three angles that you need for the `u3` gate to make the same gate.
- [`ZxzAngles`](#zxzangles): Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z.
- [`WeylChamber`](#weylchamber): Moves four phases into the Weyl chamber and gives the three coordinates of the gate.
- [`WeylCoordinates`](#weylcoordinates): Tells where a two-qubit gate is in the Weyl chamber.
- [`MakhlinInvariants`](#makhlininvariants): Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference.
- [`MakhlinFromWeyl`](#makhlinfromweyl): Turns the three Weyl coordinates of a gate into its three Makhlin numbers.
- [`KakDecompose`](#kakdecompose): Splits any two-qubit gate into four one-qubit gates, one core part and a global phase.
- [`KronFactor`](#kronfactor): Splits a two-qubit gate that does not entangle into its two one-qubit gates.

### `Rx`

- **In plain words:** Builds the gate that turns one qubit about the X axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `func Rx[T Float](theta T) (Mat2[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `theta` | `T` | radians | The turn angle. | Finite. |

- **Result:** `Mat2[T]`, no unit. A 2 by 2 unitary matrix, row-major.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: `theta` is NaN or infinite. Correct the argument that `errors.As` shows in the field `Name`.
- **Example:**

```go
u, err := unitary.Rx(math.Pi / 2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f\n", u[0][0].Re, u[0][1].Im)
```

Output:

```text
0.707107 -0.707107
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It forms cos(theta/2) and sin(theta/2) and puts them in the matrix of the X turn.

### `Ry`

- **In plain words:** Builds the gate that turns one qubit about the Y axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `func Ry[T Float](theta T) (Mat2[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `theta` | `T` | radians | The turn angle. | Finite. |

- **Result:** `Mat2[T]`, no unit. A 2 by 2 unitary matrix with real entries.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: `theta` is NaN or infinite. Correct the argument that `errors.As` shows in the field `Name`.
- **Example:**

```go
u, err := unitary.Ry(math.Pi / 2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f\n", u[0][0].Re, u[1][0].Re)
```

Output:

```text
0.707107 0.707107
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It forms cos(theta/2) and sin(theta/2) and puts them in the matrix of the Y turn.

### `Rz`

- **In plain words:** Builds the gate that turns one qubit about the Z axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `func Rz[T Float](theta T) (Mat2[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `theta` | `T` | radians | The turn angle. | Finite. |

- **Result:** `Mat2[T]`, no unit. A 2 by 2 unitary matrix. Only the diagonal has values.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: `theta` is NaN or infinite. Correct the argument that `errors.As` shows in the field `Name`.
- **Example:**

```go
u, err := unitary.Rz(math.Pi / 2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f\n", u[0][0].Im, u[1][1].Im)
```

Output:

```text
-0.707107 0.707107
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It forms cos(theta/2) and sin(theta/2) and puts them on the diagonal as a phase pair.

### `U3`

- **In plain words:** Builds any one-qubit gate from three angles. You need it when a machine takes gates in the form of three angles.

- **Call:** `func U3[T Float](theta, phi, lambda T) (Mat2[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `theta` | `T` | radians | How far the gate turns. | Finite. |
| `phi` | `T` | radians | The angle of the first phase. | Finite. |
| `lambda` | `T` | radians | The angle of the second phase. | Finite. |

- **Result:** `Mat2[T]`, no unit. A 2 by 2 unitary matrix.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: one of the three angles is NaN or infinite. Correct the argument that `errors.As` shows in the field `Name`.
- **Example:**

```go
u, err := unitary.U3(math.Pi/2, 0, math.Pi)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f\n", u[0][0].Re, u[1][1].Re)
```

Output:

```text
0.707107 -0.707107
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It writes the standard three-angle matrix with cos(theta/2), sin(theta/2) and the two phases.

### `CanonicalGate`

- **In plain words:** Builds the core part of a two-qubit gate from three numbers. You need it to make a test gate, or to put back the core part after a KAK decomposition.

- **Call:** `func CanonicalGate[T Float](a, b, c T) (Mat4[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | radians | The strength of the XX interaction. | Finite. |
| `b` | `T` | radians | The strength of the YY interaction. | Finite. |
| `c` | `T` | radians | The strength of the ZZ interaction. | Finite. |

- **Result:** `Mat4[T]`, no unit. A 4 by 4 unitary matrix.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: one of the three numbers is NaN or infinite. Correct the argument that `errors.As` shows in the field `Name`.
- **Example:**

```go
u, err := unitary.CanonicalGate(0.3, 0.2, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f\n", u[0][0].Re, u[0][0].Im)
```

Output:

```text
0.990033 0.099335
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It writes the matrix of exp(i (a XX + b YY + c ZZ)) in closed form.

### `Kron`

- **In plain words:** Puts two one-qubit gates side by side and gives one two-qubit gate. You need it when two gates act at the same time on two different qubits.

- **Call:** `func Kron[T Float](a, b Mat2[T]) (Mat4[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Mat2[T]` | none | The gate for the first qubit. | Finite entries. |
| `b` | `Mat2[T]` | none | The gate for the second qubit. | Finite entries. |

- **Result:** `Mat4[T]`, no unit. The Kronecker product of `a` and `b`. The function does not check that `a` and `b` are unitary.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: an entry of `a` or `b` is NaN or infinite. The function does not check that the matrices are unitary. Correct the argument that `errors.As` shows in the field `Name`.
- **Example:**

```go
x, _ := unitary.Rx(0.5)
z, _ := unitary.Rz(0.25)
k, err := unitary.Kron(x, z)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f\n", k[0][2].Im, k[1][3].Re)
```

Output:

```text
-0.245474 0.030845
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It multiplies each entry of `a` by the whole matrix `b`.

### `SpecialUnitary`

- **In plain words:** Removes the global phase of a two-qubit gate, so that its determinant is 1. You need it before work that needs this form. It also cleans a gate that has small rounding errors.

- **Call:** `func SpecialUnitary[T Float](u Mat4[T]) (Mat4[T], T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Mat4[T]` | none | The gate to clean. | Finite entries. Unitary within 2^-10. |

- **Result:** Three values: a `Mat4[T]` with determinant 1, the removed phase as `T` in radians (between -pi/4 and pi/4), and the `error`.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: an entry is NaN or infinite, when the matrix is not unitary within 2^-10. Correct the argument that `errors.As` shows in the field `Name`.
  - `*NoValueError` (test with `errors.Is(err, unitary.ErrNoValue)`). Cause: the clean-up does not converge. The input is valid but has no result. Check the input matrix.
- **Example:**

```go
u, _ := unitary.CanonicalGate(0.3, 0.2, 0.1)
s, phase, err := unitary.SpecialUnitary(u)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f\n", s[0][0].Re, phase)
```

Output:

```text
0.990033 0.000000
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It cleans the matrix with a repeated step and then divides by the fourth root of its determinant.

### `MagicBasis`

- **In plain words:** Writes a two-qubit gate in the magic basis. You need it when you study how much a gate entangles the qubits.

- **Call:** `func MagicBasis[T Float](u Mat4[T]) (Mat4[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Mat4[T]` | none | The gate to write in the magic basis. | Finite entries. |

- **Result:** `Mat4[T]`, no unit. The same gate in the magic basis.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: an entry of `u` is NaN or infinite. Correct the argument that `errors.As` shows in the field `Name`.
- **Example:**

```go
u, _ := unitary.CanonicalGate(0.3, 0.2, 0.1)
m, err := unitary.MagicBasis(u)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f\n", m[0][0].Re, m[0][0].Im)
```

Output:

```text
0.980067 0.198669
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It multiplies by the fixed change-of-basis matrix on the left and its inverse on the right.

### `FromMagicBasis`

- **In plain words:** Takes a gate that is written in the magic basis and gives it back in the usual basis. You need it to undo `magic_basis`.

- **Call:** `func FromMagicBasis[T Float](y Mat4[T]) (Mat4[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | `Mat4[T]` | none | A gate in the magic basis. | Finite entries. |

- **Result:** `Mat4[T]`, no unit. The gate in the usual basis.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: an entry of `y` is NaN or infinite. Correct the argument that `errors.As` shows in the field `Name`.
- **Example:**

```go
u, _ := unitary.CanonicalGate(0.3, 0.2, 0.1)
y, _ := unitary.MagicBasis(u)
back, err := unitary.FromMagicBasis(y)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f\n", back[0][0].Re, back[0][0].Im)
```

Output:

```text
0.990033 0.099335
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It multiplies by the inverse of the change-of-basis matrix on the left and the matrix itself on the right.

### `SymmetricUnitaryEigen`

- **In plain words:** Finds the hidden phases of a symmetric two-qubit matrix. You need it as a step to find the Weyl chamber point of a gate.

- **Call:** `func SymmetricUnitaryEigen[T Float](m Mat4[T]) (SymmetricEigen[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `Mat4[T]` | none | A symmetric unitary matrix. | Finite entries. Unitary within 2^-10. Each pair of mirror entries differs by at most 2^-10. |

- **Result:** `SymmetricEigen[T]`. Fields: `Phases` (`[4]T`, radians, from small to large, between -pi and pi) and `O` (`RealMat4[T]`, a real 4 by 4 matrix whose columns are the matching directions).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: an entry is NaN or infinite, when the matrix is not unitary within 2^-10, or when it is not symmetric within 2^-10. Correct the argument that `errors.As` shows in the field `Name`.
  - `*NoValueError` (test with `errors.Is(err, unitary.ErrNoValue)`). Cause: the Jacobi sweeps do not converge. The input is valid but has no result. Check the input matrix.
- **Example:**

```go
u, _ := unitary.CanonicalGate(0.3, 0.2, 0.1)
y, _ := unitary.MagicBasis(u)
e, err := unitary.SymmetricUnitaryEigen(y)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f\n", e.Phases[0], e.Phases[3])
```

Output:

```text
-0.600000 0.400000
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It runs a joint Jacobi method on the real part and the imaginary part at the same time.

### `UnitarityDefect`

- **In plain words:** Tells you how far a matrix is from a valid gate. You need it to see if a matrix is good enough before you use it.

- **Call:** `func UnitarityDefect[T Float](d int, u []Complex[T]) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | The side of the matrices (not the number of qubits). | 1 to 16 |
| `u` | `[]Complex[T]` | none | The matrix to test, d times d entries, row-major. | Length d*d. Finite entries. |

- **Result:** `T`, no unit. 0 means the matrix is exactly unitary. The other functions accept a matrix when the number is at most 2^-10.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: `d` is 0 or more than 16, when the length of `u` is not d times d, or when an entry is NaN or infinite. Correct the argument that `errors.As` shows in the field `Name`.
- **Example:**

```go
u := []unitary.Complex[float64]{{Re: 0.9641003012657166, Im: 0.26553842425346375}}
defect, err := unitary.UnitarityDefect(1, u)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", defect)
```

Output:

```text
4.56557e-08
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It finds the largest real or imaginary part of the matrix (U-dagger times U) minus the identity.

### `TraceOverlap`

- **In plain words:** Gives one complex number that tells how much two gates agree. You need it as a base for the other scores.

- **Call:** `func TraceOverlap[T Float](d int, u, v []Complex[T]) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | The side of the matrices (not the number of qubits). | 1 to 16 |
| `u` | `[]Complex[T]` | none | The first gate, d times d entries, row-major. | Length d*d. Finite entries. Unitary within 2^-10. |
| `v` | `[]Complex[T]` | none | The second gate, d times d entries, row-major. | Length d*d. Finite entries. Unitary within 2^-10. |

- **Result:** `Complex[T]` (fields `Re` and `Im`), no unit. Its size is between 0 and d. The size is d when the gates are the same up to a global phase.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the argument that `errors.As` shows in the field `Name`.
- **Example:**

```go
a, _ := unitary.Rx(0.30)
b, _ := unitary.Rx(0.31)
u := []unitary.Complex[float64]{a[0][0], a[0][1], a[1][0], a[1][1]}
v := []unitary.Complex[float64]{b[0][0], b[0][1], b[1][0], b[1][1]}
t, err := unitary.TraceOverlap(2, u, v)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f\n", t.Re, t.Im)
```

Output:

```text
1.999975 0.000000
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It sums the diagonal of (U-dagger times V).

### `ProcessFidelity`

- **In plain words:** Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1. You need it to rate a gate that a machine did.

- **Call:** `func ProcessFidelity[T Float](d int, u, v []Complex[T]) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | The side of the matrices (not the number of qubits). | 1 to 16 |
| `u` | `[]Complex[T]` | none | The wanted gate, d times d entries, row-major. | Length d*d. Finite entries. Unitary within 2^-10. |
| `v` | `[]Complex[T]` | none | The real gate, d times d entries, row-major. | Length d*d. Finite entries. Unitary within 2^-10. |

- **Result:** `T`, no unit, from 0 to 1. 1 means the gates are the same up to a global phase.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the argument that `errors.As` shows in the field `Name`.
- **Example:**

```go
a, _ := unitary.Rx(0.30)
b, _ := unitary.Rx(0.31)
u := []unitary.Complex[float64]{a[0][0], a[0][1], a[1][0], a[1][1]}
v := []unitary.Complex[float64]{b[0][0], b[0][1], b[1][0], b[1][1]}
f, err := unitary.ProcessFidelity(2, u, v)
if err != nil {
	panic(err)
}
fmt.Printf("%.8f\n", f)
```

Output:

```text
0.99997500
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It squares the size of the trace overlap and divides by d squared.

### `AverageGateFidelity`

- **In plain words:** Gives the average score of a real gate over all input states. You need it when a paper or a machine report uses this score.

- **Call:** `func AverageGateFidelity[T Float](d int, u, v []Complex[T]) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | The side of the matrices (not the number of qubits). | 1 to 16 |
| `u` | `[]Complex[T]` | none | The wanted gate, d times d entries, row-major. | Length d*d. Finite entries. Unitary within 2^-10. |
| `v` | `[]Complex[T]` | none | The real gate, d times d entries, row-major. | Length d*d. Finite entries. Unitary within 2^-10. |

- **Result:** `T`, no unit, from 0 to 1. 1 means the gates are the same up to a global phase.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the argument that `errors.As` shows in the field `Name`.
- **Example:**

```go
a, _ := unitary.Rx(0.30)
b, _ := unitary.Rx(0.31)
u := []unitary.Complex[float64]{a[0][0], a[0][1], a[1][0], a[1][1]}
v := []unitary.Complex[float64]{b[0][0], b[0][1], b[1][0], b[1][1]}
f, err := unitary.AverageGateFidelity(2, u, v)
if err != nil {
	panic(err)
}
fmt.Printf("%.8f\n", f)
```

Output:

```text
0.99998333
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It uses the formula (d times the process fidelity plus 1) divided by (d plus 1).

### `AverageGateInfidelity`

- **In plain words:** Gives the size of the error of a real gate, as a number near 0 when the gate is good. You need it for small errors, where a fidelity near 1 loses digits.

- **Call:** `func AverageGateInfidelity[T Float](d int, u, v []Complex[T]) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | The side of the matrices (not the number of qubits). | 1 to 16 |
| `u` | `[]Complex[T]` | none | The wanted gate, d times d entries, row-major. | Length d*d. Finite entries. Unitary within 2^-10. |
| `v` | `[]Complex[T]` | none | The real gate, d times d entries, row-major. | Length d*d. Finite entries. Unitary within 2^-10. |

- **Result:** `T`, no unit, from 0 to 1. 0 means the gates are the same up to a global phase.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the argument that `errors.As` shows in the field `Name`.
- **Example:**

```go
a, _ := unitary.Rx(0.30)
b, _ := unitary.Rx(0.31)
u := []unitary.Complex[float64]{a[0][0], a[0][1], a[1][0], a[1][1]}
v := []unitary.Complex[float64]{b[0][0], b[0][1], b[1][0], b[1][1]}
f, err := unitary.AverageGateInfidelity(2, u, v)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", f)
```

Output:

```text
1.66665e-05
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It computes 1 minus the average gate fidelity in a way that keeps the digits when the error is small.

### `FrobeniusDistance`

- **In plain words:** Tells you how far apart two gates are, as a plain distance. A global phase counts as a difference. You need it when the phase matters.

- **Call:** `func FrobeniusDistance[T Float](d int, u, v []Complex[T]) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | The side of the matrices (not the number of qubits). | 1 to 16 |
| `u` | `[]Complex[T]` | none | The first gate, d times d entries, row-major. | Length d*d. Finite entries. Unitary within 2^-10. |
| `v` | `[]Complex[T]` | none | The second gate, d times d entries, row-major. | Length d*d. Finite entries. Unitary within 2^-10. |

- **Result:** `T`, no unit, 0 or more. It is 0 only when the matrices are equal.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the argument that `errors.As` shows in the field `Name`.
- **Example:**

```go
a, _ := unitary.Rx(0.30)
b, _ := unitary.Rx(0.31)
u := []unitary.Complex[float64]{a[0][0], a[0][1], a[1][0], a[1][1]}
v := []unitary.Complex[float64]{b[0][0], b[0][1], b[1][0], b[1][1]}
x, err := unitary.FrobeniusDistance(2, u, v)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", x)
```

Output:

```text
0.007071
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It takes the square root of the sum of the squared sizes of the entries of U minus V.

### `PhaseInvariantDistance`

- **In plain words:** Tells you how far apart two gates are, and it ignores the global phase. You need it when two gates that differ only by a global phase are the same for you.

- **Call:** `func PhaseInvariantDistance[T Float](d int, u, v []Complex[T]) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `int` | none | The side of the matrices (not the number of qubits). | 1 to 16 |
| `u` | `[]Complex[T]` | none | The first gate, d times d entries, row-major. | Length d*d. Finite entries. Unitary within 2^-10. |
| `v` | `[]Complex[T]` | none | The second gate, d times d entries, row-major. | Length d*d. Finite entries. Unitary within 2^-10. |

- **Result:** `T`, no unit, 0 or more. It is 0 when the gates are the same up to a global phase.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: `d` is outside 1 to 16, when a list has the wrong length, when an entry is NaN or infinite, or when a matrix is not unitary within 2^-10. Correct the argument that `errors.As` shows in the field `Name`.
- **Example:**

```go
a, _ := unitary.Rx(0.30)
b, _ := unitary.Rx(0.31)
u := []unitary.Complex[float64]{a[0][0], a[0][1], a[1][0], a[1][1]}
v := []unitary.Complex[float64]{b[0][0], b[0][1], b[1][0], b[1][1]}
x, err := unitary.PhaseInvariantDistance(2, u, v)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", x)
```

Output:

```text
0.007071
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It computes the square root of 2 times (d minus the size of the trace overlap) in a way that keeps the digits near 0.

### `ZyzAngles`

- **In plain words:** Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. You need it when a machine can do only these turns.

- **Call:** `func ZyzAngles[T Float](u Mat2[T]) (EulerAngles[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Mat2[T]` | none | The gate to split. | Finite entries. Unitary within 2^-10. |

- **Result:** `EulerAngles[T]`. Fields, all radians: `Theta` from 0 to pi; `Phi`, `Lambda` and `Phase` from -pi (not included) to pi.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: an entry is NaN or infinite, or when the matrix is not unitary within 2^-10. Correct the argument that `errors.As` shows in the field `Name`.
- **Example:**

```go
u, _ := unitary.U3(0.7, 0.4, 0.2)
a, err := unitary.ZyzAngles(u)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f %.6f %.6f\n", a.Theta, a.Phi, a.Lambda, a.Phase)
```

Output:

```text
0.700000 0.400000 0.200000 0.300000
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It removes the global phase with the determinant and reads the angles from the entries.

### `U3Angles`

- **In plain words:** Gives the three angles that you need for the `u3` gate to make the same gate. You need it when a machine takes gates as `u3`.

- **Call:** `func U3Angles[T Float](u Mat2[T]) (EulerAngles[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Mat2[T]` | none | The gate to split. | Finite entries. Unitary within 2^-10. |

- **Result:** `EulerAngles[T]`. Fields, all radians: `Theta`, `Phi` and `Lambda` go into `U3`. `Phase` is the global phase that is left.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: an entry is NaN or infinite, or when the matrix is not unitary within 2^-10. Correct the argument that `errors.As` shows in the field `Name`.
- **Example:**

```go
u, _ := unitary.U3(0.7, 0.4, 0.2)
a, err := unitary.U3Angles(u)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f %.6f %.6f\n", a.Theta, a.Phi, a.Lambda, a.Phase)
```

Output:

```text
0.700000 0.400000 0.200000 0.000000
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It takes the Z-Y-Z angles and moves a part of the phase into the global phase.

### `ZxzAngles`

- **In plain words:** Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. You need it when a machine can do only these turns.

- **Call:** `func ZxzAngles[T Float](u Mat2[T]) (EulerAngles[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Mat2[T]` | none | The gate to split. | Finite entries. Unitary within 2^-10. |

- **Result:** `EulerAngles[T]`. Fields, all radians: `Theta`, `Phi`, `Lambda` and `Phase`.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: an entry is NaN or infinite, or when the matrix is not unitary within 2^-10. Correct the argument that `errors.As` shows in the field `Name`.
- **Example:**

```go
u, _ := unitary.U3(0.7, 0.4, 0.2)
a, err := unitary.ZxzAngles(u)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f %.6f %.6f\n", a.Theta, a.Phi, a.Lambda, a.Phase)
```

Output:

```text
0.700000 1.970796 -1.370796 0.300000
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It uses the Z-Y-Z split and moves the axis of the middle turn from Y to X.

### `WeylChamber`

- **In plain words:** Moves four phases into the Weyl chamber and gives the three coordinates of the gate. You need it when you already have the phases and want the coordinates.

- **Call:** `func WeylChamber[T Float](phases [4]T) (ChamberReduction[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phases` | `[4]T` | radians | Four phases, in any order. | Finite. Half of their sum is within 2^-10 of a multiple of pi. |

- **Result:** `ChamberReduction[T]`. Fields: `C` (`[3]T`, radians, the three coordinates, largest first), `Theta` (`[4]T`) and `Raw` (`[3]T`) (middle values), and `Moves` with `Count` (the steps of the move: use `Moves[:Count]`).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: a phase is NaN or infinite, or when half of the sum is not within 2^-10 of a multiple of pi. Correct the argument that `errors.As` shows in the field `Name`.
- **Example:**

```go
r, err := unitary.WeylChamber([4]float64{0, 0, 0, 0})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f %.6f\n", r.C[0], r.C[1], r.C[2])
```

Output:

```text
0.000000 0.000000 0.000000
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It applies a short list of steps that fold the point into the chamber.

### `WeylCoordinates`

- **In plain words:** Tells where a two-qubit gate is in the Weyl chamber. You need it to know how much the gate entangles the qubits, or to see if two gates are the same up to one-qubit gates.

- **Call:** `func WeylCoordinates[T Float](u Mat4[T]) ([3]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Mat4[T]` | none | The gate to place in the chamber. | Finite entries. Unitary within 2^-10. |

- **Result:** `[3]T`, radians: `c0`, `c1`, `c2` with c0 at most pi/4, c0 at least c1, and c1 at least the size of c2. The identity gives 0, 0, 0.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: an entry is NaN or infinite, when the matrix is not unitary within 2^-10. Correct the argument that `errors.As` shows in the field `Name`.
  - `*NoValueError` (test with `errors.Is(err, unitary.ErrNoValue)`). Cause: a step does not converge. The input is valid but has no result. Check the input matrix.
- **Example:**

```go
u, _ := unitary.CanonicalGate(0.3, 0.2, 0.1)
c, err := unitary.WeylCoordinates(u)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f %.6f\n", c[0], c[1], c[2])
```

Output:

```text
0.300000 0.200000 0.100000
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It removes the global phase, changes to the magic basis, finds the phases of the matrix and folds them into the chamber.

### `MakhlinInvariants`

- **In plain words:** Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference. You need it to test if two two-qubit gates are of the same kind.

- **Call:** `func MakhlinInvariants[T Float](u Mat4[T]) ([3]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Mat4[T]` | none | The gate to test. | Finite entries. Unitary within 2^-10. |

- **Result:** `[3]T`, no unit: the real part of G1, the imaginary part of G1 and G2. The identity gives 1, 0, 3.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: an entry is NaN or infinite, or when the matrix is not unitary within 2^-10. Correct the argument that `errors.As` shows in the field `Name`.
- **Example:**

```go
u, _ := unitary.CanonicalGate(0.3, 0.2, 0.1)
g, err := unitary.MakhlinInvariants(u)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f %.6f\n", g[0], g[1], g[2])
```

Output:

```text
0.553163 0.065092 1.980125
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It forms the matrix in the magic basis and takes two traces of its symmetric product.

### `MakhlinFromWeyl`

- **In plain words:** Turns the three Weyl coordinates of a gate into its three Makhlin numbers. You need it when you have the coordinates and not the matrix.

- **Call:** `func MakhlinFromWeyl[T Float](c [3]T) ([3]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `[3]T` | radians | The three Weyl coordinates. | Finite. |

- **Result:** `[3]T`, no unit: the real part of G1, the imaginary part of G1 and G2.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: one of the three numbers is NaN or infinite. Correct the argument that `errors.As` shows in the field `Name`.
- **Example:**

```go
g, err := unitary.MakhlinFromWeyl([3]float64{0.3, 0.2, 0.1})
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f %.6f\n", g[0], g[1], g[2])
```

Output:

```text
0.553163 0.065092 1.980125
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It puts the coordinates in the closed formulas for G1 and G2.

### `KakDecompose`

- **In plain words:** Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. You need it to build a two-qubit gate from the simple parts that a machine can do.

- **Call:** `func KakDecompose[T Float](u Mat4[T]) (KakDecomposition[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Mat4[T]` | none | The gate to split. | Finite entries. Unitary within 2^-10. |

- **Result:** `KakDecomposition[T]`. Fields: `Phase` (`T`, radians, from -pi, not included, to pi), `A0`, `A1`, `B0`, `B1` (`Mat2[T]`, the four one-qubit gates) and `C` (`[3]T`, radians, the coordinates of the core part).
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: an entry is NaN or infinite, when the matrix is not unitary within 2^-10. Correct the argument that `errors.As` shows in the field `Name`.
  - `*NoValueError` (test with `errors.Is(err, unitary.ErrNoValue)`). Cause: a step does not converge. The input is valid but has no result. Check the input matrix.
- **Example:**

```go
u, _ := unitary.CanonicalGate(0.3, 0.2, 0.1)
k, err := unitary.KakDecompose(u)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f %.6f %.6f\n", k.Phase, k.C[0], k.C[1], k.C[2])
```

Output:

```text
0.000000 0.300000 0.200000 0.100000
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It removes the global phase, finds the Weyl coordinates and then solves for the one-qubit gates on each side.

### `KronFactor`

- **In plain words:** Splits a two-qubit gate that does not entangle into its two one-qubit gates. You need it to find what each qubit does alone.

- **Call:** `func KronFactor[T Float](u Mat4[T]) (LocalFactors[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Mat4[T]` | none | A product of two one-qubit gates. | Finite entries. Unitary within 2^-10. |

- **Result:** `LocalFactors[T]`. Fields: `Phase` (`T`, radians), `A` (`Mat2[T]`, for the first qubit) and `B` (`Mat2[T]`, for the second qubit). The pair (-A, -B) is also correct.
- **Errors:**
  - `*InvalidInputError` (test with `errors.Is(err, unitary.ErrInvalidInput)`). Cause: an entry is NaN or infinite, when the matrix is not unitary within 2^-10. Correct the argument that `errors.As` shows in the field `Name`.
  - `*NoValueError` (test with `errors.Is(err, unitary.ErrNoValue)`). Cause: the gate is not a product of two one-qubit gates (for example the CNOT gate). The input is valid but has no result. Check the input matrix.
- **Example:**

```go
x, _ := unitary.Rx(0.4)
y, _ := unitary.Ry(0.9)
u, _ := unitary.Kron(x, y)
f, err := unitary.KronFactor(u)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f %.6f\n", f.Phase, f.A[0][0].Re)
```

Output:

```text
0.000000 0.980067
```

- **Single precision:** pass `float32` values. The result then has the `float32` form of each type above, and the same limits apply.
- **Method:** It picks the largest block of the matrix, reads one factor from it and then finds the other factor.

### Other functions

These functions have no section above. Each one that returns an `error` gives the same two kinds of error as the functions above. The table gives the call and the use.

| Name | Call | Use |
|---|---|---|
| `NewComplex` | `func NewComplex[T Float](re, im T) Complex[T]` | Makes a complex number from a real and an imaginary part (no error) |
| `ComplexReal` | `func ComplexReal[T Float](re T) Complex[T]` | Makes a complex number with a zero imaginary part (no error) |
| `ComplexZero` | `func ComplexZero[T Float]() Complex[T]` | The complex number 0 (no error) |
| `ComplexOne` | `func ComplexOne[T Float]() Complex[T]` | The complex number 1 (no error) |
| `ComplexCis` | `func ComplexCis[T Float](t T) Complex[T]` | The complex number cos(t) + i sin(t) (no error) |
| `DiamondDistanceFromPhases` | `func DiamondDistanceFromPhases[T Float](phases []T) (T, error)` | Distances |
| `DiamondDistanceOneQubit` | `func DiamondDistanceOneQubit[T Float](u, v Mat2[T]) (T, error)` | Distances |
| `XyxAngles` | `func XyxAngles[T Float](u Mat2[T]) (EulerAngles[T], error)` | Euler angles of a one-qubit gate |
| `XzxAngles` | `func XzxAngles[T Float](u Mat2[T]) (EulerAngles[T], error)` | Euler angles of a one-qubit gate |
| `YzyAngles` | `func YzyAngles[T Float](u Mat2[T]) (EulerAngles[T], error)` | Euler angles of a one-qubit gate |
| `ZsxAngles` | `func ZsxAngles[T Float](u Mat2[T]) ([4]T, error)` | Euler angles of a one-qubit gate |
| `PsxAngles` | `func PsxAngles[T Float](u Mat2[T]) ([4]T, error)` | Euler angles of a one-qubit gate |
| `CanonicalOverlap` | `func CanonicalOverlap[T Float](c, e [3]T) (Complex[T], error)` | Canonical gate overlap and fidelity |
| `CanonicalProcessFidelity` | `func CanonicalProcessFidelity[T Float](c, e [3]T) (T, error)` | Canonical gate overlap and fidelity |
| `CanonicalAverageGateInfidelity` | `func CanonicalAverageGateInfidelity[T Float](c, e [3]T) (T, error)` | Canonical gate overlap and fidelity |
| `Rxx` | `func Rxx[T Float](theta T) (Mat4[T], error)` | Two-qubit gates |
| `Ryy` | `func Ryy[T Float](theta T) (Mat4[T], error)` | Two-qubit gates |
| `Rzz` | `func Rzz[T Float](theta T) (Mat4[T], error)` | Two-qubit gates |
| `Cphase` | `func Cphase[T Float](phi T) (Mat4[T], error)` | Two-qubit gates |
| `Fsim` | `func Fsim[T Float](theta, phi T) (Mat4[T], error)` | Two-qubit gates |
| `Controlled` | `func Controlled[T Float](u Mat2[T]) (Mat4[T], error)` | Two-qubit gates |
| `EntanglingPowerFromWeyl` | `func EntanglingPowerFromWeyl[T Float](c [3]T) (T, error)` | Entangling power |
| `EntanglingPower` | `func EntanglingPower[T Float](u Mat4[T]) (T, error)` | Entangling power |
| `LocallyEquivalent` | `func LocallyEquivalent[T Float](u, v Mat4[T], tol T) (bool, error)` | Local invariants and local equivalence |
| `ThreeCnotAngles` | `func ThreeCnotAngles[T Float](c [3]T) ([3]T, error)` | KAK decomposition and synthesis |
| `ThreeCnotCircuit` | `func ThreeCnotCircuit[T Float](angles [3]T) (Mat4[T], error)` | KAK decomposition and synthesis |
| `Synthesize` | `func Synthesize[T Float](u Mat4[T]) (Mat4[T], error)` | KAK decomposition and synthesis |
| `OperatorSchmidtFromWeyl` | `func OperatorSchmidtFromWeyl[T Float](c [3]T) ([4]T, error)` | Operator entanglement |
| `OperatorEntanglementFromWeyl` | `func OperatorEntanglementFromWeyl[T Float](c [3]T) (T, error)` | Operator entanglement |
| `OperatorEntanglement` | `func OperatorEntanglement[T Float](u Mat4[T]) (T, error)` | Operator entanglement |
| `MirrorWeylCoordinates` | `func MirrorWeylCoordinates[T Float](u Mat4[T]) ([3]T, error)` | Weyl chamber functions |
| `MirrorFromWeyl` | `func MirrorFromWeyl[T Float](c [3]T) ([3]T, error)` | Weyl chamber functions |
| `CnotCountFromWeyl` | `func CnotCountFromWeyl[T Float](c [3]T, tol T) (uint32, error)` | CNOT count and perfect entanglers |
| `CnotCount` | `func CnotCount[T Float](u Mat4[T], tol T) (uint32, error)` | CNOT count and perfect entanglers |
| `IsPerfectEntangler` | `func IsPerfectEntangler[T Float](c [3]T) (bool, error)` | CNOT count and perfect entanglers |

## Errors

Each function returns an `error`. The error is nil on success. There are two kinds of error.

- **`*unitary.InvalidInputError`:** an argument is not valid. The field `Name` holds the name of the first bad argument. The field `Reason` says why. Correct that argument. Test with `errors.Is(err, unitary.ErrInvalidInput)`.
- **`*unitary.NoValueError`:** the inputs are valid, but no result exists, or a step did not converge. The field `Reason` says why. Test with `errors.Is(err, unitary.ErrNoValue)`.

Use `errors.As` with a `*unitary.InvalidInputError` or a `*unitary.NoValueError` to read the fields. Do not compare error strings. The second program in [Quick start](#quick-start) shows both tests.

## Number types

- **`Float`:** the type set `~float32 | ~float64`. The type of the arguments selects the precision. `unitary.Rx(float32(0.5))` gives a `Mat2[float32]`. `unitary.Rx(float64(0.5))` gives a `Mat2[float64]`.
- **`Complex[T]`:** a complex number with the fields `Re` (real part) and `Im` (imaginary part).
- **`Mat2[T]`:** a 2 by 2 matrix of `Complex[T]`, row-major. It is a one-qubit gate.
- **`Mat4[T]`:** a 4 by 4 matrix of `Complex[T]`, row-major. It is a two-qubit gate. The row index is 2 times the first qubit plus the second qubit.
- **`RealMat4[T]`:** a 4 by 4 matrix of real numbers, row-major.
- **`[]Complex[T]`:** a list that holds a d by d matrix, row-major. The functions that take `d` use it. `d` is from 1 to 16.
- **Result types with fields:** `EulerAngles[T]`, `LocalFactors[T]`, `KakDecomposition[T]`, `SymmetricEigen[T]` and `ChamberReduction[T]`. Each function section lists the fields.

## Accuracy

The Go functions take the same steps as the Rust code. The reference values come from mpmath (a library for numbers with many digits) at 60 digits, and a second calculation checks them. The tests cover the 26 functions in `float32` and in `float64`, with 369 test rows for each type. In 70 of these rows the function must give an error. For 137 rows, numpy and scipy give a second value.

The largest bound for each function is 32 `eps * scale`. Here `eps` is the smallest step of the number type. The exceptions are `SpecialUnitary` in `float64` (64) and `AverageGateInfidelity` (512 in `float32`, 268435456 in `float64`). The Go tests hold every result within the bound of its test row.

Go `math` functions are not the `libm` functions that Rust uses. So a Go result can differ from the Rust result in the last bits. The Go package does not give the same bits as the Rust crate.

## Release notes

The notes are from the [full CHANGELOG.md](https://github.com/ricemath/ricemath-unitary/blob/main/CHANGELOG.md). They show only what a user of Go can see. The newest note is first.

- **Unreleased:** no change after the last release. The Go module is not released yet.
- **0.1.1 (2026-12-08, Rust crate):** the crate and the other language packages use the same version number. The Go module has the version 0.1.1.
- **0.1.0 (2026-12-08, Rust crate):** the first release. It has the 26 functions of this page. All of them work with `float32` and `float64`. The Go package has the same 26 functions.

The notes for the Go module are in [go/CHANGELOG.md](https://github.com/ricemath/ricemath-unitary/blob/main/go/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-unitary/issues).

## Technical notes

- The package is a port of the Rust crate. Its other functions (56 in all) are listed in [docs/go.md](https://github.com/ricemath/ricemath-unitary/blob/main/docs/go.md).
- Each release is a git tag of the form `go/vX.Y.Z`, for example `go/v0.1.1`. A v0 version makes no stability promise.
- The install steps for a clone, for an offline build and for `GOPROXY=direct` are in [go/INSTALL.md](https://github.com/ricemath/ricemath-unitary/blob/main/go/INSTALL.md).
- The package documentation is on https://pkg.go.dev/ricemath.com/unitary after the first release.
- This page is checked by `tools/check_pages.py`. The Go tests in `go/docs_test.go` run each example of this page and compare its output with the block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
