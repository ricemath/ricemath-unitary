# C library

`capi/` is a thin, stateless layer over the Rust crate. It has no formulas of its own:
results have the same bits as the Rust results for the same precision and inputs.
It exposes all 56 functions in `double` (f64) and `float` (f32), allocates nothing,
and is not published. Only the C boundary uses unsafe Rust; the core forbids it.

## Build and link

Build from the repository root. The default `std` feature produces static and shared libraries:

```sh
cargo build --release -p ricemath-unitary-capi
```

For a microcontroller, with the Rust target installed, build the no_std static library:

```sh
cargo rustc --release -p ricemath-unitary-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

Its archive is `target/thumbv7em-none-eabihf/release/libricemath_unitary_capi.a`.
Link it into the firmware using the target's C toolchain and linker script.
The no_std library supplies a panic handler that loops; use one Rust static library per image.

On Linux, include `ricemath_unitary.h` in `prog.c` and link the host static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_unitary_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link and run with the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_unitary_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The header [capi/include/ricemath_unitary.h](../capi/include/ricemath_unitary.h)
is generated, not edited by hand:

```sh
python3 -I tools/gen_capi.py
python3 -I tools/gen_capi.py --check
```

The gate checks the generated header, compiles C checks, and compares the example below
when the C compiler is available.

## Names, arguments and layout

The f64 name is `rm_unitary_<function>`; the f32 name appends `_f32`.
Structs with floating-point fields also have an `_f32` variant, replacing `double` with `float`.
`rm_unitary_chamber_move` and `rm_unitary_error_detail` are shared by both precisions.
Angles, phases and coordinates are in radians; all other numerical results are dimensionless.

Inputs follow the Rust argument order. Matrices are passed by `const` pointer to
`rm_unitary_mat2` or `rm_unitary_mat4`. Entries are row-major, `m[row][column]`;
the two-qubit basis index is `2 q0 + q1`, with the first qubit most significant.
A Rust array `[T; N]` is a pointer to N contiguous scalar values. A dimension-dependent
operator uses `size_t d`, a pointer to `d * d` complex entries, and a `size_t` length
in entries, not bytes. `RM_UNITARY_MAX_DIM` is 16, and `d` must be from 1 through 16.
Use a flat complex array for these slice arguments.

Outputs follow the inputs, then the optional `rm_unitary_error_detail *detail` is last.
All 56 functions return an `int32_t` status, including the gate constructors.
The header's coordinate/invariant output arrays are spelled `const double out[3]`
(or `const float out[3]`); supply writable arrays, since these are result storage.

| Struct (prefix `rm_unitary_`) | Fields and meaning |
|---|---|
| `complex` | `re`, `im`: real and imaginary parts |
| `mat2`, `mat4` | `m[2][2]`, `m[4][4]`: complex entries |
| `euler_angles` | `theta`: middle angle; `phi`: left angle; `lambda`: right angle; `phase`: global phase |
| `symmetric_eigen` | `phases[4]`: ascending eigenvalue phases; `o[4][4]`: real orthogonal eigenvectors in columns, row-major |
| `chamber_move` | `int32_t kind`, `a`, `b`: reduction operation and its operands (below) |
| `chamber_reduction` | `theta[4]`: adjusted half phases summing to zero; `raw[3]`: coordinates before reduction; `c[3]`: chamber coordinates; `moves[RM_UNITARY_MAX_MOVES]`: ordered operations; `uint32_t count`: used operations |
| `local_factors` | `phase`, `a`, `b`: `u = exp(i phase) kron(a, b)` |
| `kak_decomposition` | `phase`, `a0`, `a1`, `c[3]`, `b0`, `b1`: `u = exp(i phase) kron(a0, a1) Can(c) kron(b0, b1)` |
| `error_detail` | Status, presence bits, optional numbers and terminated text; layout below |

`RM_UNITARY_MAX_MOVES` is 10. Only the first `count` moves are used.
Move codes and operands are:

| Constant | Value | Meaning |
|---|---|---|
| `RM_UNITARY_MOVE_NONE` | 0 | Unused entry |
| `RM_UNITARY_MOVE_SHIFT` | 1 | Shift coordinate `a` by `b * pi/2` |
| `RM_UNITARY_MOVE_SWAP` | 2 | Swap coordinates `a`, `b` |
| `RM_UNITARY_MOVE_FLIP` | 3 | Flip the signs of coordinates `a`, `b` |

Coordinate indices are zero-based. Unused move entries are zero.

## Functions

Each row names the suffix after `rm_unitary_`; both precisions exist.
In this table `T` means `double` or `float`, and struct names omit `rm_unitary_`
and the precision suffix. Inputs named `mat2` or `mat4` are const pointers.
Results describe output storage, before the last `detail` argument.
`pair` abbreviates `d, u, u_len, v, v_len`, with flat complex arrays `u` and `v`.

| Rust module | Function | Inputs | Result storage |
|---|---|---|---|
| gates | `rx` | `T theta` | `mat2 *out` |
| gates | `ry` | `T theta` | `mat2 *out` |
| gates | `rz` | `T theta` | `mat2 *out` |
| gates | `u3` | `T theta, phi, lambda` | `mat2 *out` |
| gates | `canonical_gate` | `T a, b, c` | `mat4 *out` |
| gates | `kron` | `mat2 a, b` | `mat4 *out` |
| euler_zyz | `zyz_angles` | `mat2 u` | `euler_angles *out` |
| euler_zyz | `u3_angles` | `mat2 u` | `euler_angles *out` |
| euler_zxz | `zxz_angles` | `mat2 u` | `euler_angles *out` |
| special | `special_unitary` | `mat4 u` | `mat4 *out_x, T *out_g`: `u = exp(i g) x` after polish |
| special | `magic_basis` | `mat4 u` | `mat4 *out` |
| special | `from_magic_basis` | `mat4 y` | `mat4 *out` |
| symunitary | `symmetric_unitary_eigen` | `mat4 m` (symmetric unitary) | `symmetric_eigen *out` |
| chamber | `weyl_chamber` | `const T phases[4]` | `chamber_reduction *out` |
| weyl | `weyl_coordinates` | `mat4 u` | `T out[3]` |
| invariants | `makhlin_invariants` | `mat4 u` | `T out[3]`: re G1, im G1, G2 |
| invariants | `makhlin_from_weyl` | `const T c[3]` | `T out[3]`: re G1, im G1, G2 |
| local | `kron_factor` | `mat4 u` | `local_factors *out` |
| kak | `kak_decompose` | `mat4 u` | `kak_decomposition *out` |
| overlap | `unitarity_defect` | `d, u, u_len` | `T *out` |
| overlap | `trace_overlap` | pair | `complex *out` |
| fidelity | `process_fidelity` | pair | `T *out` |
| fidelity | `average_gate_fidelity` | pair | `T *out` |
| fidelity | `average_gate_infidelity` | pair | `T *out` |
| distance | `frobenius_distance` | pair | `T *out` |
| distance | `phase_invariant_distance` | pair | `T *out` |

For functions requiring unitary inputs, every real and imaginary component of
`U^dagger U - I` must have magnitude at most `2^-10` (the unitarity defect).
Non-finite entries are rejected. Accepted near-unitary inputs are polished to their
unitary polar factor where required by the Rust function. `unitarity_defect` itself
measures the defect rather than requiring unitarity. See the Rust specs for each input rule.

## Status and error details

Success is `RM_UNITARY_OK` (0). An error with a known C argument position is encoded as
`kind + 256 * (position + 1)`, where `position` is zero-based in the C signature.
An error without a position is the kind alone. Outputs precede `detail`, which is last;
a null `detail` never produces a null pointer error.

| Constant | Kind | Name and meaning |
|---|---|---|
| `RM_UNITARY_OK` | 0 | `ok`: success |
| `RM_UNITARY_INVALID_INPUT` | 1 | `invalid_input`: rejected by the Rust core |
| `RM_UNITARY_NO_VALUE` | 2 | `no_value`: no decomposition or no convergence |
| `RM_UNITARY_NULL_POINTER` | 3 | `null_pointer`: a required pointer is null |
| `RM_UNITARY_PANIC` | 4 | `panic`: caught internal panic, with `std` |
| `RM_UNITARY_UNKNOWN_ERROR` | 5 | `unknown_error`: unrecognized core error variant |

`rm_unitary_error_kind(code)` returns `code & 255`.
`rm_unitary_error_kind_name(code)` returns its static NUL-terminated name
(`unknown` for an unrecognized kind). `rm_unitary_version()` returns the core version
as a static NUL-terminated string. Do not free these strings. These three helpers
have no `detail` argument.

The caller-owned `rm_unitary_error_detail` has size 208 bytes, with these fields in order:

| Field | C type | Byte offset | Meaning |
|---|---|---|---|
| `code` | `int32_t` | 0 | Same encoded status as the return value |
| `set` | `uint32_t` | 4 | Bit mask of available numeric fields |
| `expected` | `uint64_t` | 8 | Expected count |
| `found` | `uint64_t` | 16 | Observed count |
| `index` | `uint64_t` | 24 | Index |
| `expected_value` | `double` | 32 | Expected real value |
| `found_value` | `double` | 40 | Observed real value |
| `field` | `char[32]` | 48 | Core argument name (or C name for a null pointer) |
| `reason` | `char[128]` | 80 | Explanation |

Numeric values are valid only when their corresponding bit is present in `set`:
`RM_UNITARY_DETAIL_EXPECTED` (1), `RM_UNITARY_DETAIL_FOUND` (2),
`RM_UNITARY_DETAIL_INDEX` (4), `RM_UNITARY_DETAIL_EXPECTED_VALUE` (8),
`RM_UNITARY_DETAIL_FOUND_VALUE` (16). Otherwise their fields are zero. The core errors
of this crate hold no number, so `set` is 0 today for every result.

`field` preserves the core argument name; the encoded status identifies the C argument
position, including any inserted lengths. `reason` carries the core text,
`the pointer is null`, or the caught-panic text `the library had an internal error`.
Text is NUL-terminated UTF-8, truncated at a character boundary to fit its array.
On success the entire detail struct is zero. It is filled once after panic catching,
also on errors. Pass `NULL` if details are not needed.

## Outputs, pointers, panics and threads

Required pointers are checked for null first, in C argument order, even for length zero.
Core checks then run in Rust argument order. A null `detail` is allowed and never a
null pointer error; otherwise it must be aligned and writable for one whole struct,
with no overlap with any other argument. The library does not check overlap.
All other non-null pointers must be aligned and valid for their declared input or output
extent. Inputs are copied before outputs. Distinct outputs must not overlap each other.
Result outputs are written only on success and remain unchanged on error;
the optional detail is written on both success and error.

With `std`, internal unwinding panics are caught and returned as kind 4; they do not
unwind across the C boundary. Invalid non-null pointers cannot be caught this way.
Without `std`, the supplied panic handler loops instead of returning a panic code.
There is no stored error state and no last-error accessor. Calls may run concurrently
on any threads. Each call in progress uses its own detail struct and writable outputs;
read-only inputs can be shared.

## Example

Source: [capi/examples/example.c](../capi/examples/example.c) (C99, standard library only).
The gate builds it against both the static and shared host libraries and compares
both outputs with this block. The final line demonstrates the invalid dimension `d = 17`.

<!-- expected output of capi/examples/example.c -->
```text
rx: 0.96891242171064473 0 0 -0.24740395925452294
weyl: 0.29999999999999993 0.20000000000000001 0.09999999999999995
kak: -2.5589592874528697e-20 0.29999999999999993 0.20000000000000001 0.09999999999999995
process fidelity: 0.88132906917870368
weyl f32: 0.299999982 0.200000003 0.0999999791
error: 257 1 1 invalid_input d must be in 1 ..= MAX_DIM
```

## Additional binding exports

Both precisions use the same pointer, output and detail rules above.
Boolean results use `int32_t` (0 or 1); four-value arrays need four writable scalars.

| Module | Function | Inputs | Output |
|---|---|---|---|
| euler_zxz | `xyx_angles` | `u: Mat2` | `EulerAngles` |
| euler_zxz | `xzx_angles` | `u: Mat2` | `EulerAngles` |
| euler_zxz | `yzy_angles` | `u: Mat2` | `EulerAngles` |
| euler_zyz | `zsx_angles` | `u: Mat2` | `Out4` |
| euler_zyz | `psx_angles` | `u: Mat2` | `Out4` |
| gates | `rxx` | `theta: T` | `Mat4` |
| gates | `ryy` | `theta: T` | `Mat4` |
| gates | `rzz` | `theta: T` | `Mat4` |
| gates | `cphase` | `phi: T` | `Mat4` |
| gates | `fsim` | `theta: T, phi: T` | `Mat4` |
| gates | `controlled` | `u: Mat2` | `Mat4` |
| invariants | `entangling_power_from_weyl` | `c: In3` | `T` |
| invariants | `entangling_power` | `u: Mat4` | `T` |
| invariants | `locally_equivalent` | `u: Mat4, v: Mat4, tol: T` | `Bool` |
| local | `operator_schmidt_from_weyl` | `c: In3` | `Out4` |
| local | `operator_entanglement_from_weyl` | `c: In3` | `T` |
| local | `operator_entanglement` | `u: Mat4` | `T` |

The appended exports also include `diamond_distance_from_phases(phases, phases_len)`,
`diamond_distance_one_qubit(u, v)`, `canonical_overlap(c, e)`,
`canonical_process_fidelity(c, e)`, `canonical_average_gate_infidelity(c, e)`,
`three_cnot_angles(c)`, `three_cnot_circuit(angles)`, `synthesize(u)`,
`mirror_weyl_coordinates(u)`, `mirror_from_weyl(c)`, `cnot_count_from_weyl(c, tol)`,
`cnot_count(u, tol)` and `is_perfect_entangler(c)`, each with an `_f32` twin.
The phases slice contains 1 to 16 real scalars; its length is a `size_t`.
CNOT counts write `uint32_t`; the entangler predicate writes `int32_t` (0 or 1).
Canonical overlap writes `rm_unitary_complex`; all other result layouts follow Rust.
