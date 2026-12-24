# Python bindings

## Status

Parts 1 to 4 are done: package and stubs, every function, fixture replay, thread tests,
and this checked example. `__version__` reports the loaded Rust core version.

## Install

Install the PyPI package `pyrmathunitary` with pip:

```sh
pip install pyrmathunitary
```

```python
import pyrmathunitary
```

The package supports Python 3.11 and later. Each wheel is one abi3 wheel per platform, built
with maturin. The workflow `.github/workflows/wheels.yml` builds the wheels with
maturin-action for Linux (x86_64, aarch64), macOS (x86_64, arm64) and Windows (AMD64). It
replays the fixtures with each wheel. An installed wheel needs no Rust toolchain and has no
runtime dependency.

To build the wheel from source, you need cargo and maturin. Run this command from the
repository root:

```sh
cd python && maturin build --release --locked -o ../target/wheels
```

The ctypes layer loads `RICEMATH_UNITARY_LIB` when it is set, else `pyrmathunitary/_lib/` when
present, else `target/release/` of this checkout.

## Two layers: pyo3 and ctypes

The wheel uses the compiled pyo3 module `pyrmathunitary._native_pyo3` (one abi3 wheel per
platform, Python 3.11 or later). `import pyrmathunitary` imports `pyrmathunitary._native_pyo3` when it
is present, else the ctypes layer (`_native.py` and `_functions.py`) over the shared C library.
`pyrmathunitary.BACKEND` is `"pyo3"` or `"ctypes"`. The public names, signatures, records, error
classes, error fields and messages are the same in both layers. The ctypes layer needs only the
Python standard library and the C library of `capi/`; it is what a checkout uses without a
wheel. The environment variable `PYRMATHUNITARY_NO_PYO3=1` selects the ctypes layer.

## Call overhead: ctypes and pyo3

A ctypes call copies each argument into a C structure, calls through libffi and decodes the
result record field by field in Python. A pyo3 call converts the arguments in Rust and calls the
core crate directly, so the fixed cost per call is much smaller; the gap is largest for small
gates (`rx`, `u3`) and smallest for `kak_decompose`, where the computation dominates. The
records are built in Python in both layers. The measured numbers are in the commit message of the
change that added the pyo3 wheel.

## Setup

From the repository root, build the shared library and run the example:

```sh
cargo build --release -p ricemath-unitary-capi
PYTHONPATH=python python3 python/examples/example.py
```

`PYTHONPATH=python` makes the package importable from the checkout. By default it loads
`target/release/libricemath_unitary_capi.so` on Linux, the `.dylib` on macOS, or
`ricemath_unitary_capi.dll` on Windows. Set `RICEMATH_UNITARY_LIB=<path>` to select an
explicit library; keep `PYTHONPATH=python` unless the package is already on the import path.
The selected library must match the package ABI and the host architecture.

## API

Every function has an f64 form and an `_f32` twin. Angles and phases are in radians;
entries, invariants, fidelities, and distances are dimensionless. The C function of
an `_f32` twin is the corresponding C name with `_f32` appended.

| Python f64 | Python f32 | C f64 | Inputs; result |
|---|---|---|---|
| `rx` | `rx_f32` | `rm_unitary_rx` | theta; Mat2 |
| `ry` | `ry_f32` | `rm_unitary_ry` | theta; Mat2 |
| `rz` | `rz_f32` | `rm_unitary_rz` | theta; Mat2 |
| `u3` | `u3_f32` | `rm_unitary_u3` | theta, phi, lambda_; Mat2 |
| `canonical_gate` | `canonical_gate_f32` | `rm_unitary_canonical_gate` | a, b, c; Mat4 |
| `kron` | `kron_f32` | `rm_unitary_kron` | a, b as Mat2; Mat4 |
| `zyz_angles` | `zyz_angles_f32` | `rm_unitary_zyz_angles` | u as Mat2; EulerAngles |
| `zxz_angles` | `zxz_angles_f32` | `rm_unitary_zxz_angles` | u as Mat2; EulerAngles |
| `u3_angles` | `u3_angles_f32` | `rm_unitary_u3_angles` | u as Mat2; EulerAngles |
| `special_unitary` | `special_unitary_f32` | `rm_unitary_special_unitary` | u as Mat4; (Mat4, phase) |
| `magic_basis` | `magic_basis_f32` | `rm_unitary_magic_basis` | u as Mat4; Mat4 |
| `from_magic_basis` | `from_magic_basis_f32` | `rm_unitary_from_magic_basis` | y as Mat4; Mat4 |
| `symmetric_unitary_eigen` | `symmetric_unitary_eigen_f32` | `rm_unitary_symmetric_unitary_eigen` | m as Mat4; SymmetricEigen |
| `weyl_chamber` | `weyl_chamber_f32` | `rm_unitary_weyl_chamber` | four phases; ChamberReduction |
| `weyl_coordinates` | `weyl_coordinates_f32` | `rm_unitary_weyl_coordinates` | u as Mat4; three coordinates |
| `makhlin_invariants` | `makhlin_invariants_f32` | `rm_unitary_makhlin_invariants` | u as Mat4; three invariants |
| `makhlin_from_weyl` | `makhlin_from_weyl_f32` | `rm_unitary_makhlin_from_weyl` | three coordinates; three invariants |
| `kron_factor` | `kron_factor_f32` | `rm_unitary_kron_factor` | u as Mat4; LocalFactors |
| `kak_decompose` | `kak_decompose_f32` | `rm_unitary_kak_decompose` | u as Mat4; KakDecomposition |
| `unitarity_defect` | `unitarity_defect_f32` | `rm_unitary_unitarity_defect` | d, u; float |
| `trace_overlap` | `trace_overlap_f32` | `rm_unitary_trace_overlap` | d, u, v; complex |
| `process_fidelity` | `process_fidelity_f32` | `rm_unitary_process_fidelity` | d, u, v; float |
| `average_gate_fidelity` | `average_gate_fidelity_f32` | `rm_unitary_average_gate_fidelity` | d, u, v; float |
| `average_gate_infidelity` | `average_gate_infidelity_f32` | `rm_unitary_average_gate_infidelity` | d, u, v; float |
| `frobenius_distance` | `frobenius_distance_f32` | `rm_unitary_frobenius_distance` | d, u, v; float |
| `phase_invariant_distance` | `phase_invariant_distance_f32` | `rm_unitary_phase_invariant_distance` | d, u, v; float |
| `rxx` | `rxx_f32` | `rm_unitary_rxx` | theta; Mat4 |
| `ryy` | `ryy_f32` | `rm_unitary_ryy` | theta; Mat4 |
| `rzz` | `rzz_f32` | `rm_unitary_rzz` | theta; Mat4 |
| `cphase` | `cphase_f32` | `rm_unitary_cphase` | phi; Mat4 |
| `fsim` | `fsim_f32` | `rm_unitary_fsim` | theta, phi; Mat4 |
| `xyx_angles` | `xyx_angles_f32` | `rm_unitary_xyx_angles` | u; EulerAngles |
| `xzx_angles` | `xzx_angles_f32` | `rm_unitary_xzx_angles` | u; EulerAngles |
| `yzy_angles` | `yzy_angles_f32` | `rm_unitary_yzy_angles` | u; EulerAngles |
| `zsx_angles` | `zsx_angles_f32` | `rm_unitary_zsx_angles` | u; tuple[float, float, float, float] |
| `psx_angles` | `psx_angles_f32` | `rm_unitary_psx_angles` | u; tuple[float, float, float, float] |
| `entangling_power` | `entangling_power_f32` | `rm_unitary_entangling_power` | u; float |
| `entangling_power_from_weyl` | `entangling_power_from_weyl_f32` | `rm_unitary_entangling_power_from_weyl` | c; float |
| `operator_entanglement` | `operator_entanglement_f32` | `rm_unitary_operator_entanglement` | u; float |
| `operator_entanglement_from_weyl` | `operator_entanglement_from_weyl_f32` | `rm_unitary_operator_entanglement_from_weyl` | c; float |
| `operator_schmidt_from_weyl` | `operator_schmidt_from_weyl_f32` | `rm_unitary_operator_schmidt_from_weyl` | c; tuple[float, float, float, float] |
| `locally_equivalent` | `locally_equivalent_f32` | `rm_unitary_locally_equivalent` | u, v, tol; bool |
| `mirror_from_weyl` | `mirror_from_weyl_f32` | `rm_unitary_mirror_from_weyl` | c; tuple[float, float, float] |
| `mirror_weyl_coordinates` | `mirror_weyl_coordinates_f32` | `rm_unitary_mirror_weyl_coordinates` | u; tuple[float, float, float] |
| `cnot_count_from_weyl` | `cnot_count_from_weyl_f32` | `rm_unitary_cnot_count_from_weyl` | c, tol; int |
| `cnot_count` | `cnot_count_f32` | `rm_unitary_cnot_count` | u, tol; int |
| `is_perfect_entangler` | `is_perfect_entangler_f32` | `rm_unitary_is_perfect_entangler` | c; bool |
| `diamond_distance_one_qubit` | `diamond_distance_one_qubit_f32` | `rm_unitary_diamond_distance_one_qubit` | u, v; float |
| `diamond_distance_from_phases` | `diamond_distance_from_phases_f32` | `rm_unitary_diamond_distance_from_phases` | phases; float |
| `canonical_overlap` | `canonical_overlap_f32` | `rm_unitary_canonical_overlap` | c, e; complex |
| `canonical_process_fidelity` | `canonical_process_fidelity_f32` | `rm_unitary_canonical_process_fidelity` | c, e; float |
| `canonical_average_gate_infidelity` | `canonical_average_gate_infidelity_f32` | `rm_unitary_canonical_average_gate_infidelity` | c, e; float |
| `three_cnot_angles` | `three_cnot_angles_f32` | `rm_unitary_three_cnot_angles` | c; tuple[float, float, float] |
| `three_cnot_circuit` | `three_cnot_circuit_f32` | `rm_unitary_three_cnot_circuit` | angles; Mat4 |
| `synthesize` | `synthesize_f32` | `rm_unitary_synthesize` | u; Mat4 |

Entries use Python `complex`. `Mat2` and `Mat4` are row tuples containing complex
entries; matrix inputs accept nested sequences. Basis order is `2 q0 + q1`.
Functions taking `d` accept flat row-major sequences `u` and `v` of `d * d` entries,
with `1 <= d <= 16`. They do not accept nested matrices in those slice arguments.
The `_f32` functions round inputs to f32 and return Python floats containing the
exact f32 values widened to f64. All result records are frozen dataclasses:

| Value type | Fields |
|---|---|
| `EulerAngles` | theta, phi, lambda_, phase (`lambda_` avoids the Python keyword) |
| `SymmetricEigen` | phases (four), o (real row tuples) |
| `ChamberMove` | kind, a, b |
| `ChamberReduction` | theta (four), raw (three), c (three), moves, count |
| `MoveKind` | integer enum: NONE, SHIFT, SWAP, FLIP |
| `LocalFactors` | phase, a, b (two Mat2) |
| `KakDecomposition` | phase, a0, a1, c (three), b0, b1 (four Mat2) |

`ChamberReduction.moves` contains only the `count` active moves, without ABI padding.
`special_unitary` returns the matrix and phase together as a tuple.

Native failures raise `UnitaryError`; `InvalidInputError` also inherits `ValueError`,
and `NoValueError` also inherits `ArithmeticError`. Each carries `code` (encoded status),
`status` (kind), `status_name`, `position` (zero-based C argument or `None`), `name`
(core field name), and `reason`. `LibraryNotFoundError` inherits `OSError` and reports
library-loading failures. Python shape conversion can raise `ValueError` before C is called;
argument binding and conversions can also raise Python exceptions.
Input unitarity and error rules are those of the [C API](c-api.md).

## Threads

The C library has no stored error data. Calls may run concurrently on any threads,
as described in [the C thread contract](c-api.md#outputs-pointers-panics-and-threads).
Every Python call owns its input buffers, output buffers, and detail struct. `ctypes.CDLL`
releases the Python lock during the C call. Do not mutate input sequences while a call
copies them.

An error code is `kind + 256 * (position + 1)` for a known zero-based C argument
position; without a position it is the kind alone. The low byte is the kind and
`code >> 8` is the one-based position (zero means unknown). Decoding a code does not
consult any previous call. Another thread cannot replace its error details.
`python/tests/test_threads.py` compares four passes over every fixture row using eight
workers with serial result bits and exception classes, codes, and names. It also decodes
a worker error with null detail after the main thread makes a different failing call.

## Equal bits

Part 3 replays all 738 fixture rows (369 per precision, 26 functions) against the native
Rust result stream in `RICEMATH_UNITARY_RESULTS`, including successful values and errors.
The replay compares every scalar bit (including signed zero), record fields, move slots,
error codes, and field names. f32 outputs are compared after exact widening to Python f64.
This proves equality for those fixture inputs; it is not a claim of exhaustive input coverage.
The oracle bounds and independent validation routes remain those of the Rust specs.

## Example

[python/examples/example.py](../python/examples/example.py) computes rotations, Weyl
coordinates, KAK factors, fidelity, and an invalid-dimension error. Run it with the setup
above. `python/tests/test_example.py` runs it in a subprocess with the test environment
and checks this block against both its output and the C example block. The gate runs
these tests when pytest is installed; the package itself needs only the standard library.

<!-- expected output of python/examples/example.py -->
```text
rx: 0.96891242171064473 0 0 -0.24740395925452294
weyl: 0.29999999999999993 0.20000000000000001 0.09999999999999995
kak: -2.5589592874528697e-20 0.29999999999999993 0.20000000000000001 0.09999999999999995
process fidelity: 0.88132906917870368
weyl f32: 0.299999982 0.200000003 0.0999999791
error: 257 1 1 invalid_input d must be in 1 ..= MAX_DIM
```
