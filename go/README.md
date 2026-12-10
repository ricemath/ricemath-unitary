# unitary

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/unitary.svg)](https://pkg.go.dev/ricemath.com/unitary)

This package calculates unitary gate math for `float32` and `float64`: gates, Euler angles, Makhlin invariants, the KAK decomposition, Weyl chamber coordinates, CNOT counts, fidelities and distances. It is a port of the Rust crate in the repository https://github.com/ricemath/ricemath-unitary.

## Install

```sh
go get ricemath.com/unitary@latest
```

Use the Go version in the `go` line of [go.mod](go.mod). The package is pure Go. It needs no cgo and no other module.

## Example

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

## Functions

| Name | Use |
|---|---|
| `Rx`, `Ry`, `Rz`, `U3` | One-qubit rotation gates |
| `CanonicalGate`, `Kron`, `Rxx`, `Ryy`, `Rzz`, `Cphase`, `Fsim`, `Controlled` | Two-qubit gates |
| `ZxzAngles`, `XyxAngles`, `XzxAngles`, `YzyAngles`, `ZyzAngles`, `U3Angles`, `ZsxAngles`, `PsxAngles` | Euler angles of a one-qubit gate |
| `MakhlinInvariants`, `MakhlinFromWeyl`, `LocallyEquivalent` | Local invariants and local equivalence |
| `KakDecompose`, `KronFactor`, `ThreeCnotAngles`, `ThreeCnotCircuit`, `Synthesize` | KAK decomposition and synthesis |
| `WeylChamber`, `WeylCoordinates`, `MirrorWeylCoordinates`, `MirrorFromWeyl` | Weyl chamber functions |
| `CnotCountFromWeyl`, `CnotCount`, `IsPerfectEntangler` | CNOT count and perfect entanglers |
| `EntanglingPowerFromWeyl`, `EntanglingPower` | Entangling power |
| `OperatorSchmidtFromWeyl`, `OperatorEntanglementFromWeyl`, `OperatorEntanglement` | Operator entanglement |
| `CanonicalOverlap`, `CanonicalProcessFidelity`, `CanonicalAverageGateInfidelity` | Canonical gate overlap and fidelity |
| `ProcessFidelity`, `AverageGateFidelity`, `AverageGateInfidelity`, `TraceOverlap` | Fidelity of two gates |
| `FrobeniusDistance`, `PhaseInvariantDistance`, `DiamondDistanceFromPhases`, `DiamondDistanceOneQubit` | Distances |
| `UnitarityDefect`, `SpecialUnitary`, `MagicBasis`, `FromMagicBasis`, `SymmetricUnitaryEigen` | Matrix helpers |
| `Float`, `Complex`, `Mat2`, `Mat4`, `RealMat4` | Scalar type set and matrix types |
| `Version` | The library version |

## Errors

Each function returns a value and an `error`. The error is nil on success. Check it before you use the result.

Use `errors.Is(err, unitary.ErrInvalidInput)` or `errors.Is(err, unitary.ErrNoValue)` to classify an error. Use `errors.As` with a `*unitary.InvalidInputError` or a `*unitary.NoValueError` to read the details. Do not compare error strings.

## Accuracy

The Go functions take the steps of the Rust code. Go `math` functions are not the `libm` algorithms of Rust. Go results can differ from Rust results in the last bits. The Go tests hold every result within the tolerance of each fixture row.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`, for example `go/v0.1.1`. The version is the version of the Rust crate. A v0 version makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/unitary
- https://github.com/ricemath/ricemath-unitary/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
