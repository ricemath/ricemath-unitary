# ricemath-unitary, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-unitary/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-unitary/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-unitary/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-unitary/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-unitary/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-unitary/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-unitary/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#fortran) | [COBOL](https://github.com/ricemath/ricemath-unitary/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-unitary/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-unitary/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-unitary/blob/main/docs/pages/under-construction.md#vb)

Quantum computers do their work with small steps called gates.
A gate is a table of numbers, and a computer program must often build, compare or take apart such tables.
This library does that work for gates on one quantum bit (a qubit) and on two qubits.
Engineers who write control software and compilers for quantum computers use it.
Scientists who test quantum hardware use it too.
Here is one example.
You ask a machine for a gate, and the machine does a slightly different gate.
This library tells you how close the real gate is to the gate that you wanted, as a number between 0 and 1.
It also splits a hard two-qubit gate into simple one-qubit gates and one core part.

This page is for the Excel add-in. It gives each function as a cell formula, such as `=UNITARY.RY(0.5)`.
Two add-ins exist: an Office add-in and a native XLL. See [Install](#install) to choose one.
The page for the XLL is [Excel XLL](https://github.com/ricemath/ricemath-unitary/blob/main/docs/excel-xll.md). It holds the install and technical text of the XLL.

## Install

Nothing is in a package registry: you build the add-in from a checkout of the repository.

Which add-in to choose:

- **Office add-in (this page):** works in Excel on the web, on Mac and on Windows. It runs the library as WebAssembly. It needs a small local web server.
- **XLL add-in:** works in 64-bit Excel for Windows only. It needs no web server and is faster on large sheets. See [Excel XLL](https://github.com/ricemath/ricemath-unitary/blob/main/docs/excel-xll.md).
- Both add-ins use the same `UNITARY.` names, so load only one at a time.

Supported: Excel with CustomFunctionsRuntime and SharedRuntime support, Node 22, and the Rust Wasm target.
There is no import line. After you load the add-in, type a formula such as `=UNITARY.RY(0.5)` in a cell.

### Build and sideload

Owner steps, outside the gate: use an Excel host that supports CustomFunctionsRuntime and SharedRuntime,
Node 22 with type stripping, the Rust Wasm target, and the host TypeScript tools described below.
From the repository root, build the module and add-in:

```sh
cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-unitary-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_unitary_wasm.wasm target/wasm/ricemath_unitary_wasm.wasm
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
node excel/tools/addin.mjs build target/excel/dist
```

The build checks metadata and manifest, compiles TypeScript and copies the wrapper, page, metadata,
manifest and already-built Wasm module. It reports a skip if the module is missing, so confirm that
`target/excel/dist/excel/src/ricemath_unitary_wasm.wasm` exists before sideloading.

Owner steps: serve `target/excel/dist` as the HTTPS document root on `localhost:3000` with a locally
trusted certificate. The manifest's `https://localhost:3000` URLs are sideload placeholders, not a
published service. Keep the output directory layout so the page is at
`https://localhost:3000/excel/src/functions.html` and the metadata at
`https://localhost:3000/excel/generated/functions.json`.
In Excel, choose **Insert > Add-ins > Upload My Add-in**, then select
`target/excel/dist/excel/manifest.xml`. Enter a formula such as `=UNITARY.RY(0.5)` in an empty region.
Certificate setup, HTTPS serving and Excel interaction are owner actions; the gate does not perform them.
The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml` command is an additional
owner check, separate from the gate's offline manifest check. Nothing here publishes the add-in.


## Quick start

This program calls the functions in the way the add-in does. Its output shows five formulas that work and two that give an error cell.
Run it from the repository root. The Install section shows how to build the module.

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_unitary_wasm.wasm
```

The first argument names the module. Five successful formulas cover gates, Euler angles, invariants,
fidelity and diamond distance; two more show error cells. Values use 12 significant digits.
The table joins spill rows with semicolons and cells with commas; Excel itself places them in separate
cells. Formulas use English Excel separators and array constants. Localized Excel may use different
separators. Error cells show the code followed by the hover message.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Result (rows separated by ;)
=UNITARY.RY(0.5) | 0.968912421711, 0.00000000000, -0.247403959255, 0.00000000000; 0.247403959255, 0.00000000000, 0.968912421711, 0.00000000000
=UNITARY.ZYZ_ANGLES(UNITARY.RY(0.5)) | 0.500000000000, 0.00000000000, 0.00000000000, 0.00000000000
=UNITARY.MAKHLIN_FROM_WEYL({0,0,0}) | 1.00000000000; 0.00000000000; 3.00000000000
=UNITARY.PROCESS_FIDELITY(2,UNITARY.RY(0),UNITARY.RY(0.5)) | 0.938791280945
=UNITARY.DIAMOND_DISTANCE_FROM_PHASES({0,0.5}) | 0.494807918509
=UNITARY.UNITARITY_DEFECT(17,{1,0}) | #NUM!: invalid_input (code 1): d: expected integer in 1..16
=UNITARY.ZYZ_ANGLES({1}) | #VALUE!: bad_call (code 100): u: expected square re, im pairs
```

```ts
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/unitary.js";
import { setEngine } from "../src/engine.ts";
import {
  ry,
  zyz_angles,
  makhlin_from_weyl,
  process_fidelity,
  diamond_distance_from_phases,
  unitarity_defect,
} from "../src/functions.ts";

const path = process.argv[2];
if (!path)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>");
setEngine(await load(readFileSync(path)));

type Cell = number | number[][];
function show(formula: string, calculate: () => Cell): void {
  try {
    const result = calculate();
    const value =
      typeof result === "number"
        ? result.toPrecision(12)
        : result
            .map((row): string => row.map((x): string => x.toPrecision(12)).join(", "))
            .join("; ");
    console.log(`${formula} | ${value}`);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}

console.log("Formula | Result (rows separated by ;)");
show("=UNITARY.RY(0.5)", (): Cell => ry(0.5));
show("=UNITARY.ZYZ_ANGLES(UNITARY.RY(0.5))", (): Cell => zyz_angles(ry(0.5)));
show("=UNITARY.MAKHLIN_FROM_WEYL({0,0,0})", (): Cell => makhlin_from_weyl([[0, 0, 0]]));
show("=UNITARY.PROCESS_FIDELITY(2,UNITARY.RY(0),UNITARY.RY(0.5))", (): Cell =>
  process_fidelity(2, ry(0), ry(0.5)),
);
show("=UNITARY.DIAMOND_DISTANCE_FROM_PHASES({0,0.5})", (): Cell =>
  diamond_distance_from_phases([[0, 0.5]]),
);
show("=UNITARY.UNITARITY_DEFECT(17,{1,0})", (): Cell => unitarity_defect(17, [[1, 0]]));
show("=UNITARY.ZYZ_ANGLES({1})", (): Cell => zyz_angles([[1]]));
```

In Excel you type only the formula. For example, `=UNITARY.UNITARITY_DEFECT(17,{1,0})` shows `#NUM!`, because 17 is not a matrix side from 1 to 16.

## Functions

Every Excel name below starts with `UNITARY.`. All calculations use double precision (`f64`);
there is no single precision worksheet variant. All numeric inputs must be finite.
Angles, phases and canonical coordinates are radians. Other inputs and results are dimensionless,
except where stated. A tolerance must be finite and nonnegative. Here `eps = 2^-52`.

A complex matrix uses adjacent real and imaginary cells: each row is
`re(u_i0), im(u_i0), re(u_i1), im(u_i1), ...`.
Thus a one-qubit matrix occupies 2 by 4 cells and a two-qubit matrix 4 by 8 cells.
The two-qubit basis index is `2 q0 + q1`, with the first qubit most significant.
Slice arguments flatten a range row by row, require `d*d` complex entries, and accept integer `d` in `[1,16]`.
A three-coordinate argument contains exactly three numbers; phase lists and other lengths are specified below.
A unitary input may be rounded: each real and imaginary component of `U†U - I` must have magnitude
at most `2^-10`. Decompositions use its unitary polar factor. `UNITARY.UNITARITY_DEFECT` measures the
defect without requiring unitarity.

| Excel name | Arguments, units and ranges | Result |
|---|---|---|
| [`UNITARY.WEYL_CHAMBER`](#unitaryweyl_chamber) | `phases`: Four finite radians, row by row; half sum within 2^-10 of a multiple of pi. | One row: theta (4), raw (3), c (3) in radians, moves (kind, a, b), count. |
| [`UNITARY.ZXZ_ANGLES`](#unitaryzxz_angles) | `u`: Finite 2 by 4 re, im pairs; each component of U dagger U - I at most 2^-10. | One row: theta in [0, pi], phi, lambda, phase in (-pi, pi], radians. |
| [`UNITARY.XYX_ANGLES`](#unitaryxyx_angles) | `u`: Finite 2 by 4 re, im pairs; each component of U dagger U - I at most 2^-10. | One row: theta in [0, pi], phi, lambda, phase in (-pi, pi], radians. |
| [`UNITARY.XZX_ANGLES`](#unitaryxzx_angles) | `u`: Finite 2 by 4 re, im pairs; each component of U dagger U - I at most 2^-10. | One row: theta in [0, pi], phi, lambda, phase in (-pi, pi], radians. |
| [`UNITARY.YZY_ANGLES`](#unitaryyzy_angles) | `u`: Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10. | One row: theta [0, pi], phi, lambda, phase (-pi, pi], radians. |
| [`UNITARY.ZYZ_ANGLES`](#unitaryzyz_angles) | `u`: Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10. | One row: theta [0, pi], phi, lambda, phase (-pi, pi], radians. |
| [`UNITARY.U3_ANGLES`](#unitaryu3_angles) | `u`: Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10. | One row: theta [0, pi], phi, lambda, phase (-pi, pi], radians. |
| [`UNITARY.ZSX_ANGLES`](#unitaryzsx_angles) | `u`: Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10. | One row: a2, a1, a0, phase in (-pi, pi], radians. |
| [`UNITARY.PSX_ANGLES`](#unitarypsx_angles) | `u`: Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10. | One row: a2, a1, a0, phase in (-pi, pi], radians. |
| [`UNITARY.RX`](#unitaryrx) | `theta`: Finite angle in radians. | Dimensionless matrix, rows of re, im pairs. |
| [`UNITARY.RY`](#unitaryry) | `theta`: Finite angle in radians. | Dimensionless matrix, rows of re, im pairs. |
| [`UNITARY.RZ`](#unitaryrz) | `theta`: Finite angle in radians. | Dimensionless matrix, rows of re, im pairs. |
| [`UNITARY.RXX`](#unitaryrxx) | `theta`: Finite angle in radians. | Dimensionless matrix, rows of re, im pairs. |
| [`UNITARY.RYY`](#unitaryryy) | `theta`: Finite angle in radians. | Dimensionless matrix, rows of re, im pairs. |
| [`UNITARY.RZZ`](#unitaryrzz) | `theta`: Finite angle in radians. | Dimensionless matrix, rows of re, im pairs. |
| [`UNITARY.CPHASE`](#unitarycphase) | `phi`: Finite angle in radians. | Dimensionless matrix, rows of re, im pairs. |
| [`UNITARY.U3`](#unitaryu3) | `theta`: Finite angle in radians; `phi`: Finite angle in radians; `lambda`: Finite angle in radians. | Dimensionless matrix, rows of re, im pairs. |
| [`UNITARY.CANONICAL_GATE`](#unitarycanonical_gate) | `a`: Finite angle in radians; `b`: Finite angle in radians; `c`: Finite angle in radians. | Dimensionless matrix, rows of re, im pairs. |
| [`UNITARY.FSIM`](#unitaryfsim) | `theta`: Finite angle in radians; `phi`: Finite angle in radians. | Dimensionless matrix, rows of re, im pairs. |
| [`UNITARY.KRON`](#unitarykron) | `a`: Finite 2 by 4 re, im pairs; need not be unitary; `b`: Finite 2 by 4 re, im pairs; need not be unitary. | Dimensionless 4 by 8 re, im pairs. |
| [`UNITARY.CONTROLLED`](#unitarycontrolled) | `u`: Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10. | Dimensionless 4 by 8 re, im pairs (diag(I, u)). |
| [`UNITARY.MAKHLIN_INVARIANTS`](#unitarymakhlin_invariants) | `u`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. | Dimensionless column: re G1, im G1, G2. |
| [`UNITARY.MAKHLIN_FROM_WEYL`](#unitarymakhlin_from_weyl) | `c`: Three finite canonical angles in radians, row by row; no chamber restriction. | Dimensionless column: re G1, im G1, G2. |
| [`UNITARY.ENTANGLING_POWER_FROM_WEYL`](#unitaryentangling_power_from_weyl) | `c`: Three finite canonical angles in radians, row by row; no chamber restriction. | Dimensionless scalar, nominal range [0, 2/9]. |
| [`UNITARY.ENTANGLING_POWER`](#unitaryentangling_power) | `u`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. | Dimensionless scalar, nominal range [0, 2/9]. |
| [`UNITARY.OPERATOR_SCHMIDT_FROM_WEYL`](#unitaryoperator_schmidt_from_weyl) | `c`: Three finite canonical angles in radians, row by row; no chamber restriction. | Dimensionless descending column; nonnegative, squared sum one. |
| [`UNITARY.OPERATOR_ENTANGLEMENT_FROM_WEYL`](#unitaryoperator_entanglement_from_weyl) | `c`: Three finite canonical angles in radians, row by row; no chamber restriction. | Dimensionless scalar in [0, 3/4]. |
| [`UNITARY.OPERATOR_ENTANGLEMENT`](#unitaryoperator_entanglement) | `u`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. | Dimensionless scalar in [0, 3/4]. |
| [`UNITARY.LOCALLY_EQUIVALENT`](#unitarylocally_equivalent) | `u`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10; `v`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10; `tol`: Finite nonnegative absolute tolerance on dimensionless invariants. | TRUE or FALSE, dimensionless. |
| [`UNITARY.KRON_FACTOR`](#unitarykron_factor) | `u`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. | One row: phase (radians), a then b (dimensionless row-major re, im pairs). |
| [`UNITARY.UNITARITY_DEFECT`](#unitaryunitarity_defect) | `d`: Integer matrix dimension in [1, 16], dimensionless; `u`: d*d finite complex entries as re, im pairs, row by row; unitarity not required. | Dimensionless scalar. |
| [`UNITARY.TRACE_OVERLAP`](#unitarytrace_overlap) | `d`: Integer matrix dimension in [1, 16], dimensionless; `u`: d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10; `v`: d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10. | One row: real, imaginary, dimensionless. |
| [`UNITARY.FROBENIUS_DISTANCE`](#unitaryfrobenius_distance) | `d`: Integer matrix dimension in [1, 16], dimensionless; `u`: d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10; `v`: d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10. | Dimensionless scalar. |
| [`UNITARY.PHASE_INVARIANT_DISTANCE`](#unitaryphase_invariant_distance) | `d`: Integer matrix dimension in [1, 16], dimensionless; `u`: d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10; `v`: d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10. | Dimensionless scalar. |
| [`UNITARY.PROCESS_FIDELITY`](#unitaryprocess_fidelity) | `d`: Integer matrix dimension in [1, 16], dimensionless; `u`: d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10; `v`: d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10. | Dimensionless scalar. |
| [`UNITARY.AVERAGE_GATE_FIDELITY`](#unitaryaverage_gate_fidelity) | `d`: Integer matrix dimension in [1, 16], dimensionless; `u`: d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10; `v`: d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10. | Dimensionless scalar. |
| [`UNITARY.AVERAGE_GATE_INFIDELITY`](#unitaryaverage_gate_infidelity) | `d`: Integer matrix dimension in [1, 16], dimensionless; `u`: d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10; `v`: d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10. | Dimensionless scalar. |
| [`UNITARY.DIAMOND_DISTANCE_FROM_PHASES`](#unitarydiamond_distance_from_phases) | `phases`: 1 to 16 finite eigenphases in radians, row by row. | Dimensionless scalar in [0, 2]. |
| [`UNITARY.DIAMOND_DISTANCE_ONE_QUBIT`](#unitarydiamond_distance_one_qubit) | `u`: Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10; `v`: Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10. | Dimensionless scalar in [0, 2]. |
| [`UNITARY.CANONICAL_OVERLAP`](#unitarycanonical_overlap) | `c`: Three finite angles in radians, row by row; no chamber restriction; `e`: Three finite angles in radians, row by row; no chamber restriction. | One row: real, imaginary, dimensionless. |
| [`UNITARY.CANONICAL_PROCESS_FIDELITY`](#unitarycanonical_process_fidelity) | `c`: Three finite angles in radians, row by row; no chamber restriction; `e`: Three finite angles in radians, row by row; no chamber restriction. | Dimensionless scalar in [0, 1]. |
| [`UNITARY.CANONICAL_AVERAGE_GATE_INFIDELITY`](#unitarycanonical_average_gate_infidelity) | `c`: Three finite angles in radians, row by row; no chamber restriction; `e`: Three finite angles in radians, row by row; no chamber restriction. | Dimensionless scalar in [0, 4/5]. |
| [`UNITARY.SPECIAL_UNITARY`](#unitaryspecial_unitary) | `u`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. | One row: x (dimensionless row-major re, im pairs), g in [-pi/4, pi/4] radians. |
| [`UNITARY.MAGIC_BASIS`](#unitarymagic_basis) | `u`: Finite 4 by 8 re, im pairs; unitarity not required. | Dimensionless matrix as rows of re, im pairs. |
| [`UNITARY.FROM_MAGIC_BASIS`](#unitaryfrom_magic_basis) | `y`: Finite 4 by 8 re, im pairs; unitarity not required. | Dimensionless matrix as rows of re, im pairs. |
| [`UNITARY.SYMMETRIC_UNITARY_EIGEN`](#unitarysymmetric_unitary_eigen) | `m`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. Componentwise asymmetry at most 2^-10. | One row: phases (4 radians in [-pi, pi]), o (16 dimensionless row-major entries). |
| [`UNITARY.KAK_DECOMPOSE`](#unitarykak_decompose) | `u`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. | One row: phase, a0, a1, c, b0, b1; phase and c radians, matrices row-major re, im pairs, dimensionless. |
| [`UNITARY.SYNTHESIZE`](#unitarysynthesize) | `u`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. | Dimensionless matrix as rows of re, im pairs. Includes the fixed phase exp(-i pi/4). |
| [`UNITARY.WEYL_COORDINATES`](#unitaryweyl_coordinates) | `u`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. | Column of three radians: pi/4 >= c0 >= c1 >= \|c2\|. |
| [`UNITARY.MIRROR_WEYL_COORDINATES`](#unitarymirror_weyl_coordinates) | `u`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. | Column of three radians: pi/4 >= c0 >= c1 >= \|c2\|. |
| [`UNITARY.THREE_CNOT_ANGLES`](#unitarythree_cnot_angles) | `c`: Three finite angles in radians, row by row; no chamber restriction. | Column of three circuit angles in radians. |
| [`UNITARY.THREE_CNOT_CIRCUIT`](#unitarythree_cnot_circuit) | `angles`: Three finite angles in radians, row by row; no chamber restriction. | Dimensionless matrix as rows of re, im pairs. |
| [`UNITARY.MIRROR_FROM_WEYL`](#unitarymirror_from_weyl) | `c`: Three finite radians, row by row; pi/4 >= c0 >= c1 >= \|c2\| within 4096 eps. | Column of three Weyl coordinates in radians. |
| [`UNITARY.CNOT_COUNT_FROM_WEYL`](#unitarycnot_count_from_weyl) | `c`: Three finite radians, row by row; pi/4 >= c0 >= c1 >= \|c2\| within 4096 eps; `tol`: Finite nonnegative absolute coordinate tolerance in radians. | Dimensionless integer in [0, 3]. |
| [`UNITARY.CNOT_COUNT`](#unitarycnot_count) | `u`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10; `tol`: Finite nonnegative absolute coordinate tolerance in radians. | Dimensionless integer in [0, 3]. |
| [`UNITARY.IS_PERFECT_ENTANGLER`](#unitaryis_perfect_entangler) | `c`: Three finite radians, row by row; pi/4 >= c0 >= c1 >= \|c2\| within 4096 eps. | TRUE or FALSE, dimensionless. |

### `UNITARY.WEYL_CHAMBER`

- **In plain words:** Moves four phases into the Weyl chamber and gives the three coordinates of the gate. You need it when you already have the phases and want the coordinates.

- **Call:** `=UNITARY.WEYL_CHAMBER(phases)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `phases` | range of numbers | radians | The eigenphases. | Four finite radians, row by row; half sum within 2^-10 of a multiple of pi. |

- **Result:** One row: theta (4), raw (3), c (3) in radians, moves (kind, a, b), count. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: the half sum of the phases is not near a multiple of pi. Correct the phases.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.WEYL_CHAMBER({0.1,0.2,0.3,-0.6}) | 0.0500000000000, 0.100000000000, 0.150000000000, -0.300000000000, 0.0750000000000, -0.100000000000, -0.125000000000, 0.125000000000, 0.100000000000, 0.0750000000000, 2.00000000000, 0.00000000000, 1.00000000000, 2.00000000000, 1.00000000000, 2.00000000000, 2.00000000000, 0.00000000000, 1.00000000000, 3.00000000000, 0.00000000000, 2.00000000000, 3.00000000000, 1.00000000000, 2.00000000000, 5.00000000000
```

- **Method:** It applies a short list of steps that fold the point into the chamber.

### `UNITARY.ZXZ_ANGLES`

- **In plain words:** Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. You need it when a machine can do only these turns.

- **Call:** `=UNITARY.ZXZ_ANGLES(u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | range, 2 by 4 cells | none | The gate matrix. | Finite 2 by 4 re, im pairs; each component of U dagger U - I at most 2^-10. |

- **Result:** One row: theta in [0, pi], phi, lambda, phase in (-pi, pi], radians. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.ZXZ_ANGLES(UNITARY.RY(0.5)) | 0.500000000000, 1.57079632679, -1.57079632679, 0.00000000000
```

- **Method:** It uses the Z-Y-Z split and moves the axis of the middle turn from Y to X.

### `UNITARY.XYX_ANGLES`

- **In plain words:** Extracts an X-Y-X rotation sequence and global phase. Use it in a cell formula.

- **Call:** `=UNITARY.XYX_ANGLES(u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | range, 2 by 4 cells | none | The gate matrix. | Finite 2 by 4 re, im pairs; each component of U dagger U - I at most 2^-10. |

- **Result:** One row: theta in [0, pi], phi, lambda, phase in (-pi, pi], radians. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.XYX_ANGLES(UNITARY.RY(0.5)) | 0.500000000000, 0.00000000000, 0.00000000000, 0.00000000000
```

- **Method:** Extracts an X-Y-X rotation sequence and global phase; the Rust core does the work.

### `UNITARY.XZX_ANGLES`

- **In plain words:** Extracts an X-Z-X rotation sequence and global phase. Use it in a cell formula.

- **Call:** `=UNITARY.XZX_ANGLES(u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | range, 2 by 4 cells | none | The gate matrix. | Finite 2 by 4 re, im pairs; each component of U dagger U - I at most 2^-10. |

- **Result:** One row: theta in [0, pi], phi, lambda, phase in (-pi, pi], radians. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.XZX_ANGLES(UNITARY.RY(0.5)) | 0.500000000000, -1.57079632679, 1.57079632679, 0.00000000000
```

- **Method:** Extracts an X-Z-X rotation sequence and global phase; the Rust core does the work.

### `UNITARY.YZY_ANGLES`

- **In plain words:** Extracts YZY angles and global phase. Use it in a cell formula.

- **Call:** `=UNITARY.YZY_ANGLES(u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | range, 2 by 4 cells | none | The gate matrix. | Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10. |

- **Result:** One row: theta [0, pi], phi, lambda, phase (-pi, pi], radians. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.YZY_ANGLES(UNITARY.RY(0.5)) | 0.00000000000, 0.250000000000, 0.250000000000, 0.00000000000
```

- **Method:** Extracts YZY angles and global phase; the Rust core does the work.

### `UNITARY.ZYZ_ANGLES`

- **In plain words:** Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. You need it when a machine can do only these turns.

- **Call:** `=UNITARY.ZYZ_ANGLES(u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | range, 2 by 4 cells | none | The gate matrix. | Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10. |

- **Result:** One row: theta [0, pi], phi, lambda, phase (-pi, pi], radians. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.ZYZ_ANGLES(UNITARY.RY(0.5)) | 0.500000000000, 0.00000000000, 0.00000000000, 0.00000000000
```

- **Method:** It removes the global phase with the determinant and reads the angles from the entries.

### `UNITARY.U3_ANGLES`

- **In plain words:** Gives the three angles that you need for the `u3` gate to make the same gate. You need it when a machine takes gates as `u3`.

- **Call:** `=UNITARY.U3_ANGLES(u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | range, 2 by 4 cells | none | The gate matrix. | Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10. |

- **Result:** One row: theta [0, pi], phi, lambda, phase (-pi, pi], radians. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.U3_ANGLES(UNITARY.RY(0.5)) | 0.500000000000, 0.00000000000, 0.00000000000, 0.00000000000
```

- **Method:** It takes the Z-Y-Z angles and moves a part of the phase into the global phase.

### `UNITARY.ZSX_ANGLES`

- **In plain words:** Extracts the ZSX sequence and global phase. Use it in a cell formula.

- **Call:** `=UNITARY.ZSX_ANGLES(u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | range, 2 by 4 cells | none | The gate matrix. | Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10. |

- **Result:** One row: a2, a1, a0, phase in (-pi, pi], radians. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.ZSX_ANGLES(UNITARY.RY(0.5)) | 3.14159265359, -2.64159265359, 0.00000000000, -1.57079632679
```

- **Method:** Extracts the ZSX sequence and global phase; the Rust core does the work.

### `UNITARY.PSX_ANGLES`

- **In plain words:** Extracts the PSX sequence and global phase. Use it in a cell formula.

- **Call:** `=UNITARY.PSX_ANGLES(u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | range, 2 by 4 cells | none | The gate matrix. | Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10. |

- **Result:** One row: a2, a1, a0, phase in (-pi, pi], radians. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.PSX_ANGLES(UNITARY.RY(0.5)) | 3.14159265359, -2.64159265359, 0.00000000000, -1.82079632679
```

- **Method:** Extracts the PSX sequence and global phase; the Rust core does the work.

### `UNITARY.RX`

- **In plain words:** Builds the gate that turns one qubit about the X axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `=UNITARY.RX(theta)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | number | radians | The angle. | Finite angle in radians. |

- **Result:** Dimensionless matrix, rows of re, im pairs. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.RX(0.5) | 0.968912421711, 0.00000000000, 0.00000000000, -0.247403959255; 0.00000000000, -0.247403959255, 0.968912421711, 0.00000000000
```

- **Method:** It forms cos(theta/2) and sin(theta/2) and puts them in the matrix of the X turn.

### `UNITARY.RY`

- **In plain words:** Builds the gate that turns one qubit about the Y axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `=UNITARY.RY(theta)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | number | radians | The angle. | Finite angle in radians. |

- **Result:** Dimensionless matrix, rows of re, im pairs. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.RY(0.5) | 0.968912421711, 0.00000000000, -0.247403959255, 0.00000000000; 0.247403959255, 0.00000000000, 0.968912421711, 0.00000000000
```

- **Method:** It forms cos(theta/2) and sin(theta/2) and puts them in the matrix of the Y turn.

### `UNITARY.RZ`

- **In plain words:** Builds the gate that turns one qubit about the Z axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `=UNITARY.RZ(theta)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | number | radians | The angle. | Finite angle in radians. |

- **Result:** Dimensionless matrix, rows of re, im pairs. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.RZ(0.5) | 0.968912421711, -0.247403959255, 0.00000000000, 0.00000000000; 0.00000000000, 0.00000000000, 0.968912421711, 0.247403959255
```

- **Method:** It forms cos(theta/2) and sin(theta/2) and puts them on the diagonal as a phase pair.

### `UNITARY.RXX`

- **In plain words:** Constructs the RXX gate. Use it in a cell formula.

- **Call:** `=UNITARY.RXX(theta)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | number | radians | The angle. | Finite angle in radians. |

- **Result:** Dimensionless matrix, rows of re, im pairs. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.RXX(0.5) | 0.968912421711, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, -0.247403959255; 0.00000000000, 0.00000000000, 0.968912421711, 0.00000000000, 0.00000000000, -0.247403959255, 0.00000000000, 0.00000000000; 0.00000000000, 0.00000000000, 0.00000000000, -0.247403959255, 0.968912421711, 0.00000000000, 0.00000000000, 0.00000000000; 0.00000000000, -0.247403959255, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.968912421711, 0.00000000000
```

- **Method:** Constructs the RXX gate; the Rust core does the work.

### `UNITARY.RYY`

- **In plain words:** Constructs the RYY gate. Use it in a cell formula.

- **Call:** `=UNITARY.RYY(theta)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | number | radians | The angle. | Finite angle in radians. |

- **Result:** Dimensionless matrix, rows of re, im pairs. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.RYY(0.5) | 0.968912421711, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.247403959255; 0.00000000000, 0.00000000000, 0.968912421711, 0.00000000000, 0.00000000000, -0.247403959255, 0.00000000000, 0.00000000000; 0.00000000000, 0.00000000000, 0.00000000000, -0.247403959255, 0.968912421711, 0.00000000000, 0.00000000000, 0.00000000000; 0.00000000000, 0.247403959255, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.968912421711, 0.00000000000
```

- **Method:** Constructs the RYY gate; the Rust core does the work.

### `UNITARY.RZZ`

- **In plain words:** Constructs the RZZ gate. Use it in a cell formula.

- **Call:** `=UNITARY.RZZ(theta)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | number | radians | The angle. | Finite angle in radians. |

- **Result:** Dimensionless matrix, rows of re, im pairs. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.RZZ(0.5) | 0.968912421711, -0.247403959255, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000; 0.00000000000, 0.00000000000, 0.968912421711, 0.247403959255, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000; 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.968912421711, 0.247403959255, 0.00000000000, 0.00000000000; 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.968912421711, -0.247403959255
```

- **Method:** Constructs the RZZ gate; the Rust core does the work.

### `UNITARY.CPHASE`

- **In plain words:** Constructs the CPHASE gate. Use it in a cell formula.

- **Call:** `=UNITARY.CPHASE(phi)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `phi` | number | radians | The angle. | Finite angle in radians. |

- **Result:** Dimensionless matrix, rows of re, im pairs. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.CPHASE(0.5) | 1.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000; 0.00000000000, 0.00000000000, 1.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000; 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 1.00000000000, 0.00000000000, 0.00000000000, 0.00000000000; 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.877582561890, 0.479425538604
```

- **Method:** Constructs the CPHASE gate; the Rust core does the work.

### `UNITARY.U3`

- **In plain words:** Builds any one-qubit gate from three angles. You need it when a machine takes gates in the form of three angles.

- **Call:** `=UNITARY.U3(theta, phi, lambda)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | number | radians | The polar angle. | Finite angle in radians. |
  | `phi` | number | radians | The first phase angle. | Finite angle in radians. |
  | `lambda` | number | radians | The third angle. | Finite angle in radians. |

- **Result:** Dimensionless matrix, rows of re, im pairs. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.U3(0.5,0.2,0.1) | 0.968912421711, 0.00000000000, -0.246167969965, -0.0246991825443; 0.242472351691, 0.0491515790211, 0.925637391227, 0.286333199101
```

- **Method:** It writes the standard three-angle matrix with cos(theta/2), sin(theta/2) and the two phases.

### `UNITARY.CANONICAL_GATE`

- **In plain words:** Builds the core part of a two-qubit gate from three numbers. You need it to make a test gate, or to put back the core part after a KAK decomposition.

- **Call:** `=UNITARY.CANONICAL_GATE(a, b, c)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | number | radians | The first canonical angle. | Finite angle in radians. |
  | `b` | number | radians | The second canonical angle. | Finite angle in radians. |
  | `c` | number | radians | The three Weyl coordinates. | Finite angle in radians. |

- **Result:** Dimensionless matrix, rows of re, im pairs. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.CANONICAL_GATE(0.3,0.2,0.1) | 0.990033288921, 0.0993346653975, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, -0.00996671107938, 0.0993346653975; 0.00000000000, 0.00000000000, 0.873198304456, -0.0876120655432, 0.0478626895466, 0.477030407852, 0.00000000000, 0.00000000000; 0.00000000000, 0.00000000000, 0.0478626895466, 0.477030407852, 0.873198304456, -0.0876120655432, 0.00000000000, 0.00000000000; -0.00996671107938, 0.0993346653975, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.990033288921, 0.0993346653975
```

- **Method:** It writes the matrix of exp(i (a XX + b YY + c ZZ)) in closed form.

### `UNITARY.FSIM`

- **In plain words:** Constructs the fsim gate. Use it in a cell formula.

- **Call:** `=UNITARY.FSIM(theta, phi)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | number | radians | The swap angle. | Finite angle in radians. |
  | `phi` | number | radians | The phase of the 11 state. | Finite angle in radians. |

- **Result:** Dimensionless matrix, rows of re, im pairs. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.FSIM(0.5,0.2) | 1.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000; 0.00000000000, 0.00000000000, 0.877582561890, 0.00000000000, 0.00000000000, -0.479425538604, 0.00000000000, 0.00000000000; 0.00000000000, 0.00000000000, 0.00000000000, -0.479425538604, 0.877582561890, 0.00000000000, 0.00000000000, 0.00000000000; 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.980066577841, -0.198669330795
```

- **Method:** Constructs the fsim gate; the Rust core does the work.

### `UNITARY.KRON`

- **In plain words:** Puts two one-qubit gates side by side and gives one two-qubit gate. You need it when two gates act at the same time on two different qubits.

- **Call:** `=UNITARY.KRON(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | range, 2 by 4 cells | none | The first one-qubit gate. | Finite 2 by 4 re, im pairs; need not be unitary. |
  | `b` | range, 2 by 4 cells | none | The second one-qubit gate. | Finite 2 by 4 re, im pairs; need not be unitary. |

- **Result:** Dimensionless 4 by 8 re, im pairs.
- **Errors:**
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.KRON(UNITARY.RX(0.5),UNITARY.RY(0.3)) | 0.958032579640, 0.00000000000, -0.144792462831, 0.00000000000, 0.00000000000, -0.244625879478, 0.00000000000, 0.0369715856376; 0.144792462831, 0.00000000000, 0.958032579640, 0.00000000000, 0.00000000000, -0.0369715856376, 0.00000000000, -0.244625879478; 0.00000000000, -0.244625879478, 0.00000000000, 0.0369715856376, 0.958032579640, 0.00000000000, -0.144792462831, 0.00000000000; 0.00000000000, -0.0369715856376, 0.00000000000, -0.244625879478, 0.144792462831, 0.00000000000, 0.958032579640, 0.00000000000
```

- **Method:** It multiplies each entry of `a` by the whole matrix `b`.

### `UNITARY.CONTROLLED`

- **In plain words:** Constructs diag(I, u), with qubit zero as control. Use it in a cell formula.

- **Call:** `=UNITARY.CONTROLLED(u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | range, 2 by 4 cells | none | The gate matrix. | Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10. |

- **Result:** Dimensionless 4 by 8 re, im pairs (diag(I, u)).
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.CONTROLLED(UNITARY.RY(0.5)) | 1.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000; 0.00000000000, 0.00000000000, 1.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000; 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.968912421711, 0.00000000000, -0.247403959255, 0.00000000000; 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.247403959255, 0.00000000000, 0.968912421711, 0.00000000000
```

- **Method:** Constructs diag(I, u), with qubit zero as control; the Rust core does the work.

### `UNITARY.MAKHLIN_INVARIANTS`

- **In plain words:** Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference. You need it to test if two two-qubit gates are of the same kind.

- **Call:** `=UNITARY.MAKHLIN_INVARIANTS(u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | range, 4 by 8 cells | none | The gate matrix. | Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. |

- **Result:** Dimensionless column: re G1, im G1, G2. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.MAKHLIN_INVARIANTS(UNITARY.CANONICAL_GATE(0.3,0.2,0.1)) | 0.553163456426; 0.0650916570869; 1.98012545783
```

- **Method:** It forms the matrix in the magic basis and takes two traces of its symmetric product.

### `UNITARY.MAKHLIN_FROM_WEYL`

- **In plain words:** Turns the three Weyl coordinates of a gate into its three Makhlin numbers. You need it when you have the coordinates and not the matrix.

- **Call:** `=UNITARY.MAKHLIN_FROM_WEYL(c)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | range of numbers | radians | The three Weyl coordinates. | Three finite canonical angles in radians, row by row; no chamber restriction. |

- **Result:** Dimensionless column: re G1, im G1, G2. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.MAKHLIN_FROM_WEYL({0.3,0.2,0.1}) | 0.553163456426; 0.0650916570869; 1.98012545783
```

- **Method:** It puts the coordinates in the closed formulas for G1 and G2.

### `UNITARY.ENTANGLING_POWER_FROM_WEYL`

- **In plain words:** Computes entangling power from canonical angles. Use it in a cell formula.

- **Call:** `=UNITARY.ENTANGLING_POWER_FROM_WEYL(c)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | range of numbers | radians | The three Weyl coordinates. | Three finite canonical angles in radians, row by row; no chamber restriction. |

- **Result:** Dimensionless scalar, nominal range [0, 2/9].
- **Errors:**
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.ENTANGLING_POWER_FROM_WEYL({0.3,0.2,0.1}) | 0.0984488863061
```

- **Method:** Computes entangling power from canonical angles; the Rust core does the work.

### `UNITARY.ENTANGLING_POWER`

- **In plain words:** Computes entangling power. Use it in a cell formula.

- **Call:** `=UNITARY.ENTANGLING_POWER(u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | range, 4 by 8 cells | none | The gate matrix. | Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. |

- **Result:** Dimensionless scalar, nominal range [0, 2/9].
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.ENTANGLING_POWER(UNITARY.CANONICAL_GATE(0.3,0.2,0.1)) | 0.0984488863061
```

- **Method:** Computes entangling power; the Rust core does the work.

### `UNITARY.OPERATOR_SCHMIDT_FROM_WEYL`

- **In plain words:** Computes normalized operator Schmidt coefficients. Use it in a cell formula.

- **Call:** `=UNITARY.OPERATOR_SCHMIDT_FROM_WEYL(c)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | range of numbers | radians | The three Weyl coordinates. | Three finite canonical angles in radians, row by row; no chamber restriction. |

- **Result:** Dimensionless descending column; nonnegative, squared sum one. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.OPERATOR_SCHMIDT_FROM_WEYL({0.3,0.2,0.1}) | 0.931634234813; 0.288804779586; 0.191048628263; 0.110226464386
```

- **Method:** Computes normalized operator Schmidt coefficients; the Rust core does the work.

### `UNITARY.OPERATOR_ENTANGLEMENT_FROM_WEYL`

- **In plain words:** Computes operator linear entropy from canonical angles. Use it in a cell formula.

- **Call:** `=UNITARY.OPERATOR_ENTANGLEMENT_FROM_WEYL(c)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | range of numbers | radians | The three Weyl coordinates. | Three finite canonical angles in radians, row by row; no chamber restriction. |

- **Result:** Dimensionless scalar in [0, 3/4].
- **Errors:**
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.OPERATOR_ENTANGLEMENT_FROM_WEYL({0.3,0.2,0.1}) | 0.238239314866
```

- **Method:** Computes operator linear entropy from canonical angles; the Rust core does the work.

### `UNITARY.OPERATOR_ENTANGLEMENT`

- **In plain words:** Computes operator linear entropy of the unitary polar factor. Use it in a cell formula.

- **Call:** `=UNITARY.OPERATOR_ENTANGLEMENT(u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | range, 4 by 8 cells | none | The gate matrix. | Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. |

- **Result:** Dimensionless scalar in [0, 3/4].
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.OPERATOR_ENTANGLEMENT(UNITARY.CANONICAL_GATE(0.3,0.2,0.1)) | 0.238239314866
```

- **Method:** Computes operator linear entropy of the unitary polar factor; the Rust core does the work.

### `UNITARY.LOCALLY_EQUIVALENT`

- **In plain words:** Compares Makhlin invariants up to the absolute tolerance. Use it in a cell formula.

- **Call:** `=UNITARY.LOCALLY_EQUIVALENT(u, v, tol)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | range, 4 by 8 cells | none | The gate matrix. | Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. |
  | `v` | range, 4 by 8 cells | none | The second gate matrix. | Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. |
  | `tol` | number | none | The tolerance of the test. | Finite nonnegative absolute tolerance on dimensionless invariants. |

- **Result:** TRUE or FALSE, dimensionless.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: `tol` is negative or not finite. Give a finite number that is not negative.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.LOCALLY_EQUIVALENT(UNITARY.RXX(0.5),UNITARY.RYY(0.5),1E-9) | TRUE
=UNITARY.LOCALLY_EQUIVALENT(UNITARY.RXX(0.5),UNITARY.RXX(0.6),1E-9) | FALSE
```

- **Method:** Compares Makhlin invariants up to the absolute tolerance; the Rust core does the work.

### `UNITARY.KRON_FACTOR`

- **In plain words:** Splits a two-qubit gate that does not entangle into its two one-qubit gates. You need it to find what each qubit does alone.

- **Call:** `=UNITARY.KRON_FACTOR(u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | range, 4 by 8 cells | none | The gate matrix. | Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. |

- **Result:** One row: phase (radians), a then b (dimensionless row-major re, im pairs). It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: the operator is not a product of two one-qubit gates (no value). Give a product operator.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.KRON_FACTOR(UNITARY.KRON(UNITARY.RX(0.5),UNITARY.RY(0.3))) | 0.00000000000, 0.968912421711, 0.00000000000, 0.00000000000, -0.247403959255, 0.00000000000, -0.247403959255, 0.968912421711, 0.00000000000, 0.988771077936, 0.00000000000, -0.149438132474, 0.00000000000, 0.149438132474, 0.00000000000, 0.988771077936, 0.00000000000
=UNITARY.KRON_FACTOR(UNITARY.CANONICAL_GATE(0.3,0.2,0.1)) | #NUM!: no_value (code 2): not a product of one-qubit operators
```

- **Method:** Factors a local two-qubit gate into one-qubit factors; the Rust core does the work.

### `UNITARY.UNITARITY_DEFECT`

- **In plain words:** Tells you how far a matrix is from a valid gate. You need it to see if a matrix is good enough before you use it.

- **Call:** `=UNITARY.UNITARITY_DEFECT(d, u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number | none | The side of each matrix. | Integer matrix dimension in [1, 16], dimensionless. |
  | `u` | range of numbers | none | The gate matrix. | d*d finite complex entries as re, im pairs, row by row; unitarity not required. |

- **Result:** Dimensionless scalar.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: `d` is not an integer from 1 to 16, or the range does not hold d*d entries. Correct `d` or the range.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.UNITARITY_DEFECT(2,UNITARY.RY(0.5)) | 1.11022302463e-16
=UNITARY.UNITARITY_DEFECT(17,{1,0}) | #NUM!: invalid_input (code 1): d: expected integer in 1..16
```

- **Method:** It finds the largest real or imaginary part of the matrix (U-dagger times U) minus the identity.

### `UNITARY.TRACE_OVERLAP`

- **In plain words:** Gives one complex number that tells how much two gates agree. You need it as a base for the other scores.

- **Call:** `=UNITARY.TRACE_OVERLAP(d, u, v)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number | none | The side of each matrix. | Integer matrix dimension in [1, 16], dimensionless. |
  | `u` | range of numbers | none | The gate matrix. | d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10. |
  | `v` | range of numbers | none | The second gate matrix. | d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10. |

- **Result:** One row: real, imaginary, dimensionless. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: `d` is not an integer from 1 to 16, or the range does not hold d*d entries. Correct `d` or the range.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.TRACE_OVERLAP(2,UNITARY.RY(0),UNITARY.RY(0.5)) | 1.93782484342, 0.00000000000
```

- **Method:** It sums the diagonal of (U-dagger times V).

### `UNITARY.FROBENIUS_DISTANCE`

- **In plain words:** Tells you how far apart two gates are, as a plain distance. A global phase counts as a difference. You need it when the phase matters.

- **Call:** `=UNITARY.FROBENIUS_DISTANCE(d, u, v)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number | none | The side of each matrix. | Integer matrix dimension in [1, 16], dimensionless. |
  | `u` | range of numbers | none | The gate matrix. | d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10. |
  | `v` | range of numbers | none | The second gate matrix. | d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10. |

- **Result:** Dimensionless scalar.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: `d` is not an integer from 1 to 16, or the range does not hold d*d entries. Correct `d` or the range.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.FROBENIUS_DISTANCE(2,UNITARY.RY(0),UNITARY.RY(0.5)) | 0.352633397677
```

- **Method:** It takes the square root of the sum of the squared sizes of the entries of U minus V.

### `UNITARY.PHASE_INVARIANT_DISTANCE`

- **In plain words:** Tells you how far apart two gates are, and it ignores the global phase. You need it when two gates that differ only by a global phase are the same for you.

- **Call:** `=UNITARY.PHASE_INVARIANT_DISTANCE(d, u, v)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number | none | The side of each matrix. | Integer matrix dimension in [1, 16], dimensionless. |
  | `u` | range of numbers | none | The gate matrix. | d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10. |
  | `v` | range of numbers | none | The second gate matrix. | d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10. |

- **Result:** Dimensionless scalar.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: `d` is not an integer from 1 to 16, or the range does not hold d*d entries. Correct `d` or the range.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.PHASE_INVARIANT_DISTANCE(2,UNITARY.RY(0),UNITARY.RY(0.5)) | 0.352633397677
```

- **Method:** It computes the square root of 2 times (d minus the size of the trace overlap) in a way that keeps the digits near 0.

### `UNITARY.PROCESS_FIDELITY`

- **In plain words:** Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1. You need it to rate a gate that a machine did.

- **Call:** `=UNITARY.PROCESS_FIDELITY(d, u, v)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number | none | The side of each matrix. | Integer matrix dimension in [1, 16], dimensionless. |
  | `u` | range of numbers | none | The gate matrix. | d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10. |
  | `v` | range of numbers | none | The second gate matrix. | d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10. |

- **Result:** Dimensionless scalar.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: `d` is not an integer from 1 to 16, or the range does not hold d*d entries. Correct `d` or the range.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.PROCESS_FIDELITY(2,UNITARY.RY(0),UNITARY.RY(0.5)) | 0.938791280945
```

- **Method:** It squares the size of the trace overlap and divides by d squared.

### `UNITARY.AVERAGE_GATE_FIDELITY`

- **In plain words:** Gives the average score of a real gate over all input states. You need it when a paper or a machine report uses this score.

- **Call:** `=UNITARY.AVERAGE_GATE_FIDELITY(d, u, v)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number | none | The side of each matrix. | Integer matrix dimension in [1, 16], dimensionless. |
  | `u` | range of numbers | none | The gate matrix. | d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10. |
  | `v` | range of numbers | none | The second gate matrix. | d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10. |

- **Result:** Dimensionless scalar.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: `d` is not an integer from 1 to 16, or the range does not hold d*d entries. Correct `d` or the range.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.AVERAGE_GATE_FIDELITY(2,UNITARY.RY(0),UNITARY.RY(0.5)) | 0.959194187297
```

- **Method:** It uses the formula (d times the process fidelity plus 1) divided by (d plus 1).

### `UNITARY.AVERAGE_GATE_INFIDELITY`

- **In plain words:** Gives the size of the error of a real gate, as a number near 0 when the gate is good. You need it for small errors, where a fidelity near 1 loses digits.

- **Call:** `=UNITARY.AVERAGE_GATE_INFIDELITY(d, u, v)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | number | none | The side of each matrix. | Integer matrix dimension in [1, 16], dimensionless. |
  | `u` | range of numbers | none | The gate matrix. | d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10. |
  | `v` | range of numbers | none | The second gate matrix. | d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10. |

- **Result:** Dimensionless scalar.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: `d` is not an integer from 1 to 16, or the range does not hold d*d entries. Correct `d` or the range.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.AVERAGE_GATE_INFIDELITY(2,UNITARY.RY(0),UNITARY.RY(0.5)) | 0.0408058127032
```

- **Method:** It computes 1 minus the average gate fidelity in a way that keeps the digits when the error is small.

### `UNITARY.DIAMOND_DISTANCE_FROM_PHASES`

- **In plain words:** Computes channel diamond distance from relative eigenphases. Use it in a cell formula.

- **Call:** `=UNITARY.DIAMOND_DISTANCE_FROM_PHASES(phases)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `phases` | range of numbers | radians | The eigenphases. | 1 to 16 finite eigenphases in radians, row by row. |

- **Result:** Dimensionless scalar in [0, 2].
- **Errors:**
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.DIAMOND_DISTANCE_FROM_PHASES({0,0.5}) | 0.494807918509
```

- **Method:** Computes channel diamond distance from relative eigenphases; the Rust core does the work.

### `UNITARY.DIAMOND_DISTANCE_ONE_QUBIT`

- **In plain words:** Computes one-qubit channel diamond distance. Use it in a cell formula.

- **Call:** `=UNITARY.DIAMOND_DISTANCE_ONE_QUBIT(u, v)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | range, 2 by 4 cells | none | The gate matrix. | Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10. |
  | `v` | range, 2 by 4 cells | none | The second gate matrix. | Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10. |

- **Result:** Dimensionless scalar in [0, 2].
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.DIAMOND_DISTANCE_ONE_QUBIT(UNITARY.RY(0),UNITARY.RY(0.5)) | 0.494807918509
```

- **Method:** Computes one-qubit channel diamond distance; the Rust core does the work.

### `UNITARY.CANONICAL_OVERLAP`

- **In plain words:** Computes canonical overlap. Use it in a cell formula.

- **Call:** `=UNITARY.CANONICAL_OVERLAP(c, e)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | range of numbers | radians | The three Weyl coordinates. | Three finite angles in radians, row by row; no chamber restriction. |
  | `e` | range of numbers | radians | The three Weyl coordinates of the second gate. | Three finite angles in radians, row by row; no chamber restriction. |

- **Result:** One row: real, imaginary, dimensionless. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.CANONICAL_OVERLAP({0.3,0.2,0.1},{0.31,0.2,0.1}) | 3.99980000167, 0.00000000000
```

- **Method:** Computes canonical overlap; the Rust core does the work.

### `UNITARY.CANONICAL_PROCESS_FIDELITY`

- **In plain words:** Computes canonical process fidelity. Use it in a cell formula.

- **Call:** `=UNITARY.CANONICAL_PROCESS_FIDELITY(c, e)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | range of numbers | radians | The three Weyl coordinates. | Three finite angles in radians, row by row; no chamber restriction. |
  | `e` | range of numbers | radians | The three Weyl coordinates of the second gate. | Three finite angles in radians, row by row; no chamber restriction. |

- **Result:** Dimensionless scalar in [0, 1].
- **Errors:**
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.CANONICAL_PROCESS_FIDELITY({0.3,0.2,0.1},{0.31,0.2,0.1}) | 0.999900003333
```

- **Method:** Computes canonical process fidelity; the Rust core does the work.

### `UNITARY.CANONICAL_AVERAGE_GATE_INFIDELITY`

- **In plain words:** Computes stable canonical average gate infidelity. Use it in a cell formula.

- **Call:** `=UNITARY.CANONICAL_AVERAGE_GATE_INFIDELITY(c, e)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | range of numbers | radians | The three Weyl coordinates. | Three finite angles in radians, row by row; no chamber restriction. |
  | `e` | range of numbers | radians | The three Weyl coordinates of the second gate. | Three finite angles in radians, row by row; no chamber restriction. |

- **Result:** Dimensionless scalar in [0, 4/5].
- **Errors:**
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.CANONICAL_AVERAGE_GATE_INFIDELITY({0.3,0.2,0.1},{0.31,0.2,0.1}) | 0.0000799973333689
```

- **Method:** Computes stable canonical average gate infidelity; the Rust core does the work.

### `UNITARY.SPECIAL_UNITARY`

- **In plain words:** Removes the global phase of a two-qubit gate, so that its determinant is 1. You need it before work that needs this form. It also cleans a gate that has small rounding errors.

- **Call:** `=UNITARY.SPECIAL_UNITARY(u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | range, 4 by 8 cells | none | The gate matrix. | Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. |

- **Result:** One row: x (dimensionless row-major re, im pairs), g in [-pi/4, pi/4] radians. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.SPECIAL_UNITARY(UNITARY.CANONICAL_GATE(0.3,0.2,0.1)) | 0.990033288921, 0.0993346653975, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, -0.00996671107938, 0.0993346653975, 0.00000000000, 0.00000000000, 0.873198304456, -0.0876120655432, 0.0478626895466, 0.477030407852, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.0478626895466, 0.477030407852, 0.873198304456, -0.0876120655432, 0.00000000000, 0.00000000000, -0.00996671107938, 0.0993346653975, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.990033288921, 0.0993346653975, 6.05903039169e-18
```

- **Method:** It cleans the matrix with a repeated step and then divides by the fourth root of its determinant.

### `UNITARY.MAGIC_BASIS`

- **In plain words:** Writes a two-qubit gate in the magic basis. You need it when you study how much a gate entangles the qubits.

- **Call:** `=UNITARY.MAGIC_BASIS(u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | range, 4 by 8 cells | none | The gate matrix. | Finite 4 by 8 re, im pairs; unitarity not required. |

- **Result:** Dimensionless matrix as rows of re, im pairs. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.MAGIC_BASIS(UNITARY.CANONICAL_GATE(0.3,0.2,0.1)) | 0.980066577841, 0.198669330795, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000; 0.00000000000, 0.00000000000, 0.921060994003, 0.389418342309, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000; 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.825335614910, -0.564642473395, 0.00000000000, 0.00000000000; 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 1.00000000000, 2.77555756156e-17
```

- **Method:** It multiplies by the fixed change-of-basis matrix on the left and its inverse on the right.

### `UNITARY.FROM_MAGIC_BASIS`

- **In plain words:** Takes a gate that is written in the magic basis and gives it back in the usual basis. You need it to undo `magic_basis`.

- **Call:** `=UNITARY.FROM_MAGIC_BASIS(y)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `y` | range, 4 by 8 cells | none | The matrix in the magic basis. | Finite 4 by 8 re, im pairs; unitarity not required. |

- **Result:** Dimensionless matrix as rows of re, im pairs. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.FROM_MAGIC_BASIS(UNITARY.MAGIC_BASIS(UNITARY.CANONICAL_GATE(0.3,0.2,0.1))) | 0.990033288921, 0.0993346653975, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, -0.00996671107938, 0.0993346653975; 0.00000000000, 0.00000000000, 0.873198304456, -0.0876120655432, 0.0478626895466, 0.477030407852, 0.00000000000, 0.00000000000; 0.00000000000, 0.00000000000, 0.0478626895466, 0.477030407852, 0.873198304456, -0.0876120655432, 0.00000000000, 0.00000000000; -0.00996671107938, 0.0993346653975, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.990033288921, 0.0993346653975
```

- **Method:** It multiplies by the inverse of the change-of-basis matrix on the left and the matrix itself on the right.

### `UNITARY.SYMMETRIC_UNITARY_EIGEN`

- **In plain words:** Finds the hidden phases of a symmetric two-qubit matrix. You need it as a step to find the Weyl chamber point of a gate.

- **Call:** `=UNITARY.SYMMETRIC_UNITARY_EIGEN(m)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | range, 4 by 8 cells | none | The symmetric unitary matrix. | Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. Componentwise asymmetry at most 2^-10. |

- **Result:** One row: phases (4 radians in [-pi, pi]), o (16 dimensionless row-major entries). It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.SYMMETRIC_UNITARY_EIGEN(UNITARY.RXX(0.5)) | -0.250000000000, -0.250000000000, 0.250000000000, 0.250000000000, 0.707106781187, 0.00000000000, 0.00000000000, -0.707106781187, 0.00000000000, 0.707106781187, -0.707106781187, 0.00000000000, 0.00000000000, 0.707106781187, 0.707106781187, 0.00000000000, 0.707106781187, 0.00000000000, 0.00000000000, 0.707106781187
```

- **Method:** It runs a joint Jacobi method on the real part and the imaginary part at the same time.

### `UNITARY.KAK_DECOMPOSE`

- **In plain words:** Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. You need it to build a two-qubit gate from the simple parts that a machine can do.

- **Call:** `=UNITARY.KAK_DECOMPOSE(u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | range, 4 by 8 cells | none | The gate matrix. | Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. |

- **Result:** One row: phase, a0, a1, c, b0, b1; phase and c radians, matrices row-major re, im pairs, dimensionless. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.KAK_DECOMPOSE(UNITARY.CANONICAL_GATE(0.3,0.2,0.1)) | 0.00000000000, 0.00000000000, 0.00000000000, 6.12323399574e-17, -1.00000000000, 6.12323399574e-17, -1.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 6.12323399574e-17, -1.00000000000, 6.12323399574e-17, -1.00000000000, 0.00000000000, 0.00000000000, 0.300000000000, 0.200000000000, 0.100000000000, 0.00000000000, 0.00000000000, 6.12323399574e-17, -1.00000000000, 6.12323399574e-17, -1.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 6.12323399574e-17, -1.00000000000, 6.12323399574e-17, -1.00000000000, 0.00000000000, 0.00000000000
```

- **Method:** It removes the global phase, finds the Weyl coordinates and then solves for the one-qubit gates on each side.

### `UNITARY.SYNTHESIZE`

- **In plain words:** Synthesizes the unitary polar factor using three CNOTs. Use it in a cell formula.

- **Call:** `=UNITARY.SYNTHESIZE(u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | range, 4 by 8 cells | none | The gate matrix. | Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. |

- **Result:** Dimensionless matrix as rows of re, im pairs. Includes the fixed phase exp(-i pi/4). It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.SYNTHESIZE(UNITARY.CANONICAL_GATE(0.3,0.2,0.1)) | 0.770299467706, -0.629819036687, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.0631926865191, 0.0772877444998; 0.00000000000, 0.00000000000, 0.555493356742, -0.679395528061, 0.371155468568, 0.303467403880, 0.00000000000, 0.00000000000; 0.00000000000, 0.00000000000, 0.371155468568, 0.303467403880, 0.555493356742, -0.679395528061, 0.00000000000, 0.00000000000; 0.0631926865191, 0.0772877444998, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.770299467706, -0.629819036687
```

- **Method:** Synthesizes the unitary polar factor using three CNOTs; the Rust core does the work.

### `UNITARY.WEYL_COORDINATES`

- **In plain words:** Tells where a two-qubit gate is in the Weyl chamber. You need it to know how much the gate entangles the qubits, or to see if two gates are the same up to one-qubit gates.

- **Call:** `=UNITARY.WEYL_COORDINATES(u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | range, 4 by 8 cells | none | The gate matrix. | Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. |

- **Result:** Column of three radians: pi/4 >= c0 >= c1 >= \|c2\|. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.WEYL_COORDINATES(UNITARY.CANONICAL_GATE(0.3,0.2,0.1)) | 0.300000000000; 0.200000000000; 0.100000000000
```

- **Method:** It removes the global phase, changes to the magic basis, finds the phases of the matrix and folds them into the chamber.

### `UNITARY.MIRROR_WEYL_COORDINATES`

- **In plain words:** Computes Weyl coordinates after a qubit swap. Use it in a cell formula.

- **Call:** `=UNITARY.MIRROR_WEYL_COORDINATES(u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | range, 4 by 8 cells | none | The gate matrix. | Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. |

- **Result:** Column of three radians: pi/4 >= c0 >= c1 >= \|c2\|. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.MIRROR_WEYL_COORDINATES(UNITARY.CANONICAL_GATE(0.3,0.2,0.1)) | 0.685398163397; 0.585398163397; -0.485398163397
```

- **Method:** Computes Weyl coordinates after a qubit swap; the Rust core does the work.

### `UNITARY.THREE_CNOT_ANGLES`

- **In plain words:** Maps canonical coordinates to three-CNOT circuit angles. Use it in a cell formula.

- **Call:** `=UNITARY.THREE_CNOT_ANGLES(c)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | range of numbers | radians | The three Weyl coordinates. | Three finite angles in radians, row by row; no chamber restriction. |

- **Result:** Column of three circuit angles in radians. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.THREE_CNOT_ANGLES({0.3,0.2,0.1}) | 1.37079632679; -0.970796326795; 1.17079632679
```

- **Method:** Maps canonical coordinates to three-CNOT circuit angles; the Rust core does the work.

### `UNITARY.THREE_CNOT_CIRCUIT`

- **In plain words:** Evaluates the three-CNOT circuit. Use it in a cell formula.

- **Call:** `=UNITARY.THREE_CNOT_CIRCUIT(angles)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `angles` | range of numbers | radians | The three circuit angles. | Three finite angles in radians, row by row; no chamber restriction. |

- **Result:** Dimensionless matrix as rows of re, im pairs. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.THREE_CNOT_CIRCUIT({0.1,0.2,0.3}) | 0.967701533483, -0.0484254379331, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.0123650443578, 0.247094768728; 0.00000000000, 0.00000000000, 0.00249791736099, -0.0499167083234, 0.997502082639, 0.0499167083234, 0.00000000000, 0.00000000000; 0.00000000000, 0.00000000000, 0.997502082639, 0.0499167083234, 0.00249791736099, -0.0499167083234, 0.00000000000, 0.00000000000; 0.0123650443578, 0.247094768728, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.967701533483, -0.0484254379331
```

- **Method:** Evaluates the three-CNOT circuit; the Rust core does the work.

### `UNITARY.MIRROR_FROM_WEYL`

- **In plain words:** Computes the mirrored canonical class. Use it in a cell formula.

- **Call:** `=UNITARY.MIRROR_FROM_WEYL(c)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | range of numbers | radians | The three Weyl coordinates. | Three finite radians, row by row; pi/4 >= c0 >= c1 >= \|c2\| within 4096 eps. |

- **Result:** Column of three Weyl coordinates in radians. It spills into adjacent cells; leave them empty.
- **Errors:**
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.MIRROR_FROM_WEYL({0.3,0.2,0.1}) | 0.685398163397; 0.585398163397; -0.485398163397
```

- **Method:** Computes the mirrored canonical class; the Rust core does the work.

### `UNITARY.CNOT_COUNT_FROM_WEYL`

- **In plain words:** Counts the minimal CNOT gates for a canonical class. Use it in a cell formula.

- **Call:** `=UNITARY.CNOT_COUNT_FROM_WEYL(c, tol)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | range of numbers | radians | The three Weyl coordinates. | Three finite radians, row by row; pi/4 >= c0 >= c1 >= \|c2\| within 4096 eps. |
  | `tol` | number | radians | The tolerance of the test. | Finite nonnegative absolute coordinate tolerance in radians. |

- **Result:** Dimensionless integer in [0, 3].
- **Errors:**
  - `#NUM!`: `tol` is negative or not finite. Give a finite number that is not negative.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.CNOT_COUNT_FROM_WEYL({0.3,0.2,0.1},1E-9) | 3.00000000000
```

- **Method:** Counts the minimal CNOT gates for a canonical class; the Rust core does the work.

### `UNITARY.CNOT_COUNT`

- **In plain words:** Counts the minimal CNOT gates for an operator. Use it in a cell formula.

- **Call:** `=UNITARY.CNOT_COUNT(u, tol)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | range, 4 by 8 cells | none | The gate matrix. | Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. |
  | `tol` | number | radians | The tolerance of the test. | Finite nonnegative absolute coordinate tolerance in radians. |

- **Result:** Dimensionless integer in [0, 3].
- **Errors:**
  - `#NUM!`: a matrix is not unitary within 2^-10. Give a matrix with a smaller defect.
  - `#NUM!`: `tol` is negative or not finite. Give a finite number that is not negative.
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.CNOT_COUNT(UNITARY.CANONICAL_GATE(0.3,0.2,0.1),1E-9) | 3.00000000000
```

- **Method:** Counts the minimal CNOT gates for an operator; the Rust core does the work.

### `UNITARY.IS_PERFECT_ENTANGLER`

- **In plain words:** Tests whether a canonical class can maximally entangle a product state. Use it in a cell formula.

- **Call:** `=UNITARY.IS_PERFECT_ENTANGLER(c)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | range of numbers | radians | The three Weyl coordinates. | Three finite radians, row by row; pi/4 >= c0 >= c1 >= \|c2\| within 4096 eps. |

- **Result:** TRUE or FALSE, dimensionless.
- **Errors:**
  - `#NUM!`: an input is not finite (NaN or infinite). Give finite numbers.
  - `#VALUE!`: a range has the wrong shape or holds text. Give the shape that the Limits column names.

- **Example:**

```text
=UNITARY.IS_PERFECT_ENTANGLER({0.7853981633974483,0.3,0.1}) | TRUE
```

- **Method:** Tests whether a canonical class can maximally entangle a product state; the Rust core does the work.

## Errors

| Condition | Excel cell | Hover message |
|---|---|---|
| Core `invalid_input`, including non-finite values, bad dimensions or a non-unitary matrix | `#NUM!` | Original wrapper message with kind, encoded code, argument field and reason |
| Core `no_value`, such as a non-product operator passed to `KRON_FACTOR` | `#NUM!` | Original kind, code, field and reason |
| Wrapper `bad_call`, including malformed real/imaginary ranges | `#VALUE!` | Original message describing the shape or call error |
| Other `UnitaryError` kinds | `#VALUE!` | Original wrapper message |

The runtime creates a `CustomFunctions.Error`; Excel shows the error cell and its message on hover.
For example, dimension 17 produces `invalid_input (code 1): d: expected integer in 1..16`.
The Node example includes the cell code before that message. Error details belong to each call.
Unrelated JavaScript exceptions, including Wasm traps, propagate; they do not pass through this mapping.
The error factory supports `#N/A` for registration, but the current kind mapping does not emit it.

## Number types

- Every calculation uses double precision (`f64`). There is no single precision form of any worksheet function.
- Inputs are numbers in cells. A matrix is a range of numbers: a complex entry takes two cells, real part then imaginary part.
- The size `d` is an integer from 1 to 16.
- A test result is `TRUE` or `FALSE`. A gate count is a whole number from 0 to 3.
- A result with many numbers spills into the cells to the right and below. Leave those cells empty.

## Accuracy

The core library compares 26 functions in f32 and in f64 against mpmath at 60 digits, with 369 rows for each type; 70 rows must give an error.
The largest bound for each function is 32 `eps * scale`, where `eps` is 2^-52 for f64.
The exceptions are `special_unitary` in f64 (64) and `average_gate_infidelity` (512 in f32, 268435456 in f64).
The Excel add-in gives the same bits as the core for its replay checks (see the Technical notes).
See the [validation report](https://github.com/ricemath/ricemath-unitary/blob/main/docs/validation-report.json).

## Release notes

- **Unreleased:** the Office add-in is built from a checkout. It has 56 `UNITARY.` functions. It is in no package registry and no AppSource release.
- **0.1.1 (2026-12-08, Rust crate):** the crate and the other language packages use the same version number. The Excel add-in is not part of this release.
- **0.1.0 (2026-12-08, Rust crate):** first release of the 26 core functions on crates.io. The Excel add-in is not part of this release.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-unitary/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-unitary/issues).

## Technical notes

Text for maintainers. A user does not need it.

#### Status

Nothing is published: the add-in package is private, and no AppSource or npm release has been made.
The Office.js chain supplies the functions, generated metadata, manifest, shared runtime and build.

#### How it works

`excel/manifest.xml` declares namespace `UNITARY` and a long-lived shared runtime page,
`excel/src/functions.html`. That page loads Office.js and the compiled `register.js` module.
After Office is ready, registration fetches the Wasm bytes beside `register.js`, calls the local
JavaScript wrapper's `load`, sets the engine, installs the Excel error factory, and associates
every uppercase function ID.

`excel/tools/addin.mjs` generates `excel/generated/functions.json` from the custom-function JSDoc
in `excel/src/functions.ts`. Its check mode rejects metadata drift. Worksheet adapters convert cell
ranges to the wrapper's complex matrices and vectors and convert results back to spill ranges.
The Wasm dispatcher calls the C layer and the Rust core, with all transcendental operations through
`libm`. The wrapper copies results before the next call reuses instance storage. There is no
runtime npm dependency. See [WebAssembly](wasm.md) for the module ABI and bit replay checks.


#### Lint and tests

The owner installs development tools in a host prefix, outside the repository:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

The gate never runs `npm install`. It uses this prefix by default; `RICEMATH_JS_TOOLS` can select
another host prefix. Run the project gate from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The Excel steps, in order, check generated `functions.json` against JSDoc, run `tsc --strict --noEmit`
on the adapters and tests, run typescript-eslint strict rules and `prettier --check`, check the
manifest offline, run every `excel/tests/*.test.ts` under Node over the Wasm module, and build the add-in
into `target/excel/dist`. No Excel host is needed. Missing optional tools or the Wasm target produce
explicit `SKIPPED` messages. A successful full run ends with `GATE GREEN`.
Lint exceptions use only `// eslint-disable-next-line <rule> -- <reason>` on the relevant line.
TypeScript must be erasable; do not add runtime dependencies.

Tests cover registration, metadata and manifest drift, shape and input errors, native bit replay,
and this guide's source and output. To run the guide checks alone after building the module:

```sh
RICEMATH_UNITARY_WASM="$PWD/target/wasm/ricemath_unitary_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

`docs.test.ts` checks every metadata ID and required section, compares the source block byte for byte,
and runs the example in a child process. Output drift reports the first differing line. A negative
check proves that changing one output line is detected. New checks run in under a minute.


#### Example source

Source: [excel/examples/example.ts](https://github.com/ricemath/ricemath-unitary/blob/main/excel/examples/example.ts).
The page example output above comes from this file. The test `excel/tests/docs.test.ts` runs it and compares its output with the page.
The test `excel/tests/page.test.ts` replays every example of the function sections through the add-in code and compares each result with the page.

Not in this language: batch_kernel, force_scalar_kernel, frobenius_distance_batch, kron_batch, trace_overlap_batch.
The batch functions are in the Rust library only.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
