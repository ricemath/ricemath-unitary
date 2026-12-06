# Excel XLL

## Status

The native XLL supports **64-bit Excel for Windows only**. It is not published.
It is not signed and will never be code-signed (owner decision D55, 2026-12-02).
The build has no signing step or certificate placeholder.

## Which route

Use the Office.js add-in where that route is available: Excel on the web, Mac and
Windows. Use the XLL for Windows desktop Excel without a web server; it is the
route intended to be faster on large sheets. Both routes use the same
`UNITARY.<ID>` names, so load only one at a time.

## Functions

All XLL calculations use `double` (f64). Angles, phases, coordinates and angular
tolerances are in radians (rad); matrix entries, invariants, distances, fidelities,
counts and Boolean results are dimensionless. Arguments below are in call order;
Excel's function wizard labels them `x`, `y`, `z`.

- `M2`: a 2-row by 4-column numeric range for a complex 2 by 2 matrix.
- `M4`: a 4-row by 8-column numeric range for a complex 4 by 4 matrix.
- In either matrix range each row contains `re, im` pairs in matrix column order.
  The two-qubit basis index is `2 q0 + q1` (first qubit most significant).
- `c`, `a`, `b`: three-cell coordinate ranges in rad, unless marked as matrices.
  Vectors may be rows or columns; all ranges are flattened in row-major order.
- `u`, `v` in dimension-dependent calls: numeric ranges of `2*d*d` cells, containing
  row-major real/imaginary pairs. `d` is an integer from 1 through 16.
- `tol`: a finite nonnegative tolerance, in rad for CNOT counts and dimensionless
  for the Makhlin-invariant comparison in `LOCALLY_EQUIVALENT`.

Every non-scalar output is a **single row** of numbers, including matrix outputs.
A returned M2 occupies eight cells and M4 occupies 32, in row-major `re, im` order.
Reshape that row into the input layout before passing it to a matrix-taking UDF.
Allow room for the spilled result (or select the result range for array entry in
Excel versions without dynamic arrays).

| Excel name | Arguments (units/layout above) | C function | Result |
|---|---|---|---|
| `UNITARY.WEYL_CHAMBER` | phases: 4 cells (rad) | `rm_unitary_weyl_chamber` | chamber reduction, below |
| `UNITARY.ZXZ_ANGLES` | u: M2 | `rm_unitary_zxz_angles` | theta, phi, lambda, phase (rad) |
| `UNITARY.XYX_ANGLES` | u: M2 | `rm_unitary_xyx_angles` | theta, phi, lambda, phase (rad) |
| `UNITARY.XZX_ANGLES` | u: M2 | `rm_unitary_xzx_angles` | theta, phi, lambda, phase (rad) |
| `UNITARY.YZY_ANGLES` | u: M2 | `rm_unitary_yzy_angles` | theta, phi, lambda, phase (rad) |
| `UNITARY.ZYZ_ANGLES` | u: M2 | `rm_unitary_zyz_angles` | theta, phi, lambda, phase (rad) |
| `UNITARY.U3_ANGLES` | u: M2 | `rm_unitary_u3_angles` | theta, phi, lambda, phase (rad) |
| `UNITARY.ZSX_ANGLES` | u: M2 | `rm_unitary_zsx_angles` | a2, a1, a0, phase (rad) |
| `UNITARY.PSX_ANGLES` | u: M2 | `rm_unitary_psx_angles` | a2, a1, a0, phase (rad) |
| `UNITARY.RX` | theta (rad) | `rm_unitary_rx` | M2 |
| `UNITARY.RY` | theta (rad) | `rm_unitary_ry` | M2 |
| `UNITARY.RZ` | theta (rad) | `rm_unitary_rz` | M2 |
| `UNITARY.U3` | theta, phi, lambda (rad) | `rm_unitary_u3` | M2 |
| `UNITARY.CANONICAL_GATE` | a, b, c (rad) | `rm_unitary_canonical_gate` | M4 |
| `UNITARY.KRON` | a: M2, b: M2 | `rm_unitary_kron` | M4 |
| `UNITARY.RXX` | theta (rad) | `rm_unitary_rxx` | M4 |
| `UNITARY.RYY` | theta (rad) | `rm_unitary_ryy` | M4 |
| `UNITARY.RZZ` | theta (rad) | `rm_unitary_rzz` | M4 |
| `UNITARY.CPHASE` | phi (rad) | `rm_unitary_cphase` | M4 |
| `UNITARY.FSIM` | theta, phi (rad) | `rm_unitary_fsim` | M4 |
| `UNITARY.CONTROLLED` | u: M2 | `rm_unitary_controlled` | M4 |
| `UNITARY.MAKHLIN_INVARIANTS` | u: M4 | `rm_unitary_makhlin_invariants` | re G1, im G1, G2 (dimensionless) |
| `UNITARY.WEYL_COORDINATES` | u: M4 | `rm_unitary_weyl_coordinates` | 3 angles (rad) |
| `UNITARY.MIRROR_WEYL_COORDINATES` | u: M4 | `rm_unitary_mirror_weyl_coordinates` | 3 angles (rad) |
| `UNITARY.MAKHLIN_FROM_WEYL` | c: 3 cells (rad) | `rm_unitary_makhlin_from_weyl` | re G1, im G1, G2 (dimensionless) |
| `UNITARY.THREE_CNOT_ANGLES` | c: 3 cells (rad) | `rm_unitary_three_cnot_angles` | 3 angles (rad) |
| `UNITARY.MIRROR_FROM_WEYL` | c: 3 cells (rad) | `rm_unitary_mirror_from_weyl` | 3 angles (rad) |
| `UNITARY.ENTANGLING_POWER_FROM_WEYL` | c: 3 cells (rad) | `rm_unitary_entangling_power_from_weyl` | scalar |
| `UNITARY.OPERATOR_ENTANGLEMENT_FROM_WEYL` | c: 3 cells (rad) | `rm_unitary_operator_entanglement_from_weyl` | scalar |
| `UNITARY.ENTANGLING_POWER` | u: M4 | `rm_unitary_entangling_power` | scalar |
| `UNITARY.OPERATOR_ENTANGLEMENT` | u: M4 | `rm_unitary_operator_entanglement` | scalar |
| `UNITARY.LOCALLY_EQUIVALENT` | u: M4, v: M4, tol | `rm_unitary_locally_equivalent` | 0 or 1 |
| `UNITARY.KRON_FACTOR` | u: M4 (tensor product) | `rm_unitary_kron_factor` | phase (rad), a: M2, b: M2 |
| `UNITARY.OPERATOR_SCHMIDT_FROM_WEYL` | c: 3 cells (rad) | `rm_unitary_operator_schmidt_from_weyl` | 4 Schmidt coefficients |
| `UNITARY.UNITARITY_DEFECT` | d, u: 2*d*d cells | `rm_unitary_unitarity_defect` | scalar |
| `UNITARY.TRACE_OVERLAP` | d, u, v: 2*d*d cells each | `rm_unitary_trace_overlap` | re, im |
| `UNITARY.FROBENIUS_DISTANCE` | d, u, v: 2*d*d cells each | `rm_unitary_frobenius_distance` | scalar |
| `UNITARY.PHASE_INVARIANT_DISTANCE` | d, u, v: 2*d*d cells each | `rm_unitary_phase_invariant_distance` | scalar |
| `UNITARY.PROCESS_FIDELITY` | d, u, v: 2*d*d cells each | `rm_unitary_process_fidelity` | scalar |
| `UNITARY.AVERAGE_GATE_FIDELITY` | d, u, v: 2*d*d cells each | `rm_unitary_average_gate_fidelity` | scalar |
| `UNITARY.AVERAGE_GATE_INFIDELITY` | d, u, v: 2*d*d cells each | `rm_unitary_average_gate_infidelity` | scalar |
| `UNITARY.DIAMOND_DISTANCE_FROM_PHASES` | phases: 1 to 16 cells (rad) | `rm_unitary_diamond_distance_from_phases` | scalar |
| `UNITARY.DIAMOND_DISTANCE_ONE_QUBIT` | u: M2, v: M2 | `rm_unitary_diamond_distance_one_qubit` | scalar |
| `UNITARY.CANONICAL_OVERLAP` | a, b: 3 cells each (rad) | `rm_unitary_canonical_overlap` | re, im |
| `UNITARY.CANONICAL_PROCESS_FIDELITY` | a, b: 3 cells each (rad) | `rm_unitary_canonical_process_fidelity` | scalar |
| `UNITARY.CANONICAL_AVERAGE_GATE_INFIDELITY` | a, b: 3 cells each (rad) | `rm_unitary_canonical_average_gate_infidelity` | scalar |
| `UNITARY.SPECIAL_UNITARY` | u: M4 | `rm_unitary_special_unitary` | M4, phase (rad) |
| `UNITARY.MAGIC_BASIS` | u: M4 | `rm_unitary_magic_basis` | M4 |
| `UNITARY.FROM_MAGIC_BASIS` | u: M4 | `rm_unitary_from_magic_basis` | M4 |
| `UNITARY.SYNTHESIZE` | u: M4 | `rm_unitary_synthesize` | M4 |
| `UNITARY.SYMMETRIC_UNITARY_EIGEN` | m: symmetric unitary M4 | `rm_unitary_symmetric_unitary_eigen` | 4 phases (rad), real O: 16 cells |
| `UNITARY.KAK_DECOMPOSE` | u: M4 | `rm_unitary_kak_decompose` | phase, a0, a1, c, b0, b1 (below) |
| `UNITARY.THREE_CNOT_CIRCUIT` | angles: 3 cells (rad) | `rm_unitary_three_cnot_circuit` | M4 |
| `UNITARY.CNOT_COUNT_FROM_WEYL` | c: 3 cells (rad), tol (rad) | `rm_unitary_cnot_count_from_weyl` | CNOT count: 0 to 3 |
| `UNITARY.CNOT_COUNT` | u: M4, tol (rad) | `rm_unitary_cnot_count` | CNOT count: 0 to 3 |
| `UNITARY.IS_PERFECT_ENTANGLER` | c: 3 cells (rad) | `rm_unitary_is_perfect_entangler` | 0 or 1 |

The C function column names the f64 entry point; output storage and optional error
detail are supplied by the XLL, not worksheet arguments. See [C API](c-api.md) for
struct field meanings. The flattened compound results are:

- Chamber reduction: `theta[4], raw[3], c[3]`, then `count` triples `kind, a, b`,
  then `count` itself. The length is `11 + 3*count`, with at most 10 moves.
- KAK: `phase` (rad), `a0` (8 cells), `a1` (8), `c` (3 rad), `b0` (8), `b1` (8):
  36 cells total. Local factors occupy 17 cells, phase first.
- Symmetric eigen decomposition: four phases followed by the real orthogonal
  matrix O in row-major order; eigenvectors are its columns.
- ZSX and PSX return `a2, a1, a0, phase` (rad). The sequences are
  `exp(i phase) Rz(a2) SX Rz(a1) SX Rz(a0)` and
  `exp(i phase) P(a2) SX P(a1) SX P(a0)` respectively, with
  `P(x) = diag(1, exp(i x))` and `SX = exp(i*pi/4) Rx(pi/2)`.

Chamber move enum numbers are `0 = NONE` (unused), `1 = SHIFT`, `2 = SWAP`,
`3 = FLIP`. Coordinate indices are zero-based; SHIFT changes coordinate `a` by
`b*pi/2`, SWAP exchanges coordinates `a,b`, and FLIP negates both.
The predicate functions return numeric `0` (false) or `1` (true).

## Errors

`#NUM!` means invalid numerical input or no mathematical result: for example,
non-finite values, a wrong range length or matrix shape, nonnumeric range cells,
a matrix outside the required unitarity bound, or a decomposition that does not
exist or does not converge. For required unitary matrices every real and imaginary
component of `U^dagger U - I` must have magnitude at most `2^-10`.

`#VALUE!` means Excel could not coerce a range, or the C layer returned another
error kind (such as an internal panic). Numerical errors return an Excel error
cell rather than a C status number. The ABI constants are `xlerrNum = 36` and
`xlerrValue = 15`; these are not worksheet results to interpret manually.

## Build

Run from the repository root. The XLL gate steps need `x86_64-w64-mingw32-gcc`,
the installed Rust target `x86_64-pc-windows-gnu`, and Wine for runtime checks.
They skip checks whose required tools or target are absent. No Microsoft SDK is
needed. The normal project check is:

```sh
nice -n 10 tools/gate.sh
```

It must exit zero and end with `GATE GREEN`. Its four XLL steps build the C API
static library, cross-build with warnings as errors, lint, and run the UDF harness.
The build output is `target/xll/ricemath_unitary.xll`. To reproduce the build steps:

```sh
XLL_TARGET=x86_64-pc-windows-gnu
XLL_CC=x86_64-w64-mingw32-gcc
XLL_LIB="target/$XLL_TARGET/release/libricemath_unitary_capi.a"
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
nice -n 10 cargo build --offline --locked -j 2 --release --target "$XLL_TARGET" -p ricemath-unitary-capi
NATIVE=$(nice -n 10 cargo rustc --offline --locked -j 2 --release --target "$XLL_TARGET" -p ricemath-unitary-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p' | tail -1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
mkdir -p target/xll
nice -n 10 "$XLL_CC" $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_unitary.xll
nice -n 10 "$XLL_CC" $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
```

## Install and unblock (owner steps)

1. Obtain the built XLL and copy it to a trusted folder that you control on Windows.
2. For a downloaded file, right-click `ricemath_unitary.xll`, choose **Properties**,
   tick **Unblock**, then **Apply** and **OK**, before adding it to Excel.
   If no Unblock checkbox is present, there is no downloaded-file block to remove there.
3. In 64-bit desktop Excel open **File > Options > Add-ins**. In **Manage** choose
   **Excel Add-ins**, click **Go**, then **Browse**, select the XLL and enable it.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. The XLL is never
   signed (D55). Follow the owner's security policy; an enforced policy can prevent
   loading it. A trusted folder and Unblock do not override an enforced policy.
5. Load only this XLL or the Office.js route at a time because the names overlap.
   Try `=UNITARY.RX(0.5)` and allow eight columns for its result.

## The declarations

[excel-xll/src/xll_abi.h](../excel-xll/src/xll_abi.h) contains our own interface
text for the public Excel callback and XLOPER12 layout. No Microsoft SDK file is
in this tree, fetched by the build, or required for it. These declarations are
covered by the repository's `MIT OR Apache-2.0` licence; no Microsoft SDK code is
included. This guide adds no external source citation.

Compile-time size checks pin 8-byte pointers, `xltype` at byte offset 24 and
`sizeof(XLOPER12) == 32`. The 24-byte union and 8-byte alignment leave four tail
padding bytes after the type field. The local declarations cover only the ABI
members and constants used by this XLL, not the complete Excel SDK.

## Lint and tests

The gcc flags above include `-std=c11`, `-Werror` and `-fanalyzer`. The gate also
runs clang-tidy with `excel-xll/.clang-tidy` and cppcheck with `--platform=win64`,
`--enable=warning,style,performance,portability`, `--error-exitcode=1`,
`--inline-suppr` and `--std=c11`, when those tools are installed. Both inspect the
XLL and harness; the replay helpers and the guide checks share the harness
translation unit.
A justified exception uses `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>` on the smallest applicable location.

The harness supplies the Excel callback host, checks registration and result
shapes, compares direct C results bit for bit, exercises errors, and replays all
f64 fixture rows. It also checks that this function table names every registered
Excel id exactly once and compares the example block below with exported UDF
results. A mismatch reports the first differing document line, expected and actual.
A missing guide fails the check. Run the same runtime step from the repository root:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-unitary-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" nice -n 10 wine target/xll/harness.exe target/xll/ricemath_unitary.xll target/xll/fixture_results.tsv tests/fixtures
```

The isolated Wine prefix is `target/xll/wine`. The DLL overrides disable
`mscoree` and `mshtml` loading; Wine uses no installed Excel. This checks the
callback protocol and UDFs, while installation in desktop Excel remains an owner step.

## Example

[excel-xll/tests/harness.c](../excel-xll/tests/harness.c) calls three exported UDFs
from the gates, invariants and fidelity modules, then demonstrates an invalid
angle. Numeric values are printed with 12 significant digits (`%.12g`).
Here `c = [0.3, 0.2, 0.1]` and `d = [0.2, 0.1, 0]`, in radians.
`NaN` is supplied by the C harness to exercise `#NUM!`; it is not an Excel formula
literal. The RX line lists all eight row-major real/imaginary cells.

<!-- expected output of the XLL harness example -->
```text
UNITARY.RX(0.5): 0.968912421711 0 0 -0.247403959255 0 -0.247403959255 0.968912421711 0
UNITARY.MAKHLIN_FROM_WEYL(c): 0.553163456426 0.0650916570869 1.98012545783
UNITARY.CANONICAL_PROCESS_FIDELITY(c,d): 0.970397872751
UNITARY.RX(NaN): #NUM!
```
