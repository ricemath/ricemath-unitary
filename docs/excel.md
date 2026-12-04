# Excel Office.js add-in

Use the `UNITARY` namespace to compute gate matrices, decompositions, fidelities and distances in worksheet cells.

## Status

Nothing is published: the add-in package is private, and no AppSource or npm release has been made.
The Office.js chain supplies the functions, generated metadata, manifest, shared runtime and build.
The Excel XLL chain follows; see [Excel XLL](excel-xll.md) for the native alternative.

## Functions

Every Excel name below starts with `UNITARY.`. All calculations use double precision (`f64`);
there is no single precision worksheet variant. All numeric inputs must be finite.
Angles, phases and canonical coordinates are radians. Other inputs and results are dimensionless,
except where stated. A tolerance must be finite and nonnegative.

A complex matrix uses adjacent real and imaginary cells: each row is
`re(u_i0), im(u_i0), re(u_i1), im(u_i1), ...`.
Thus a one-qubit matrix occupies 2 by 4 cells and a two-qubit matrix 4 by 8 cells.
The two-qubit basis index is `2 q0 + q1`, with the first qubit most significant.
Slice arguments flatten a range row by row, require `d*d` complex entries, and accept integer `d` in `[1,16]`.
A three-coordinate argument contains exactly three numbers; phase lists and other lengths are specified below.
A unitary input may be rounded: each real and imaginary component of `U†U - I` must have magnitude
at most `2^-10`. Decompositions use its unitary polar factor. `UNITARY.UNITARITY_DEFECT` measures the
defect without requiring unitarity.

The table lists every ID in `excel/generated/functions.json`, in argument order. Rust functions
are from `ricemath_unitary`. The result descriptions also specify the worksheet spill layout.

| Excel name (ID after namespace) | Arguments, units and ranges | Rust function | Result |
|---|---|---|---|
| `UNITARY.WEYL_CHAMBER` | `phases`: Four finite radians, row by row; half sum within 2^-10 of a multiple of pi. | `weyl_chamber` | One row: theta (4), raw (3), c (3) in radians, moves (kind, a, b), count. |
| `UNITARY.ZXZ_ANGLES` | `u`: Finite 2 by 4 re, im pairs; each component of U dagger U - I at most 2^-10. | `zxz_angles` | One row: theta in [0, pi], phi, lambda, phase in (-pi, pi], radians. |
| `UNITARY.XYX_ANGLES` | `u`: Finite 2 by 4 re, im pairs; each component of U dagger U - I at most 2^-10. | `xyx_angles` | One row: theta in [0, pi], phi, lambda, phase in (-pi, pi], radians. |
| `UNITARY.XZX_ANGLES` | `u`: Finite 2 by 4 re, im pairs; each component of U dagger U - I at most 2^-10. | `xzx_angles` | One row: theta in [0, pi], phi, lambda, phase in (-pi, pi], radians. |
| `UNITARY.YZY_ANGLES` | `u`: Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10. | `yzy_angles` | One row: theta [0, pi], phi, lambda, phase (-pi, pi], radians. |
| `UNITARY.ZYZ_ANGLES` | `u`: Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10. | `zyz_angles` | One row: theta [0, pi], phi, lambda, phase (-pi, pi], radians. |
| `UNITARY.U3_ANGLES` | `u`: Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10. | `u3_angles` | One row: theta [0, pi], phi, lambda, phase (-pi, pi], radians. |
| `UNITARY.ZSX_ANGLES` | `u`: Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10. | `zsx_angles` | One row: a2, a1, a0, phase in (-pi, pi], radians. |
| `UNITARY.PSX_ANGLES` | `u`: Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10. | `psx_angles` | One row: a2, a1, a0, phase in (-pi, pi], radians. |
| `UNITARY.RX` | `theta`: Finite angle in radians. | `rx` | Dimensionless matrix, rows of re, im pairs. |
| `UNITARY.RY` | `theta`: Finite angle in radians. | `ry` | Dimensionless matrix, rows of re, im pairs. |
| `UNITARY.RZ` | `theta`: Finite angle in radians. | `rz` | Dimensionless matrix, rows of re, im pairs. |
| `UNITARY.RXX` | `theta`: Finite angle in radians. | `rxx` | Dimensionless matrix, rows of re, im pairs. |
| `UNITARY.RYY` | `theta`: Finite angle in radians. | `ryy` | Dimensionless matrix, rows of re, im pairs. |
| `UNITARY.RZZ` | `theta`: Finite angle in radians. | `rzz` | Dimensionless matrix, rows of re, im pairs. |
| `UNITARY.CPHASE` | `phi`: Finite angle in radians. | `cphase` | Dimensionless matrix, rows of re, im pairs. |
| `UNITARY.U3` | `theta`: Finite angle in radians.; `phi`: Finite angle in radians.; `lambda`: Finite angle in radians. | `u3` | Dimensionless matrix, rows of re, im pairs. |
| `UNITARY.CANONICAL_GATE` | `a`: Finite angle in radians.; `b`: Finite angle in radians.; `c`: Finite angle in radians. | `canonical_gate` | Dimensionless matrix, rows of re, im pairs. |
| `UNITARY.FSIM` | `theta`: Finite angle in radians.; `phi`: Finite angle in radians. | `fsim` | Dimensionless matrix, rows of re, im pairs. |
| `UNITARY.KRON` | `a`: Finite 2 by 4 re, im pairs; need not be unitary.; `b`: Finite 2 by 4 re, im pairs; need not be unitary. | `kron` | Dimensionless 4 by 8 re, im pairs. |
| `UNITARY.CONTROLLED` | `u`: Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10. | `controlled` | Dimensionless 4 by 8 re, im pairs (diag(I, u)). |
| `UNITARY.MAKHLIN_INVARIANTS` | `u`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. | `makhlin_invariants` | Dimensionless column: re G1, im G1, G2. |
| `UNITARY.MAKHLIN_FROM_WEYL` | `c`: Three finite canonical angles in radians, row by row; no chamber restriction. | `makhlin_from_weyl` | Dimensionless column: re G1, im G1, G2. |
| `UNITARY.ENTANGLING_POWER_FROM_WEYL` | `c`: Three finite canonical angles in radians, row by row; no chamber restriction. | `entangling_power_from_weyl` | Dimensionless scalar, nominal range [0, 2/9]. |
| `UNITARY.ENTANGLING_POWER` | `u`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. | `entangling_power` | Dimensionless scalar, nominal range [0, 2/9]. |
| `UNITARY.OPERATOR_SCHMIDT_FROM_WEYL` | `c`: Three finite canonical angles in radians, row by row; no chamber restriction. | `operator_schmidt_from_weyl` | Dimensionless descending column; nonnegative, squared sum one. |
| `UNITARY.OPERATOR_ENTANGLEMENT_FROM_WEYL` | `c`: Three finite canonical angles in radians, row by row; no chamber restriction. | `operator_entanglement_from_weyl` | Dimensionless scalar in [0, 3/4]. |
| `UNITARY.OPERATOR_ENTANGLEMENT` | `u`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. | `operator_entanglement` | Dimensionless scalar in [0, 3/4]. |
| `UNITARY.LOCALLY_EQUIVALENT` | `u`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10.; `v`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10.; `tol`: Finite nonnegative absolute tolerance on dimensionless invariants. | `locally_equivalent` | TRUE or FALSE, dimensionless. |
| `UNITARY.KRON_FACTOR` | `u`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. | `kron_factor` | One row: phase (radians), a then b (dimensionless row-major re, im pairs). |
| `UNITARY.UNITARITY_DEFECT` | `d`: Integer matrix dimension in [1, 16], dimensionless.; `u`: d*d finite complex entries as re, im pairs, row by row; unitarity not required. | `unitarity_defect` | Dimensionless scalar. |
| `UNITARY.TRACE_OVERLAP` | `d`: Integer matrix dimension in [1, 16], dimensionless.; `u`: d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10.; `v`: d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10. | `trace_overlap` | One row: real, imaginary, dimensionless. |
| `UNITARY.FROBENIUS_DISTANCE` | `d`: Integer matrix dimension in [1, 16], dimensionless.; `u`: d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10.; `v`: d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10. | `frobenius_distance` | Dimensionless scalar. |
| `UNITARY.PHASE_INVARIANT_DISTANCE` | `d`: Integer matrix dimension in [1, 16], dimensionless.; `u`: d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10.; `v`: d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10. | `phase_invariant_distance` | Dimensionless scalar. |
| `UNITARY.PROCESS_FIDELITY` | `d`: Integer matrix dimension in [1, 16], dimensionless.; `u`: d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10.; `v`: d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10. | `process_fidelity` | Dimensionless scalar. |
| `UNITARY.AVERAGE_GATE_FIDELITY` | `d`: Integer matrix dimension in [1, 16], dimensionless.; `u`: d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10.; `v`: d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10. | `average_gate_fidelity` | Dimensionless scalar. |
| `UNITARY.AVERAGE_GATE_INFIDELITY` | `d`: Integer matrix dimension in [1, 16], dimensionless.; `u`: d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10.; `v`: d*d finite complex entries as re, im pairs, row by row; componentwise unitarity defect at most 2^-10. | `average_gate_infidelity` | Dimensionless scalar. |
| `UNITARY.DIAMOND_DISTANCE_FROM_PHASES` | `phases`: 1 to 16 finite eigenphases in radians, row by row. | `diamond_distance_from_phases` | Dimensionless scalar in [0, 2]. |
| `UNITARY.DIAMOND_DISTANCE_ONE_QUBIT` | `u`: Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10.; `v`: Finite 2 by 4 re, im pairs; componentwise unitarity defect at most 2^-10. | `diamond_distance_one_qubit` | Dimensionless scalar in [0, 2]. |
| `UNITARY.CANONICAL_OVERLAP` | `c`: Three finite angles in radians, row by row; no chamber restriction.; `e`: Three finite angles in radians, row by row; no chamber restriction. | `canonical_overlap` | One row: real, imaginary, dimensionless. |
| `UNITARY.CANONICAL_PROCESS_FIDELITY` | `c`: Three finite angles in radians, row by row; no chamber restriction.; `e`: Three finite angles in radians, row by row; no chamber restriction. | `canonical_process_fidelity` | Dimensionless scalar in [0, 1]. |
| `UNITARY.CANONICAL_AVERAGE_GATE_INFIDELITY` | `c`: Three finite angles in radians, row by row; no chamber restriction.; `e`: Three finite angles in radians, row by row; no chamber restriction. | `canonical_average_gate_infidelity` | Dimensionless scalar in [0, 4/5]. |
| `UNITARY.SPECIAL_UNITARY` | `u`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. | `special_unitary` | One row: x (dimensionless row-major re, im pairs), g in [-pi/4, pi/4] radians. |
| `UNITARY.MAGIC_BASIS` | `u`: Finite 4 by 8 re, im pairs; unitarity not required. | `magic_basis` | Dimensionless matrix as rows of re, im pairs. |
| `UNITARY.FROM_MAGIC_BASIS` | `y`: Finite 4 by 8 re, im pairs; unitarity not required. | `from_magic_basis` | Dimensionless matrix as rows of re, im pairs. |
| `UNITARY.SYMMETRIC_UNITARY_EIGEN` | `m`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. Componentwise asymmetry at most 2^-10. | `symmetric_unitary_eigen` | One row: phases (4 radians in [-pi, pi]), o (16 dimensionless row-major entries). |
| `UNITARY.KAK_DECOMPOSE` | `u`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. | `kak_decompose` | One row: phase, a0, a1, c, b0, b1; phase and c radians, matrices row-major re, im pairs, dimensionless. |
| `UNITARY.SYNTHESIZE` | `u`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. | `synthesize` | Dimensionless matrix as rows of re, im pairs. Includes the fixed phase exp(-i pi/4). |
| `UNITARY.WEYL_COORDINATES` | `u`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. | `weyl_coordinates` | Column of three radians: pi/4 >= c0 >= c1 >= \|c2\|. |
| `UNITARY.MIRROR_WEYL_COORDINATES` | `u`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10. | `mirror_weyl_coordinates` | Column of three radians: pi/4 >= c0 >= c1 >= \|c2\|. |
| `UNITARY.THREE_CNOT_ANGLES` | `c`: Three finite angles in radians, row by row; no chamber restriction. | `three_cnot_angles` | Column of three circuit angles in radians. |
| `UNITARY.THREE_CNOT_CIRCUIT` | `angles`: Three finite angles in radians, row by row; no chamber restriction. | `three_cnot_circuit` | Dimensionless matrix as rows of re, im pairs. |
| `UNITARY.MIRROR_FROM_WEYL` | `c`: Three finite radians, row by row; pi/4 >= c0 >= c1 >= \|c2\| within 4096 eps. | `mirror_from_weyl` | Column of three Weyl coordinates in radians. |
| `UNITARY.CNOT_COUNT_FROM_WEYL` | `c`: Three finite radians, row by row; pi/4 >= c0 >= c1 >= \|c2\| within 4096 eps.; `tol`: Finite nonnegative absolute coordinate tolerance in radians. | `cnot_count_from_weyl` | Dimensionless integer in [0, 3]. |
| `UNITARY.CNOT_COUNT` | `u`: Finite 4 by 8 re, im pairs; componentwise unitarity defect at most 2^-10.; `tol`: Finite nonnegative absolute coordinate tolerance in radians. | `cnot_count` | Dimensionless integer in [0, 3]. |
| `UNITARY.IS_PERFECT_ENTANGLER` | `c`: Three finite radians, row by row; pi/4 >= c0 >= c1 >= \|c2\| within 4096 eps. | `is_perfect_entangler` | TRUE or FALSE, dimensionless. |

Array results spill into adjacent cells; leave those cells empty. Euler results are a single row
`theta, phi, lambda, phase`. KAK returns one row with 36 numbers: phase, a0 (8), a1 (8), c (3),
b0 (8), b1 (8); matrix entries are row-major real/imaginary pairs. Local factors return 17 numbers:
phase, a (8), b (8). Special unitary returns x (32) followed by global phase g.
The symmetric eigen result has four phases then 16 real orthogonal-matrix entries.
The Weyl chamber result is theta (4), raw (3), c (3), then only the used moves (kind, a, b), then
count; it omits unused slots. Move kinds are 1 (shift by b multiples of pi/2 on axis a),
2 (swap axes a and b), and 3 (flip signs on axes a and b).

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

## How it works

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

## Build and sideload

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

## Lint and tests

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

## Example

Source: [excel/examples/example.ts](../excel/examples/example.ts). Run from the repository root:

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
