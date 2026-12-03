# Pure Go package

`go/` ports every public Rust function to package `unitary`, using only the Go
standard library. It is independent of the C library and requires no cgo.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, scalar constraint, errors, fixture reader | done |
| 2 | Complex arithmetic | done |
| 3 | Matrix and result types, internal matrix helpers | done |
| 4 | Gates | done |
| 5 | Euler angles, invariants, local factors | done |
| 6 | Overlap, fidelity, distance, special unitary and magic basis | done |
| 7 | Symmetric eigen decomposition, KAK, Weyl functions; all 56 ports | done |
| 8 | Document, checked examples, README | done |
| 9 | cgo package | done |

## Use

Use Go 1.24 or newer. The module path is
`github.com/ricemath/ricemath-unitary-rust/go`; its package name is `unitary`.
The module is not published. Use a clone, with a local `replace` line in your
application's `go.mod` (adjust the relative path to your clone):

```go
module example.org/myapp

go 1.24

require github.com/ricemath/ricemath-unitary-rust/go v0.0.0

replace github.com/ricemath/ricemath-unitary-rust/go => ../ricemath-unitary-rust/go
```

Import it with an explicit package alias:

```go
import unitary "github.com/ricemath/ricemath-unitary-rust/go"
```

There are no third-party modules, no `go.sum`, and no Rust build or native library
needed to use the pure Go package. The input type selects precision:
`unitary.Rx(float32(0.5))` returns a `Mat2[float32]`, while
`unitary.Rx(float64(0.5))` returns a `Mat2[float64]` (each with an `error`).

## API

`Float` is the type set `~float32 | ~float64`, including defined types with these
underlying types. Rust's sealed `Float` trait accepts only `f32` and `f64`.
Functions preserve the input scalar type. The 56 function ports below return a
value and an `error`; `SpecialUnitary` returns a matrix, a phase, and an `error`.
On success the error is nil. Check it before using a result.

Angles, global phases, eigenvalue phases and Weyl coordinates are in radians.
Matrix entries, overlaps, fidelities, distances, invariants and entanglement
measures are dimensionless. Counts and indices are integers; equivalence and
CNOT tolerances are dimensionless.

Matrices use row-major arrays, accessed as `u[row][column]`. The two-qubit basis
index is `2*q0 + q1`, with the first qubit most significant. Slice functions take
`d int` and flat row-major `[]Complex[T]` slices with exactly `d*d` entries,
where `1 <= d <= MaxDim` (16). The unitarity rule bounds each real and imaginary
component of `U†U - I` by `2^-10`. Finite entries are checked first; functions
that need it polish accepted near-unitary inputs as specified by their Rust
counterparts. Euler extraction does not polish. `UnitarityDefect` measures the
defect of any finite matrix rather than requiring unitarity.

| Rust function | Go function |
|---|---|
| `weyl_chamber` | `WeylChamber` |
| `frobenius_distance` | `FrobeniusDistance` |
| `phase_invariant_distance` | `PhaseInvariantDistance` |
| `diamond_distance_from_phases` | `DiamondDistanceFromPhases` |
| `diamond_distance_one_qubit` | `DiamondDistanceOneQubit` |
| `zxz_angles` | `ZxzAngles` |
| `xyx_angles` | `XyxAngles` |
| `xzx_angles` | `XzxAngles` |
| `yzy_angles` | `YzyAngles` |
| `zyz_angles` | `ZyzAngles` |
| `u3_angles` | `U3Angles` |
| `zsx_angles` | `ZsxAngles` |
| `psx_angles` | `PsxAngles` |
| `canonical_overlap` | `CanonicalOverlap` |
| `canonical_process_fidelity` | `CanonicalProcessFidelity` |
| `canonical_average_gate_infidelity` | `CanonicalAverageGateInfidelity` |
| `process_fidelity` | `ProcessFidelity` |
| `average_gate_fidelity` | `AverageGateFidelity` |
| `average_gate_infidelity` | `AverageGateInfidelity` |
| `rx` | `Rx` |
| `ry` | `Ry` |
| `rz` | `Rz` |
| `u3` | `U3` |
| `canonical_gate` | `CanonicalGate` |
| `kron` | `Kron` |
| `rxx` | `Rxx` |
| `ryy` | `Ryy` |
| `rzz` | `Rzz` |
| `cphase` | `Cphase` |
| `fsim` | `Fsim` |
| `controlled` | `Controlled` |
| `makhlin_invariants` | `MakhlinInvariants` |
| `makhlin_from_weyl` | `MakhlinFromWeyl` |
| `entangling_power_from_weyl` | `EntanglingPowerFromWeyl` |
| `entangling_power` | `EntanglingPower` |
| `locally_equivalent` | `LocallyEquivalent` |
| `kak_decompose` | `KakDecompose` |
| `three_cnot_angles` | `ThreeCnotAngles` |
| `three_cnot_circuit` | `ThreeCnotCircuit` |
| `synthesize` | `Synthesize` |
| `kron_factor` | `KronFactor` |
| `operator_schmidt_from_weyl` | `OperatorSchmidtFromWeyl` |
| `operator_entanglement_from_weyl` | `OperatorEntanglementFromWeyl` |
| `operator_entanglement` | `OperatorEntanglement` |
| `unitarity_defect` | `UnitarityDefect` |
| `trace_overlap` | `TraceOverlap` |
| `special_unitary` | `SpecialUnitary` |
| `magic_basis` | `MagicBasis` |
| `from_magic_basis` | `FromMagicBasis` |
| `symmetric_unitary_eigen` | `SymmetricUnitaryEigen` |
| `weyl_coordinates` | `WeylCoordinates` |
| `mirror_weyl_coordinates` | `MirrorWeylCoordinates` |
| `mirror_from_weyl` | `MirrorFromWeyl` |
| `cnot_count_from_weyl` | `CnotCountFromWeyl` |
| `cnot_count` | `CnotCount` |
| `is_perfect_entangler` | `IsPerfectEntangler` |

| Rust type or constant | Go name and layout |
|---|---|
| `Float` | `Float`: scalar constraint above |
| `Complex<T>` | `Complex[T]`: `Re`, `Im` |
| `Mat2<T>`, `Mat4<T>` | `Mat2[T]`, `Mat4[T]`: complex arrays of rows |
| `RealMat4<T>` | `RealMat4[T]`: real array of rows |
| `EulerAngles<T>` | `EulerAngles[T]`: `Theta`, `Phi`, `Lambda`, `Phase` |
| `LocalFactors<T>` | `LocalFactors[T]`: `Phase`, `A`, `B`; `u = exp(i*Phase) kron(A,B)` |
| `KakDecomposition<T>` | `KakDecomposition[T]`: `Phase`, `A0`, `A1`, `C`, `B0`, `B1` |
| `SymmetricEigen<T>` | `SymmetricEigen[T]`: ascending `Phases`, eigenvector columns `O` |
| `ChamberMove` | `ChamberMove`: `Kind`, `Axis`, `I`, `J`, `K`; `ChamberMoveKind` tags it |
| `ChamberMove::None` | `ChamberMoveNone`; `NewChamberMoveNone()` |
| `ChamberMove::Shift` | `ChamberMoveShift`; `NewChamberMoveShift(axis, k)` subtracts `k*pi/2` |
| `ChamberMove::Swap` | `ChamberMoveSwap`; `NewChamberMoveSwap(i, j)` exchanges axes |
| `ChamberMove::Flip` | `ChamberMoveFlip`; `NewChamberMoveFlip(i, j)` negates two axes |
| `ChamberReduction<T>` | `ChamberReduction[T]`: `Theta`, `Raw`, `C`, `Moves`, `Count`; use `Moves[:Count]` |
| `MAX_DIM`, `MAX_MOVES` | `MaxDim` (16), `MaxMoves` (10) |
| Crate version | `Version` (`0.1.0`) |
| `Error` | Go `error` interface with the two concrete types below |
| `Error::InvalidInput { name, reason }` | `*InvalidInputError`: `Name`, `Reason`; sentinel `ErrInvalidInput` |
| `Error::NoValue { reason }` | `*NoValueError`: `Reason`; sentinel `ErrNoValue` |

`KakDecomposition` rebuilds
`u = exp(i*Phase) kron(A0,A1) CanonicalGate(C[0],C[1],C[2]) kron(B0,B1)`.
Its local factors have determinant 1 and its coordinates satisfy
`pi/4 >= C[0] >= C[1] >= abs(C[2])`.
`EulerAngles.Theta` is in `[0,pi]`; `Phi`, `Lambda` and `Phase` are in `(-pi,pi]`.
The function comments specify each Euler product and pole convention.
`SymmetricEigen` represents `m = O diag(exp(i*Phases)) O^T`.

The Rust `Complex` methods map to `Conj`, `NormSqr`, `Abs`, `Arg`, `MulI`, `Scale`
and `IsFinite`; its arithmetic operators map to `Add`, `Sub`, `Mul` and `Neg`.
Its constructors `new`, `real`, `zero`, `one` and `cis` map to `NewComplex`,
`ComplexReal`, `ComplexZero`, `ComplexOne` and `ComplexCis`. These helpers do not
validate inputs or return errors. Complex arguments and norms use the units
stated in their method comments.

## Errors

Use `errors.Is(err, unitary.ErrInvalidInput)` or
`errors.Is(err, unitary.ErrNoValue)` to classify errors, including wrapped errors.
Use `errors.As` with a `*unitary.InvalidInputError` or `*unitary.NoValueError`
target to read the details. Both concrete types implement `Is` for their sentinel.
Do not classify by comparing error strings.

`InvalidInputError` identifies the first invalid argument in Rust argument order:
nonfinite inputs, a wrong slice length or dimension, or a matrix that violates a
required unitarity or symmetry condition. `NoValueError` covers valid inputs with
no result, such as a non-product gate passed to `KronFactor`, or failure to converge.
Their `Error()` text matches Rust `Display`:

- `invalid input {name}: {reason}`
- `no value: {reason}`

The sentinels themselves have texts `invalid input` and `no value`.
For example, `Rx(math.NaN())` gives `invalid input theta: must be finite`.
No error state is retained between calls. The example below uses both `errors.Is`
and `errors.As`.

## Results and bits

The Go functions take the steps of the Rust code, but Go's `math` transcendental
functions are not the `libm` algorithms used by Rust. Go computes the `float32`
transcendental functions in `float64` and rounds the result to `float32`.
Go results can therefore differ from Rust results in the last bits: they are not
bit-identical to Rust. The Go tests hold every result within the tolerance of each
fixture row, with the same bounds as the Rust tests.

Products that feed a sum are written `T(x*y) + z`, with an explicit conversion to
the result type before the addition, so no architecture fuses them into an FMA.
The analogous conversion also separates products from subtraction.

## Tests

Run from the repository root unless a command starts with `cd go`.
The Go tests replay `tests/fixtures/values.tsv` and `values_f32.tsv`, including
errors and the route O and X bounds, and check route P identities and rebuilds.
They also replay the generated extension tables in `tests/data/`, in both
precisions: `gates2`, `euler_other`, `euler_sx`, `ent_power`,
`operator_schmidt`, `diamond`, `canonical_fidelity`, `weyl_mirror`, `weyl_class`
and `synthesis` (each with `.tsv` and `_f32.tsv`). Fixtures are generated by the
repository oracle tools; tests do not regenerate or edit them.

The Go steps of `tools/gate.sh` run the following checks when their tools are
installed. `golangci-lint` uses `go/.golangci.yml` through its working directory.

```sh
(cd go && go build ./... && go vet ./...)
gofumpt -l go
goimports -l go
(cd go && staticcheck ./...)
(cd go && golangci-lint run ./...)
(cd go && CGO_ENABLED=1 go test -race -count=1 ./...)
(cd go && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
```

The formatter commands must print nothing. The gate checks that no `require`
line or `go.sum` exists in the library. With no C compiler it runs tests without
the race detector using `CGO_ENABLED=0`. Cross builds use the standard library
only and disable cgo:

```sh
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
```

The last target checks big-endian builds. These are compilation checks, not
execution on each target. To check the examples and document alone:

```sh
(cd go && go test -race -run 'Example|Docs' -v ./...)
```

Run `tools/gate.sh` for the full project gate; success ends with `GATE GREEN`.

## Example

Source: [go/example_test.go](../go/example_test.go). The five examples use the
first successful fixture row for their function; the error example uses the
first error row (`rx`, NaN, `InvalidInput:theta`). They print numbers with ten
significant digits. `go test` checks all five output comments.

The following bodies are the marked portions of `ExampleWeylChamber` and
`Example_errors`. Use them inside a function with the `unitary` import above;
the second also needs `errors`, `fmt` and `math`, and the first needs `fmt`.
`TestDocsGoHoldsTheExample` compares these blocks and their combined output with
the example source. `TestDocsGoNamesEveryFunction` checks all 56 function names
against the existing Rust-to-Go port map.

```go
reduction, err := unitary.WeylChamber([4]float64{0, 0, 0, 0})
if err != nil {
	panic(err)
}
fmt.Printf("weyl: %.10g %.10g %.10g\n", reduction.C[0], reduction.C[1], reduction.C[2])
```

```go
_, err := unitary.Rx(math.NaN())
fmt.Printf("invalid input: %t\n", errors.Is(err, unitary.ErrInvalidInput))
var detail *unitary.InvalidInputError
if errors.As(err, &detail) {
	fmt.Printf("argument: %s; reason: %s\n", detail.Name, detail.Reason)
	fmt.Printf("error: %s\n", detail)
}
```

<!-- expected output of go/example_test.go -->
```text
weyl: 0 0 0
invalid input: true
argument: theta; reason: must be finite
error: invalid input theta: must be finite
```

## cgo package

Import `github.com/ricemath/ricemath-unitary-rust/go/cgo` as `unitarycgo`.
Build the static library from the repository root before building or testing Go:

```sh
cargo build --release -p ricemath-unitary-capi
(cd go && go test -race ./cgo/)
```

This optional package calls Rust through the C library and gives the Rust results
for the same inputs and precision. It wraps all 26 mathematical functions in the
current C header, using the pure Go package's argument and result types.
Unsuffixed functions take `float64`; append `F32` for `float32`.
Functions without a C entry point remain in `unitary`; the cgo package comment
lists them. Errors support the same `errors.Is` and `errors.As` checks as `unitary`.
Each call owns its error record, so concurrent calls do not share error state.

A C compiler and cgo are required to call these functions. With `CGO_ENABLED=0`,
only the package documentation builds; the pure Go functions remain available.
The supplied static-library link flags target Unix hosts (`dl`, `pthread`, `m`).

One run on Intel(R) Xeon(R) CPU E5-2699 v4 @ 2.20GHz:

```sh
(cd go && GOMAXPROCS=2 go test -run '^$' -bench . -benchtime 1x ./cgo/)
```

| Benchmark | ns/op |
|---|---:|
| SymmetricUnitaryEigenGo | 36708 |
| SymmetricUnitaryEigenCgo | 59451 |
| WeylChamberGo | 11256 |
| WeylChamberCgo | 26108 |

These single-iteration measurements include cold-call costs and are illustrative,
not stable throughput estimates. Both pairs use the first successful row of their
function in `tests/fixtures/values.tsv`, with setup outside the timed loop.
Choose `unitary` by default for portability and a Go-only toolchain. Choose
`unitarycgo` when the exact Rust results matter and the C toolchain and archive are
available. The scalar-buffer conversion and C boundary add overhead.
