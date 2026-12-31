# Changelog

Release notes for users of `ricemath-unitary`.

## Unreleased

<!-- parts -->
- CI: the GitHub check runs with corrected tool versions.

- Pages: Kotlin, PHP, Swift and Visual Basic have a page each that says the package is in preparation and names the page to use now.
- C library: the shared library now records its name (`libricemath_unitary_capi.so` on Linux, `@rpath/libricemath_unitary_capi.dylib` on macOS) instead of the folder of the build machine, so a program linked with it starts on another machine.
- Perl: the distribution's `LICENSE` now has the full Apache-2.0 text in place of the pointer to a web address, next to the MIT text, and `perl/t/00-dist.t` checks that both texts are there.
- `symmetric_unitary_eigen` (`f32` and `f64`) gave a wrong eigenvector matrix on s390x when built with optimization level 2 or 3 (Rust 1.100.1); `kak_decompose` then failed with "KAK decomposition failed". The columns are now copied once in sorted order. Results on other systems are unchanged.
- Tests: the downstream manifest test now works with a Windows path: the path is written as a TOML literal string, so its backslashes are not read as escapes.
- Package: the crate package no longer holds the tests of the repository itself (documents, workflows, lint, generators); `cargo test` in the unpacked package runs only function tests, and the gate and the platform runs test that package.
- Weyl chamber: `weyl_chamber` no longer loops for huge phases. Step 1 counts its steps by one division; each phase must satisfy `|phase| <= 8193 pi` and the sum `|sum| <= 8193 pi` (at most 4096 steps). Larger phases return `InvalidInput "phases"` at once, in `f32` and `f64`. Results for smaller phases are unchanged.
- CI: the `gate` workflow runs for pushes to `main`, `dev-*` and `release/**` and for tags, not for each task branch; a newer push cancels the older run except for tags and release branches.
- Tests: `cargo test` runs with Rust only. A test that needs `python3` or `cc` prints `SKIP` and passes when the program is missing; the gate (`RICEMATH_REPO_TESTS=1`) fails instead.
- Python: a source package that installs with no built C library, and wheels for free-threaded Python 3.14t (feature `free-threaded`). Install with `pip install pyrmathunitary`; if the version is unavailable, build from source with `pip install pyrmathunitary`.
- C library: new release archives for Windows on ARM64 (`aarch64-pc-windows-msvc`) and for `x86-64-v3` and `x86-64-v4` on Linux and Windows. The normal archives stay baseline.
- Fortran: 29 more routines (Euler angles in five more forms, the gates `rxx`, `ryy`, `rzz`, `fsim` and `controlled`, entangling power, operator entanglement, diamond distance, canonical fidelities, three-CNOT circuit, `synthesize`, mirror gate, CNOT count, perfect entangler test) and a new user page, `fortran/README.md`.
- COBOL: a user page, `cobol/README.md`, and a test of 30 more functions of the C library against the reference files, with one wrong input for each function that has a check (`cobol/test/functions.cob`). The replay test now also covers `weyl_chamber`.
- Python: 29 functions of the C library are new in `pyrmathunitary`, in the ctypes layer and in the pyo3 module, each with an `_f32` form: `rxx`, `ryy`, `rzz`, `cphase`, `fsim`, `xyx_angles`, `xzx_angles`, `yzy_angles`, `zsx_angles`, `psx_angles`, `entangling_power`, `operator_entanglement`, `cnot_count`, `synthesize` and 15 more (see `docs/pages/functions.md`).

## 0.1.2 (2026-12-14, Rust crate and Python package)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- Rust: new batch functions `frobenius_distance_batch`, `kron_batch` and `trace_overlap_batch`. Each one computes its function for many inputs in one call. Each result has the same bits as the function for one input, or its error.
- Rust: if a slice has the wrong length, a batch call gives `BatchError`. `batch_kernel` gives the name of the code that the batch functions use.
- No change to the other functions or their results.
- Python: `pyrmathunitary` 0.1.2 has no change to its functions or their results.
- On ARM64, the `simd` feature uses NEON for `kron_batch`. It gives the same bits as the scalar kernel. `batch_kernel()` returns `"neon"`. The gate requires the ARM64 compiler, Rust target and QEMU.

- New cargo feature `simd`, off by default. On x86-64 with AVX2, `kron_batch` runs an AVX2 kernel. It gives the same bits as the scalar kernel. `batch_kernel()` then returns `"avx2"`. `force_scalar_kernel` is a test hook.

- The AVX2 `kron` kernel is removed because it was slower than the scalar loop in every measured row at 1000 elements. With `simd` on x86-64, `batch_kernel()` returns `"scalar"`. The public functions and the feature stay. The lint rule for `mod simd` accepts `any(x86_64, aarch64)`, `aarch64` alone or `x86_64` alone.

## 0.1.1 (2026-12-08, Rust crate)

- The Rust crate `ricemath-unitary` has a page for users, with an install step and an example.
- The crate and the other language packages now use the same version number.

## 0.1.0 (2026-12-08, Rust crate)

First release of the Rust crate `ricemath-unitary` on crates.io.

What is new for a user:

- Gates: `rx`, `ry`, `rz`, `u3`, `canonical_gate` and `kron`.
- Change of form: `special_unitary`, `magic_basis`, `from_magic_basis` and `symmetric_unitary_eigen`.
- One-qubit angles: `zyz_angles`, `u3_angles` and `zxz_angles`.
- Two-qubit gates: `weyl_chamber`, `weyl_coordinates`, `makhlin_invariants`, `makhlin_from_weyl`, `kak_decompose` and `kron_factor`.
- Checks and scores: `unitarity_defect`, `trace_overlap`, `process_fidelity`, `average_gate_fidelity`, `average_gate_infidelity`, `frobenius_distance` and `phase_invariant_distance`.
- All 26 functions work with `f32` and `f64`, and the crate works without `std`.
- The crate does not allocate memory, has no unsafe code and uses `libm` as its only dependency.
- Every function gives the same bits on every platform.
- The types `Complex`, `Error`, `Mat2`, `Mat4`, `EulerAngles`, `LocalFactors`, `KakDecomposition`, `SymmetricEigen` and `ChamberReduction` are in the crate.

## Python package 0.1.1 (2026-12-13)

First release of `pyrmathunitary` on PyPI. It uses only the standard library and gives the same results as the Rust crate.

## JavaScript package 0.1.1 (2026-12-12)

First release of `@ricemath/unitary` on npm. It runs the WebAssembly build and gives the same results as the Rust crate.

## Unreleased

- Review runs (SKYBUILD_REVIEW_BASE set) leave out the gate steps of the languages that the change does not touch; the merge gate runs every step.
