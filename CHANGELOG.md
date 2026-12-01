# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1 from the first commit).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Complex`, `Error` with the input checks and
  the unitarity rule, the types `Mat2`, `Mat4`, `RealMat4`, `EulerAngles`, `LocalFactors`,
  `KakDecomposition`, `SymmetricEigen`, `ChamberMove`, `ChamberReduction` and the constants `MAX_DIM`,
  `MAX_MOVES`.
- `gates` (`rx`, `ry`, `rz`, `u3`, `canonical_gate`, `kron`); `special` (`special_unitary`,
  `magic_basis`, `from_magic_basis`); `symunitary` (`symmetric_unitary_eigen`, a joint Jacobi method);
  `chamber` (`weyl_chamber`); `overlap` (`unitarity_defect`, `trace_overlap`). Unit tests and the replay
  of every fixture row (f64 and f32).
- Stub modules and specs for the other 13 functions; fixtures for all 26 functions with an mpmath
  oracle, an independent mpmath route and numpy and scipy values; fixture, spec and lint checks in the
  gate.
