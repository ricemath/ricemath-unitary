package unitary

// Version is the library version, matching the Rust crate.
const Version = "0.1.1"

// Float is a supported real scalar, including user-defined scalar types.
type Float interface{ ~float32 | ~float64 }
