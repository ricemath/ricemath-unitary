// Package unitary provides unitary gate math for float32 and float64, porting
// this repository's Rust crate ricemath-unitary. Angles are in radians; matrices
// use row-major order, with the first qubit most significant.
package unitary

// Version is the library version, matching the Rust crate.
const Version = "0.1.0"

// Float is a supported real scalar, including user-defined scalar types.
type Float interface{ ~float32 | ~float64 }
