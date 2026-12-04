# MATLAB and Octave

`ricemath.unitary` calls the C library through one MEX gateway. It is not
published. There is no File Exchange upload and no MATLAB licence on the gate
host. The package name is `ricemath-unitary`.

## Status

The bindings, the two-output error form, the fixture replay, this document,
and the Octave package are in the tree. Nothing is published.

## Build with Octave

From the repository root, build the static library and the MEX file with the
gate commands:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-unitary-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_unitary_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_unitary_mex.mex
```

A checkout session adds the gateway, the generated wrappers, and the MEX
directory:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

`matlab/pkg/build_pkg.m` writes an Octave package tarball and does not write
into the source tree. `out_dir` must sit outside the checkout. The staging
folder receives `matlab/src`, `matlab/generated/+ricemath`, the MEX file,
`DESCRIPTION`, an `INDEX` built from `python3 -I tools/matlab/gen_mex.py --list`,
both licence files, and `COPYING` (the MIT licence text). The archive name is
`ricemath-unitary-<version>.tar.gz`. `Version` is the first `version` field of
`Cargo.toml`. `Author` and `Maintainer` are the copyright line of `LICENSE-MIT`.
`License` is `MIT OR Apache-2.0`. `Depends` is `octave (>= 8.0.0)`. The `INDEX`
category line is `ricemath-unitary >> Unitary gate functions`, then one
`ricemath.unitary.<name>` entry per listed function.

Install that tarball with a temporary `pkg` prefix and a temporary local list,
then load it. The prefix keeps the install out of the source tree and out of
the default package directory:

```octave
addpath('matlab/pkg');
tarball = build_pkg(tempname(), fullfile(pwd, 'target/matlab/ricemath_unitary_mex.mex'));
prefix = tempname();
mkdir(prefix);
list_file = tempname();
pkg('prefix', prefix, prefix);
pkg('local_list', list_file);
pkg('install', '-local', tarball);
pkg('load', 'ricemath-unitary');
```

`matlab/tests/test_pkg.m` does this, calls `ricemath.unitary.rx(0)`, then
uninstalls the package and removes the temporary folders with `onCleanup`.

## Build with MATLAB

The gate does not run MATLAB. This host has no MATLAB licence. `checkcode` on
the `.m` files is an owner step (D54). After the same `cargo` build, the Linux
`mex` line uses the separate-complex API because the gateway calls
`mxGetImagData`:

```sh
mex -R2017b CFLAGS="-std=c99 -Wall -Wextra -Werror" -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_unitary_capi.a -ldl -lpthread -lm -output target/matlab/ricemath_unitary_mex
```

Then `addpath('matlab/src', 'matlab/generated', 'target/matlab')` as above.

## API

Every wrapper is `ricemath.unitary.<name>`. The f64 C export is
`rm_unitary_<name>` and the f32 export is `rm_unitary_<name>_f32`, except
`version`, which calls `rm_unitary_version` and takes no numeric input.
Angles and phases are in radians. Other numeric results are dimensionless.
Matrices use the MATLAB column-major layout of the C row-major field
`m[row][column]`; the two-qubit basis index is `2 q0 + q1`. A flat slice is a
row or column of `d * d` complex entries with `d` from 1 through 16.

Inputs are full (not sparse) `double` or `single` arrays and broadcast with
the `bsxfun` size rules. Any `single` input selects the `_f32` export for the
whole call, and the numeric results are `single`. A call of only `double`
inputs selects the unsuffixed export and returns `double`.

One C output is returned unwrapped: a real or complex array, or the C struct
itself. Two C outputs become one struct whose field names are the C output
names. Nested `mat2` and `mat4` values expose the field `m`. `moves` is a cell
column of structs.

| Struct | Fields |
|---|---|
| `mat2`, `mat4` | `m` |
| `euler_angles` | `theta`, `phi`, `lambda`, `phase` |
| `symmetric_eigen` | `phases`, `o` |
| `chamber_move` | `kind`, `a`, `b` |
| `chamber_reduction` | `theta`, `raw`, `c`, `moves`, `count` |
| `local_factors` | `phase`, `a`, `b` |
| `kak_decomposition` | `phase`, `a0`, `a1`, `c`, `b0`, `b1` |

Two output forms:

```octave
result = ricemath.unitary.rx(0.5);
[result, err] = ricemath.unitary.rx(0.5);
```

On success, `err` is empty. On a C error, the one-output form throws. The
identifier is `ricemath:unitary:invalid_input` or `ricemath:unitary:no_value`.
The message is `invalid input <field>: <reason>` or `no value: <reason>`.
The two-output form returns an empty `result` and does not throw. `err` has
`status`, `kind_name`, `code`, `set`, `field`, `reason`, and `message`.
`status` is the C status: `kind + 256 * (position + 1)` for a known zero-based
argument, or the kind alone. `code` is the detail code. A failing batch element
returns no partial result. Shape checks in the wrapper (sparse input, a type
other than single or double, or the wrong fixed size) throw
`ricemath:unitary:invalid_input` before the C call and do not fill `err`.

`ricemath:pkg:build` is the package builder. `ricemath:pkg:example` is the
example script's own check.

| MATLAB call | C export | Arguments | Result fields |
|---|---|---|---|
| `ricemath.unitary.rx(theta)` | `rm_unitary_rx`, `rm_unitary_rx_f32` | theta: real scalar | m |
| `ricemath.unitary.ry(theta)` | `rm_unitary_ry`, `rm_unitary_ry_f32` | theta: real scalar | m |
| `ricemath.unitary.rz(theta)` | `rm_unitary_rz`, `rm_unitary_rz_f32` | theta: real scalar | m |
| `ricemath.unitary.u3(theta, phi, lambda)` | `rm_unitary_u3`, `rm_unitary_u3_f32` | theta: real scalar; phi: real scalar; lambda: real scalar | m |
| `ricemath.unitary.canonical_gate(a, b, c)` | `rm_unitary_canonical_gate`, `rm_unitary_canonical_gate_f32` | a: real scalar; b: real scalar; c: real scalar | m |
| `ricemath.unitary.kron(a, b)` | `rm_unitary_kron`, `rm_unitary_kron_f32` | a: 2-by-2 matrix; b: 2-by-2 matrix | m |
| `ricemath.unitary.zyz_angles(u)` | `rm_unitary_zyz_angles`, `rm_unitary_zyz_angles_f32` | u: 2-by-2 matrix | theta, phi, lambda, phase |
| `ricemath.unitary.u3_angles(u)` | `rm_unitary_u3_angles`, `rm_unitary_u3_angles_f32` | u: 2-by-2 matrix | theta, phi, lambda, phase |
| `ricemath.unitary.zxz_angles(u)` | `rm_unitary_zxz_angles`, `rm_unitary_zxz_angles_f32` | u: 2-by-2 matrix | theta, phi, lambda, phase |
| `ricemath.unitary.magic_basis(u)` | `rm_unitary_magic_basis`, `rm_unitary_magic_basis_f32` | u: 4-by-4 matrix | m |
| `ricemath.unitary.from_magic_basis(y)` | `rm_unitary_from_magic_basis`, `rm_unitary_from_magic_basis_f32` | y: 4-by-4 matrix | m |
| `ricemath.unitary.symmetric_unitary_eigen(m)` | `rm_unitary_symmetric_unitary_eigen`, `rm_unitary_symmetric_unitary_eigen_f32` | m: 4-by-4 matrix | phases, o |
| `ricemath.unitary.weyl_chamber(phases)` | `rm_unitary_weyl_chamber`, `rm_unitary_weyl_chamber_f32` | phases: real vector of 4 | theta, raw, c, moves, count |
| `ricemath.unitary.weyl_coordinates(u)` | `rm_unitary_weyl_coordinates`, `rm_unitary_weyl_coordinates_f32` | u: 4-by-4 matrix | real vector of 3 |
| `ricemath.unitary.makhlin_invariants(u)` | `rm_unitary_makhlin_invariants`, `rm_unitary_makhlin_invariants_f32` | u: 4-by-4 matrix | real vector of 3 |
| `ricemath.unitary.makhlin_from_weyl(c)` | `rm_unitary_makhlin_from_weyl`, `rm_unitary_makhlin_from_weyl_f32` | c: real vector of 3 | real vector of 3 |
| `ricemath.unitary.kak_decompose(u)` | `rm_unitary_kak_decompose`, `rm_unitary_kak_decompose_f32` | u: 4-by-4 matrix | phase, a0, a1, c, b0, b1 |
| `ricemath.unitary.kron_factor(u)` | `rm_unitary_kron_factor`, `rm_unitary_kron_factor_f32` | u: 4-by-4 matrix | phase, a, b |
| `ricemath.unitary.unitarity_defect(d, u)` | `rm_unitary_unitarity_defect`, `rm_unitary_unitarity_defect_f32` | d: integer dimension 1 through 16; u: flat row-major complex vector | real scalar |
| `ricemath.unitary.trace_overlap(d, u, v)` | `rm_unitary_trace_overlap`, `rm_unitary_trace_overlap_f32` | d: integer dimension 1 through 16; u: flat row-major complex vector; v: flat row-major complex vector | complex scalar |
| `ricemath.unitary.process_fidelity(d, u, v)` | `rm_unitary_process_fidelity`, `rm_unitary_process_fidelity_f32` | d: integer dimension 1 through 16; u: flat row-major complex vector; v: flat row-major complex vector | real scalar |
| `ricemath.unitary.average_gate_fidelity(d, u, v)` | `rm_unitary_average_gate_fidelity`, `rm_unitary_average_gate_fidelity_f32` | d: integer dimension 1 through 16; u: flat row-major complex vector; v: flat row-major complex vector | real scalar |
| `ricemath.unitary.average_gate_infidelity(d, u, v)` | `rm_unitary_average_gate_infidelity`, `rm_unitary_average_gate_infidelity_f32` | d: integer dimension 1 through 16; u: flat row-major complex vector; v: flat row-major complex vector | real scalar |
| `ricemath.unitary.frobenius_distance(d, u, v)` | `rm_unitary_frobenius_distance`, `rm_unitary_frobenius_distance_f32` | d: integer dimension 1 through 16; u: flat row-major complex vector; v: flat row-major complex vector | real scalar |
| `ricemath.unitary.phase_invariant_distance(d, u, v)` | `rm_unitary_phase_invariant_distance`, `rm_unitary_phase_invariant_distance_f32` | d: integer dimension 1 through 16; u: flat row-major complex vector; v: flat row-major complex vector | real scalar |
| `ricemath.unitary.special_unitary(u)` | `rm_unitary_special_unitary`, `rm_unitary_special_unitary_f32` | u: 4-by-4 matrix | out_x (m); out_g (real scalar) |
| `ricemath.unitary.xyx_angles(u)` | `rm_unitary_xyx_angles`, `rm_unitary_xyx_angles_f32` | u: 2-by-2 matrix | theta, phi, lambda, phase |
| `ricemath.unitary.xzx_angles(u)` | `rm_unitary_xzx_angles`, `rm_unitary_xzx_angles_f32` | u: 2-by-2 matrix | theta, phi, lambda, phase |
| `ricemath.unitary.yzy_angles(u)` | `rm_unitary_yzy_angles`, `rm_unitary_yzy_angles_f32` | u: 2-by-2 matrix | theta, phi, lambda, phase |
| `ricemath.unitary.zsx_angles(u)` | `rm_unitary_zsx_angles`, `rm_unitary_zsx_angles_f32` | u: 2-by-2 matrix | real vector of 4 |
| `ricemath.unitary.psx_angles(u)` | `rm_unitary_psx_angles`, `rm_unitary_psx_angles_f32` | u: 2-by-2 matrix | real vector of 4 |
| `ricemath.unitary.rxx(theta)` | `rm_unitary_rxx`, `rm_unitary_rxx_f32` | theta: real scalar | m |
| `ricemath.unitary.ryy(theta)` | `rm_unitary_ryy`, `rm_unitary_ryy_f32` | theta: real scalar | m |
| `ricemath.unitary.rzz(theta)` | `rm_unitary_rzz`, `rm_unitary_rzz_f32` | theta: real scalar | m |
| `ricemath.unitary.cphase(phi)` | `rm_unitary_cphase`, `rm_unitary_cphase_f32` | phi: real scalar | m |
| `ricemath.unitary.fsim(theta, phi)` | `rm_unitary_fsim`, `rm_unitary_fsim_f32` | theta: real scalar; phi: real scalar | m |
| `ricemath.unitary.controlled(u)` | `rm_unitary_controlled`, `rm_unitary_controlled_f32` | u: 2-by-2 matrix | m |
| `ricemath.unitary.entangling_power_from_weyl(c)` | `rm_unitary_entangling_power_from_weyl`, `rm_unitary_entangling_power_from_weyl_f32` | c: real vector of 3 | real scalar |
| `ricemath.unitary.entangling_power(u)` | `rm_unitary_entangling_power`, `rm_unitary_entangling_power_f32` | u: 4-by-4 matrix | real scalar |
| `ricemath.unitary.locally_equivalent(u, v, tol)` | `rm_unitary_locally_equivalent`, `rm_unitary_locally_equivalent_f32` | u: 4-by-4 matrix; v: 4-by-4 matrix; tol: real scalar | real scalar |
| `ricemath.unitary.operator_schmidt_from_weyl(c)` | `rm_unitary_operator_schmidt_from_weyl`, `rm_unitary_operator_schmidt_from_weyl_f32` | c: real vector of 3 | real vector of 4 |
| `ricemath.unitary.operator_entanglement_from_weyl(c)` | `rm_unitary_operator_entanglement_from_weyl`, `rm_unitary_operator_entanglement_from_weyl_f32` | c: real vector of 3 | real scalar |
| `ricemath.unitary.operator_entanglement(u)` | `rm_unitary_operator_entanglement`, `rm_unitary_operator_entanglement_f32` | u: 4-by-4 matrix | real scalar |
| `ricemath.unitary.diamond_distance_one_qubit(u, v)` | `rm_unitary_diamond_distance_one_qubit`, `rm_unitary_diamond_distance_one_qubit_f32` | u: 2-by-2 matrix; v: 2-by-2 matrix | real scalar |
| `ricemath.unitary.canonical_overlap(c, e)` | `rm_unitary_canonical_overlap`, `rm_unitary_canonical_overlap_f32` | c: real vector of 3; e: real vector of 3 | complex scalar |
| `ricemath.unitary.canonical_process_fidelity(c, e)` | `rm_unitary_canonical_process_fidelity`, `rm_unitary_canonical_process_fidelity_f32` | c: real vector of 3; e: real vector of 3 | real scalar |
| `ricemath.unitary.canonical_average_gate_infidelity(c, e)` | `rm_unitary_canonical_average_gate_infidelity`, `rm_unitary_canonical_average_gate_infidelity_f32` | c: real vector of 3; e: real vector of 3 | real scalar |
| `ricemath.unitary.three_cnot_angles(c)` | `rm_unitary_three_cnot_angles`, `rm_unitary_three_cnot_angles_f32` | c: real vector of 3 | real vector of 3 |
| `ricemath.unitary.three_cnot_circuit(angles)` | `rm_unitary_three_cnot_circuit`, `rm_unitary_three_cnot_circuit_f32` | angles: real vector of 3 | m |
| `ricemath.unitary.synthesize(u)` | `rm_unitary_synthesize`, `rm_unitary_synthesize_f32` | u: 4-by-4 matrix | m |
| `ricemath.unitary.mirror_weyl_coordinates(u)` | `rm_unitary_mirror_weyl_coordinates`, `rm_unitary_mirror_weyl_coordinates_f32` | u: 4-by-4 matrix | real vector of 3 |
| `ricemath.unitary.mirror_from_weyl(c)` | `rm_unitary_mirror_from_weyl`, `rm_unitary_mirror_from_weyl_f32` | c: real vector of 3 | real vector of 3 |
| `ricemath.unitary.cnot_count_from_weyl(c, tol)` | `rm_unitary_cnot_count_from_weyl`, `rm_unitary_cnot_count_from_weyl_f32` | c: real vector of 3; tol: real scalar | real scalar |
| `ricemath.unitary.cnot_count(u, tol)` | `rm_unitary_cnot_count`, `rm_unitary_cnot_count_f32` | u: 4-by-4 matrix; tol: real scalar | real scalar |
| `ricemath.unitary.is_perfect_entangler(c)` | `rm_unitary_is_perfect_entangler`, `rm_unitary_is_perfect_entangler_f32` | c: real vector of 3 | real scalar |
| `ricemath.unitary.diamond_distance_from_phases(phases)` | `rm_unitary_diamond_distance_from_phases`, `rm_unitary_diamond_distance_from_phases_f32` | phases: real vector | real scalar |
| `ricemath.unitary.version()` | `rm_unitary_version` | (none) | char vector |

## Bits

A `double` call and a `single` call return the bits of the Rust core at that
precision, including signed zero. `matlab/tests/test_replay.m` reads
`RICEMATH_UNITARY_RESULTS`, the native result stream of 369 f64 rows and 369
f32 rows, and compares values, error codes, and detail fields. Functions that
this fixture file does not cover are named in that test. The comparison is for
those rows, not a claim about every input.

## Lint and tests

`tools/gate.sh` checks the generated files, then the style tools, then the
gateway, then the Octave tests:

```sh
python3 -I tools/matlab/gen_mex.py --check
```

`mh_style`, `mh_lint`, and `mh_metric` run on `matlab/` in `--ci` mode when
that flag exists, otherwise `--brief`. Do not edit `matlab/generated/`; its
miss_hit config sets `enable: false`. A style exception is a comment with a
reason:

```octave
% mh:ignore_style -- reason
%| pragma Justify(mh_metric, "metric", "reason");
```

The gate rejects either form without a reason. When `mkoctfile` is installed,
the gateway file `matlab/src/mex_core.c` is linted with `gcc`, `clang-tidy`,
and `cppcheck` if those tools are installed. The include path is
`-Icapi/include -Imatlab/src -Imatlab/generated` plus the Octave header
directory from `mkoctfile -p OCTINCLUDEDIR`.

The test step builds the MEX as in the Octave section, writes the native
result file, and runs every `matlab/tests/test_*.m` through
`matlab/tests/run_tests.m`:

```sh
RICEMATH_UNITARY_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`test_docs.m` checks this document. `test_pkg.m` installs the tarball.
`test_errors.m` checks both output forms. `test_replay.m` checks the fixture
bits. `test_part1.m` and `test_shapes.m` check the early binding behaviour.

## Example

`matlab/examples/example.m` is the script below. `test_docs.m` runs it with
`evalc` and compares the text block after the marker with that output. The
`matlab` block is the script file.

```matlab
% EXAMPLE Gates, Weyl coordinates, KAK, fidelity, and a two-output error.
% Copyright (c) 2026 Kevin J. Rice
x = ricemath.unitary.rx(0.5);
gate = ricemath.unitary.canonical_gate(0.1, 0.2, 0.3);
coords = ricemath.unitary.weyl_coordinates(gate.m);
kak = ricemath.unitary.kak_decompose(gate.m);
flat = reshape(transpose(x.m), 1, []);
identity = reshape(transpose(eye(2)), 1, []);
fidelity = ricemath.unitary.process_fidelity(2, flat, identity);
[empty_result, err] = ricemath.unitary.process_fidelity(17, flat, identity);
fprintf('rx: %.12g %.12g %.12g %.12g\n', ...
        real(x.m(1, 1)), imag(x.m(1, 1)), real(x.m(1, 2)), imag(x.m(1, 2)));
fprintf('weyl: %.12g %.12g %.12g\n', coords(1), coords(2), coords(3));
fprintf('kak: %.12g %.12g %.12g %.12g\n', ...
        kak.phase, kak.c(1), kak.c(2), kak.c(3));
fprintf('process fidelity: %.12g\n', fidelity);
fprintf('error: %.12g %.12g %s %s %s\n', ...
        err.status, err.code, err.kind_name, err.field, err.reason);
if ~isempty(empty_result)
    error('ricemath:pkg:example', 'error result was not empty');
end
```

<!-- expected output of matlab/examples/example.m -->
```text
rx: 0.968912421711 0 0 -0.247403959255
weyl: 0.3 0.2 0.1
kak: -2.55895928745e-20 0.3 0.2 0.1
process fidelity: 0.938791280945
error: 257 257 invalid_input d must be in 1 ..= MAX_DIM
```
