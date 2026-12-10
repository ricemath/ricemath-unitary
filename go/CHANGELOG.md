# Changelog

All notable changes to this module are in this file.
The form follows https://keepachangelog.com/en/1.1.0/.

Each release is the git tag `go/v<version>`.

## [0.1.1]

### Added

- First Go release.
- Pure Go port of the functions of the Rust crate: gates, Euler angles, Makhlin invariants, local equivalence, KAK decomposition, Weyl chamber functions, CNOT counts, entangling power, operator entanglement, fidelities, distances and matrix helpers (see docs/go.md in the repository).
- The scalar type set `Float`, the types `Complex`, `Mat2` and `Mat4`, and the error types `InvalidInputError` and `NoValueError`.
