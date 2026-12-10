// Package unitary provides unitary gate math for float32 and float64.
// It is a port of the Rust crate ricemath-unitary.
//
// The package calculates rotation gates, two-qubit gates, Euler angles,
// Makhlin invariants, local equivalence, the KAK decomposition, Weyl chamber
// coordinates, CNOT counts, entangling power, gate fidelities and distances.
// Angles are in radians. Matrices use row-major order. The first qubit is
// the most significant.
//
// # Pure Go
//
// The package uses the Go standard library only. It needs no cgo, no C
// library and no other module.
//
// # Types
//
// [Float] is the type set ~float32 | ~float64. The input type selects the
// precision: [Rx] with a float32 argument returns a [Mat2] of float32, and
// [Rx] with a float64 argument returns a [Mat2] of float64. [Complex] holds
// the fields Re and Im. [Mat2] and [Mat4] are arrays of complex rows.
//
// # Errors
//
// Each function returns a value and an error. The error is nil on success.
// Check the error before you use the result. An invalid argument gives an
// [*InvalidInputError]. A valid input with no result gives a [*NoValueError].
// Use errors.Is with [ErrInvalidInput] or [ErrNoValue] to classify an error.
// Use errors.As to read the details. Do not compare error strings.
//
// # Accuracy
//
// Results agree with the Rust crate within the tolerance of each fixture
// row. They are not always bit-identical, because Go math functions are not
// the libm algorithms of Rust.
//
// # Examples
//
// See [ExampleWeylChamber] and [Example_errors] in example_test.go, and the
// file docs/go.md of the repository.
package unitary
