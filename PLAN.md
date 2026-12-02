# PLAN: ricemath-unitary

Status: 0.1.0 ready for the owner's publish

2026-12-01: the rows below are done (`docs/release-checklist-0.1.md` holds the owner steps). They are
rows of the SkyBuild project of this repository; a row key is written here by its tail (the service adds
the project prefix `UNITARY-`). Nothing is published. Plan source: the
owner's `ricemathplan` directory (domains/quantum-information.md row QUANTUM-3; 08-owner-decisions.md;
14-citations-and-validation.md; 29-lint-standard-and-refactory.md).

## Why this crate is still worth it

1. Qiskit (`TwoQubitBasisDecomposer`, `OneQubitEulerDecomposer`) and Cirq (`kak_decomposition`) already do this in Python with numpy.
2. No Rust crate gives Euler angles, Weyl coordinates, Makhlin invariants and the KAK factors as a small checked library.
3. This one is `no_std`, allocates nothing and runs in `f32` too: firmware and control code of a quantum device can call it.
4. Every value is checked against a 60-digit oracle with a stated tolerance per row, hard cases included (theta near 0 and pi, the chamber faces, nearly equal gates).
5. The provenance is clean: no code of Qiskit, Cirq or another decomposer was read, and every source is cited.

## Scope of release 0.1

Unitary gate math for `f32` and `f64`. One-qubit operators are `Mat2`, two-qubit operators `Mat4`
(arrays of `Complex<T>`, row-major, qubit index `2 q0 + q1`, the first qubit most significant); the
fidelities and distances take row-major slices of `d x d` entries with `d` up to `MAX_DIM = 16`.

- Gates: `Rx`, `Ry`, `Rz`, `U3`, the canonical gate `Can(a, b, c) = exp(i (a XX + b YY + c ZZ))`, the
  Kronecker product (seed).
- The special unitary part of a two-qubit operator and the magic basis (seed).
- The eigen decomposition of a symmetric unitary 4 x 4 matrix by a joint Jacobi method (seed).
- The reduction of the phases to the Weyl chamber with the list of steps (seed).
- The unitarity defect and the trace overlap `Tr(U^dagger V)` (seed).
- One-qubit Euler angles: ZYZ, ZXZ and U3, with stable angle extraction (`theta = 2 atan2(|u10|, |u00|)`).
- Two-qubit Weyl chamber coordinates `pi/4 >= c0 >= c1 >= |c2|`.
- The Makhlin local invariants (from an operator and from Weyl coordinates).
- The factors of a product of one-qubit operators, and the KAK decomposition
  `u = e^(i phase) kron(a0, a1) Can(c) kron(b0, b1)`.
- The process fidelity, the average gate fidelity and the average gate infidelity (a stable form).
- The Frobenius distance and the distance up to a global phase.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until
the owner publishes; dependency `libm` only, no dev-dependency, no dependency on another ricemath crate;
lint standard v1 from the first commit.

Adjustments to the plan row QUANTUM-3 (2026-12-01):

1. No crate dependency on the sibling `ricemath-qinfo` (seed sheet). The complex type, the `Float`
   trait, the error type, the fixture reader and parts of the gate tooling are written again here (some
   of them copied from the qinfo seed and changed). That is allowed and on purpose: the two crates must
   build and release alone. A later shared base crate is an owner decision.
2. Solovay-Kitaev is later (the plan row lists "Solovay-Kitaev basics"); it needs a gate set, a net and
   a search, which is a release of its own.
3. "Cartan" in the plan row is the KAK decomposition of `SU(4)` (row KAK-DECOMPOSITION); other Cartan
   decompositions (more qubits) are later.
4. Route X is numpy and scipy in float64. The plan names Qiskit `quantum_info` and toqito (and Cirq is the
   other common source of a KAK decomposer): none of them is in the oracle environment, none was
   installed (owner rule: no installs), and their code and documentation were not read.
5. The fidelity and distance functions take any dimension up to 16 (slices). The decompositions are for
   one and two qubits only (`Mat2`, `Mat4`).
6. Inputs need not be exactly unitary: a function accepts an input within the unitarity rule (C4) and
   works with its unitary polar factor (C6), so an input rounded to `f32` gives the value of the nearest
   unitary.

Later, not in 0.1: Solovay-Kitaev; decompositions of three or more qubits (quantum Shannon
decomposition); the minimal CNOT count and gate synthesis from the KAK factors; other Euler bases (XYX,
PSX, ZSX); the diamond-norm distance (plan row QUANTUM-5); the Python package (its own repository),
calculator pages, other languages, the platform matrix of the owner decision of 2026-11-28.

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float`, implemented for `f32` and `f64` only: constants `ZERO`, `ONE`, `TWO`, `HALF`, `NAN`, `INFINITY`, `EPSILON`, `PI`, `FRAC_PI_2`, `FRAC_PI_4`, `TAU`, `MANTISSA_DIGITS`; operations `abs`, `min`, `max`, `sqrt`, `hypot`, `sin`, `cos`, `atan2`, `floor`, `is_nan`, `is_finite`, the conversions. All math goes through `libm`. |
| C2 | `Complex<T>` (`re`, `im`) is in the crate: `new`, `real`, `zero`, `one`, `conj`, `norm_sqr`, `abs` (by `hypot`), `arg` (`atan2(im + 0, re + 0)`, signed zeros made `+0`), `cis`, `mul_i`, `scale`, `is_finite`, and `+`, `-`, `*`, unary `-`. |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `NoValue { reason }`. Inputs are checked first, in the order of the arguments; the name is the name of the argument. |
| C4 | The unitarity rule: every entry of `U^dagger U - I` has a real and an imaginary part of at most `2^-10` in magnitude (`unitarity_defect`); else `InvalidInput`. A NaN or infinite entry is `InvalidInput` first. |
| C5 | Types in `src/types.rs`: `Mat2`, `Mat4`, `RealMat4`, `MAX_DIM = 16`, `EulerAngles`, `LocalFactors`, `KakDecomposition`, `SymmetricEigen`, `ChamberMove`, `ChamberReduction`, `MAX_MOVES`. Indexing is denied in `src/`: entries go through `crate::linalg::{at, put, rat, rput, sat}`. |
| C6 | The polish: the Newton-Schulz iteration `x <- x - x (x^dagger x - I) / 2` toward the unitary polar factor, at most 8 steps, stop when the defect is at most `16 eps` (`NoValue` after 8 steps). It keeps a symmetric matrix symmetric. |
| C7 | The symmetric unitary eigen decomposition `m = O diag(e^(i phi)) O^T`: `m = A + i B`, one real rotation per pair diagonalizes `A` and `B` together (angle `atan2(-2 g_xy, g_xx - g_yy) / 4` of the joint 2 x 2 problem), stop at `off <= 64 eps^2 n2`, at most 32 sweeps (`NoValue`), phases ascending, `det O = 1` (column 0 changes sign when needed). |
| C8 | The Weyl chamber reduction: phases adjusted to sum 0, shifts by `pi/2` into `(-pi/4, pi/4]`, sorting swaps by magnitude, pair sign flips, the snap on the face `c0 = pi/4` (`c0 >= pi/4 - 4096 eps` and `c2 < 0`: `Shift { 0, 1 }` and `Flip { 0, 2 }`). Each step is a gate identity with local operators (module doc of `chamber`); `tests/chamber.rs` proves them. |
| C9 | Accuracy. Each fixture row holds its bound: `max_i |y_i - o_i| <= k eps scale` (`eps = 2^-52` or `2^-23`); `scale = max(1, max |o_i|, max |arg|)`, but `max(max |o_i|, eps)` for `average_gate_infidelity` (a bound relative to the value). `k` is the smallest power of two at least 8 times the largest error of the float mirror of the stated method, per function and case, at least 32. |
| C10 | One public module per row (`euler_zyz`, `euler_zxz`, `weyl`, `invariants`, `fidelity`, `distance`, `local`, `kak`), declared in the seed. A stub holds only its doc (row, signatures, spec name, input rules, method). Only the seed functions are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the formulas are written from
the definitions (`PROVENANCE.md`). Each spec cites the book or paper with `read: none` and the locator
`missing`. No code of another quantum library was read or copied.

| Route | What | Where |
|---|---|---|
| O | The definition or the stated method in mpmath at 60 digits (polar factor by `eighe`, `eig` for the symmetric unitary phases, closed forms of the gates) | `tools/oracle/formulas.py`, the `o` column |
| S | An independent mpmath calculation: `expm` of the generators, the polar factor by `svd_c`, real symmetric eigenvectors of `re W + gamma im W` with Rayleigh quotients, the Makhlin invariants of `Can(raw)` and `Can(c)`, log and asin forms of the Euler angles, the expanded forms of the distances, the block norms of the factors. The generator stops when O and S differ by more than 1e-35 scale (largest difference 1.8e-54); looser for `kron_factor` (1e-6, largest 1.3e-8: the block norms agree only up to the non-local part of an `f32` input) and `frobenius_distance` (1e-25, largest 7.9e-31: the expanded form cancels for `u = v`) | the generator only |
| X | numpy 2.5.5 and scipy 1.18.1 in float64 (`expm`, `kron`, `polar`, `eigvals`, `trace`, `norm`): a coarse check (an `x` farther than 1e-6 scale from `o` is dropped); 137 value rows per file have an `x` | the `x` column |
| P | Properties: gate identities, `det x = 1`, real magic-basis form of local operators, `O` orthogonal and the rebuild of the input, the chamber step identities, rebuilds of `u` from the angles and the factors, invariants of named gates, symmetry and triangle inequality of the distances | the test files |

Hard cases in the fixtures: Euler angles with `theta` down to 1e-7 and `pi - 1e-6`, diagonal
operators and `X`, `Y` (one angle free: the stub doc fixes it); named gates (Hadamard, `S`, `T`, `X`,
CNOT, CZ, SWAP, iSWAP, sqrt(SWAP), the B gate, DCNOT); degenerate and nearly degenerate phases
(a gap near 1e-5); points on and near the face `c0 = pi/4` and with `c2 < 0`; operators rounded to
`f32` (defect up to about 1e-7); the infidelity and the distance of nearly equal operators and of
operators equal up to a phase (k is large there in `f64`: the stable form loses digits to the phase
`w`, the naive form `1 - F` loses all; `tests/replay_guard.rs` shows that the naive forms fail);
non-product operators for `kron_factor` (`NoValue`); inputs outside the unitarity rule.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
functions are set from a float mirror of the stated method, not from the code of the row. If a row
cannot meet a tolerance with a correct method, the author does not change the fixture and writes in the
commit message: the function, the fixture rows (variant, case, ints), the largest measured error in
units of the fixture bound, and the method used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on | Status |
|---|---|---|---|
| seed | Shared API, `gates`, `special`, `symunitary`, `chamber`, `overlap`, oracle, fixtures, stubs, specs, lint standard v1, gate | - | done |
| EULER-ZYZ-AND-U3-ANGLES | `euler_zyz`: 2 functions | - | done |
| EULER-ZXZ-ANGLES | `euler_zxz`: 1 function | - | done |
| WEYL-CHAMBER-COORDINATES | `weyl`: 1 function | - | done |
| MAKHLIN-LOCAL-INVARIANTS | `invariants`: 2 functions | - | done |
| GATE-FIDELITIES | `fidelity`: 3 functions | - | done |
| UNITARY-DISTANCES | `distance`: 2 functions | - | done |
| KRON-FACTOR | `local`: 1 function | - | done |
| KAK-DECOMPOSITION | `kak`: 1 function | KRON-FACTOR | done |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above | done |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row | done |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 26 functions in f64 and f32, error details, generated header, C test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN | done |
| WASM-1 to -5 | WebAssembly module `wasm/` with a plain C ABI over the C library, JavaScript wrapper `wasm/js/` with `.d.ts`, types check, fixture replay under Node with equal bits, docs/wasm.md | C-LIBRARY-1 to -7 | done |
| PYTHON-1 to -4 | Python package `python/ricemath_unitary` (ctypes over `capi/`), stubs, fixture replay with equal bits, thread test, docs/python.md | WASM-1 to -5 | done |

Each function row edits only its own module file and spec file and creates its own test file, so the
seven rows without a dependency run in parallel without conflicts. They call only the seed functions and
the crate-internal helpers; the KAK row also calls `crate::local::kron_factor`.

## Not measured or not done in the seed

- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests
  prove that the oracle values meet them and that broken values fail (`tests/replay_guard.rs`). The float
  mirror uses numpy (the C library of the host) for `sqrt`, `sin`, `cos` and `atan2`; the crate uses
  `libm`; the factor 8 covers the difference.
- Route X is missing for the functions that numpy and scipy do not have in one call (the Euler angles,
  the invariants, `kron_factor`, the chamber reduction, the magic basis): route S and route P take its
  place there.
- No comparison with Qiskit, Cirq or toqito (not installed, not read).
- The no_std build for `thumbv7em-none-eabihf` is a gate step; `cargo test --no-default-features` runs the
  no_std mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured. A KAK decomposition is a few thousand floating-point operations.
