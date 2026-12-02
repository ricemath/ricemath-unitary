# Changelog

## Unreleased

- C library `capi/` (static and shared library, no_std static library, generated header `capi/include/ricemath_unitary.h`, every function in f64 and f32, not published).
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` (`@ricemath/unitary`, private, not published); every fixture row replays under Node with the bits of the native build.
- Python package `python/ricemath_unitary` (ctypes over the C library, standard library only, not published); every fixture row replays with the bits of the Rust core.

## 0.1.0

Prepared for the first release; not yet published (`docs/release-checklist-0.1.md`).

### Functions by module

- `gates`: `rx`, `ry`, `rz`, `u3`, `canonical_gate`, `kron`.
- `special`: `special_unitary`, `magic_basis`, `from_magic_basis`.
- `symunitary`: `symmetric_unitary_eigen` (a joint Jacobi method).
- `chamber`: `weyl_chamber`.
- `overlap`: `unitarity_defect`, `trace_overlap`.
- `euler_zyz`: `zyz_angles`, `u3_angles`.
- `euler_zxz`: `zxz_angles`.
- `weyl`: `weyl_coordinates`.
- `invariants`: `makhlin_invariants`, `makhlin_from_weyl`.
- `fidelity`: `process_fidelity`, `average_gate_fidelity`, `average_gate_infidelity`.
- `distance`: `frobenius_distance`, `phase_invariant_distance`.
- `local`: `kron_factor`.
- `kak`: `kak_decompose`.

### Also in this release

- Shared API: the sealed `Float` trait (f32, f64, libm), `Complex`, `Error` with the input checks and
  the unitarity rule, the types `Mat2`, `Mat4`, `RealMat4`, `EulerAngles`, `LocalFactors`,
  `KakDecomposition`, `SymmetricEigen`, `ChamberMove`, `ChamberReduction` and the constants `MAX_DIM`,
  `MAX_MOVES`, `VERSION`.
- All 26 functions re-exported at the crate root.
- Specs, fixtures for all 26 functions (an mpmath oracle, an independent mpmath route, numpy and scipy
  values), unit tests and the replay of every fixture row (f64 and f32).
- `examples/validation_report.rs` and `docs/validation-report.json`, checked by the gate.
- Gate with fixture, spec and lint checks (lint standard v1), licences and rules.
