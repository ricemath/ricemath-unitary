# WebAssembly module and JavaScript wrapper
The `wasm/` crate builds a standalone module with a plain C ABI, no imports, and no binding generator or npm dependency.
One instance serves one thread, allocates argument/result lists, and traps on a Rust panic.
## Status
| Part | Content | Status |
|---|---|---|
| 1 | Crate wasm/: call exports, 19 fixed-size functions | done |
| 2 | The 7 slice functions | done |
| 3 | JavaScript wrapper wasm/js/ with types | done |
| 4 | Gate step: build, types check, fixture replay under Node with equal bits | done |
| 5 | Document, Node example, README | done |
## Install from npm

```sh
npm install @ricemath/unitary
```

Use Node 22 or later.
The npm page is https://www.npmjs.com/package/@ricemath/unitary.
The source is at https://github.com/ricemath/ricemath-unitary.

## Build

From the repository root, the owner installs the Rust target once:

```sh
rustup target add wasm32-unknown-unknown
```

The gate does not install the target. Build the standalone module with:

```sh
cargo build --release --target wasm32-unknown-unknown -p ricemath-unitary-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_unitary_wasm.wasm`.
No wasm-bindgen, wasm-pack or npm is needed.

## Module ABI
All exports below have the prefix `rm_unitary_wasm_`; addresses are unsigned 32-bit byte offsets in exported `memory`.
`args(count: u32) -> u32` allocates/zeros arguments; `call(function: u32) -> i32` and `call_f32(function: u32) -> i32` compute in f64/f32 respectively, both reading/writing f64 lists. `result_ptr() -> u32` and `result_len() -> u32` return the result address and f64 count; `detail_ptr() -> u32` returns the last-call detail address.
`function_count() -> u32` returns 26; `function_name(function: u32) -> u32` returns a static NUL-terminated name or 0 for unknown numbers. `kind_name(code: i32) -> u32` and `version() -> u32` return static NUL-terminated kind/core-version strings.
Call order: call `args(count)`, refresh the memory view and fill that many f64 values, call `call(number)` or `call_f32(number)`, then read results on status 0 or detail on error. Refresh views after calls that may grow memory; copy results before the next call. Argument addresses last until the next `args`; result addresses last until the next call; the detail is overwritten by each call. Empty results have length zero; do not dereference their address.
Matrices are re, im pairs in row-major order (Mat2: 8 f64 values; Mat4: 32). Every input is rounded to the computation type and every result converted to f64; angles are radians. No function takes a callback.
Slice calls start with `d, u_len`, both exact whole numbers from 0 through 256, followed by `2 * u_len` values for `u` as re, im pairs. Two-slice calls take the remaining values as `v`; the remaining count must be even and `v_len` is half that count. Each slice has at most 256 complex entries. `unitarity_defect` accepts no remainder. A missing header, invalid integer, length beyond the supplied values, odd remainder, or excessive slice length returns 100 with empty results. Empty slices pass to the core, which checks dimensions and matrix lengths and returns its own error. For fixture replay, `d` is the `ints` column and `u` takes the first `min(2 * d * d, count)` argument values; `u_len` is half that split count.
Detail layout (208 bytes): code i32 at 0, set u32 at 4, expected/found/index u64 at 8/16/24, expected_value/found_value f64 at 32/40, field NUL-terminated UTF-8 char[32] at 48, reason char[128] at 80. Numeric fields and set are currently zero. Success clears the entire detail; errors empty the results.
Codes are kind + 256 * (position + 1) for a known zero-based C argument position, otherwise kind alone: 0 ok, 1 invalid_input, 2 no_value, 3 null_pointer, 4 panic, 5 unknown_error, 100 bad_call. Core errors preserve the C argument names and codes; `kind_name` decodes the low byte, returning `unknown` for other kinds. A wasm panic traps. Unknown numbers, wrong counts, and malformed slice encodings return 100 with an empty field and an explanatory reason.
| Number | Function | Arguments | Results |
|---|---|---|---|
| 0 | average_gate_fidelity | d, u_len, u..., v... | scalar (1) |
| 1 | average_gate_infidelity | d, u_len, u..., v... | scalar (1) |
| 2 | canonical_gate | a, b, c | Mat4 |
| 3 | frobenius_distance | d, u_len, u..., v... | scalar (1) |
| 4 | from_magic_basis | y: Mat4 | Mat4 |
| 5 | kak_decompose | u: Mat4 | phase, a0: Mat2, a1: Mat2, c[3], b0: Mat2, b1: Mat2 (36) |
| 6 | kron | a: Mat2, b: Mat2 | Mat4 |
| 7 | kron_factor | u: Mat4 | phase, a: Mat2, b: Mat2 (17) |
| 8 | magic_basis | u: Mat4 | Mat4 |
| 9 | makhlin_from_weyl | c[3] | re G1, im G1, G2 |
| 10 | makhlin_invariants | u: Mat4 | re G1, im G1, G2 |
| 11 | phase_invariant_distance | d, u_len, u..., v... | scalar (1) |
| 12 | process_fidelity | d, u_len, u..., v... | scalar (1) |
| 13 | rx | theta | Mat2 |
| 14 | ry | theta | Mat2 |
| 15 | rz | theta | Mat2 |
| 16 | special_unitary | u: Mat4 | x: Mat4, g (33) |
| 17 | symmetric_unitary_eigen | m: Mat4 | phases[4], o[4][4] real row-major (20) |
| 18 | trace_overlap | d, u_len, u..., v... | re, im (2) |
| 19 | u3 | theta, phi, lambda | Mat2 |
| 20 | u3_angles | u: Mat2 | theta, phi, lambda, phase |
| 21 | unitarity_defect | d, u_len, u... | scalar (1) |
| 22 | weyl_chamber | phases[4] | theta[4], raw[3], c[3], moves[10] as kind/a/b, count (41) |
| 23 | weyl_coordinates | u: Mat4 | c[3] |
| 24 | zxz_angles | u: Mat2 | theta, phi, lambda, phase |
| 25 | zyz_angles | u: Mat2 | theta, phi, lambda, phase |
Move kinds: 0 unused (a=b=0), 1 shift (axis a, multiple b of pi/2), 2 swap (a,b), 3 flip signs (a,b); all ten slots, indices, kinds, and count are f64 values.

## JavaScript wrapper
`wasm/js/unitary.js` is an ES module for Node 22 and browsers, with hand-written declarations in `unitary.d.ts`. Its only value exports are frozen `KIND`, `UnitaryError`, and async `load(source)`. There are no runtime imports, network requests, or package dependencies; the package is private and contains no `.wasm` file.
`load` accepts an `ArrayBuffer`, a typed array (including a Node Buffer), or a compiled `WebAssembly.Module`, instantiates with `{}`, and returns exactly `version`, raw `exports`, frozen `functionNames`, `f64`, and `f32`. Function numbers are found by name from the module. Each precision has `call` and the 26 named members below.
A complex number is `{ re, im }`. A matrix is an array of rows of complex numbers of the required 2 x 2 or 4 x 4 shape, in row-major order; the two-qubit index is `2 q0 + q1` for `|q0 q1>`. A slice is a flat row-major array of complex numbers, with dimension `d` supplied separately. Real vectors are plain number arrays; `o` is a real 4 x 4 matrix. Results own their data and survive later calls or memory growth.

| Member | Arguments | Result | Unit |
|---|---|---|---|
| `call` | module function name, flat numeric ABI arguments | copied `Float64Array` | as in Module ABI |
| `rx`, `ry`, `rz` | theta | 2 x 2 matrix | input radians; output dimensionless |
| `u3` | theta, phi, lambda | 2 x 2 matrix | input radians; output dimensionless |
| `canonicalGate` | a, b, c | 4 x 4 matrix | input radians; output dimensionless |
| `kron` | a, b: 2 x 2 matrices | 4 x 4 matrix | dimensionless |
| `zyzAngles`, `u3Angles`, `zxzAngles` | u: 2 x 2 matrix | `{ theta, phi, lambda, phase }` | input dimensionless; output radians |
| `magicBasis`, `fromMagicBasis` | u or y: 4 x 4 matrix | 4 x 4 matrix | dimensionless |
| `symmetricUnitaryEigen` | m: 4 x 4 matrix | `{ phases, o }` | phases radians; matrices dimensionless |
| `weylChamber` | phases: 4 numbers | `{ theta, raw, c, moves, count }` | angles radians; moves/count dimensionless |
| `weylCoordinates` | u: 4 x 4 matrix | 3 numbers | input dimensionless; output radians |
| `makhlinInvariants` | u: 4 x 4 matrix | 3 numbers | dimensionless |
| `makhlinFromWeyl` | c: 3 numbers | 3 numbers | input radians; output dimensionless |
| `kakDecompose` | u: 4 x 4 matrix | `{ phase, a0, a1, c, b0, b1 }` | phase/c radians; matrices dimensionless |
| `kronFactor` | u: 4 x 4 matrix | `{ phase, a, b }` | phase radians; matrices dimensionless |
| `specialUnitary` | u: 4 x 4 matrix | `{ x, g }` | g radians; matrices dimensionless |
| `unitarityDefect` | d, u: slice | number | dimensionless |
| `traceOverlap` | d, u: slice, v: slice | complex number | dimensionless |
| `processFidelity`, `averageGateFidelity`, `averageGateInfidelity` | d, u: slice, v: slice | number | dimensionless |
| `frobeniusDistance`, `phaseInvariantDistance` | d, u: slice, v: slice | number | dimensionless |

`weylChamber` returns only the first `count` moves, each `{ kind, a, b }`, using the move codes in Module ABI. `f32` rounds each float input to f32 inside the module; every float result is an f32 value represented as a JavaScript number. `call` uses the same flat f64 ABI lists for both precisions.
`UnitaryError` has `name = "UnitaryError"`, the returned `code`, `kind = code & 255`, zero-based `position` (or -1 when absent), module `kindName`, and detail `field` and `reason`. Its message is `kindName (code N)` followed by nonempty field/reason text separated by `: `. An unknown function name or invalid matrix shape throws code 100 (`KIND.BAD_CALL`) before any module call. Core validation errors preserve their encoded argument position and detail, for example code 257 and field `d` for dimension 17. WASM traps propagate as native exceptions.

## Use from Node

Run an ES module from the repository root, using `readFileSync` to pass bytes to `load`:

```js
import { load } from './wasm/js/unitary.js';
import { readFileSync } from 'node:fs';
const m = await load(readFileSync('target/wasm32-unknown-unknown/release/ricemath_unitary_wasm.wasm'));
const g = m.f64.canonicalGate(0.1, 0.2, 0.3);
console.log(m.f64.weylCoordinates(g));
```

## npm package

`wasm/js/` is the npm package `@ricemath/unitary` (`npm install @ricemath/unitary`, Node 22 or later).
The package ships `ricemath_unitary_wasm.wasm` next to `unitary.js`; `load()` with no argument loads
that file (Node: `node:fs/promises` with `new URL(file, import.meta.url)`; browser: `fetch`).
`load(bytes)` keeps working as above.

- `wasm/build-npm.sh` builds the module and copies it, `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`
  into `wasm/js/`. These copies are git-ignored; a built `.wasm` is never committed.
- `node --test wasm/tests/package.mjs` runs the script, packs the package with `npm pack`, installs the
  tarball offline in a temporary folder, and compares `load()` and `load(bytes)` with a recorded result.
- `.github/workflows/npm.yml` publishes on a tag `npm-v*` (or a manual run) with npm trusted publishing
  (OIDC, `id-token: write`); it uses no token secret.

## Rules

- One instance is for one thread. Use a separate instance per worker; calls reuse instance storage.
- The module has no imports.
- The `f32` object rounds each float input to f32 and returns f32 values as JavaScript numbers.
- Inputs need not be exactly unitary: every real and imaginary part of `U^dagger U - I`
  must have magnitude at most `2^-10`, as specified by `PLAN.md` C4. Non-finite entries are rejected.
  `unitarityDefect` measures this defect without requiring unitarity.
- Matrices are row-major; the `|q0 q1>` basis index is `2 q0 + q1`.
  Slice functions take dimension `d` from 1 to 16 and `d * d` complex entries per slice.
- Angles, phases and Weyl coordinates are radians; other numerical results are dimensionless.
- Core error codes and detail fields equal those of [the C library](c-api.md).
  Invalid wrapper shapes or ABI encodings use the additional `bad_call` code 100.
- A Rust panic is a `WebAssembly.RuntimeError`.
- Install with `npm install @ricemath/unitary`. If the registry does not have this version, build it from the source using the npm package steps above.
- Release 0.2 functions that the C library does not export are not in the module yet.

## Tests and proof of equal bits
The gate step `WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build (f64 and f32)` follows the C library checks. It builds the release module, copies it to `target/wasm/ricemath_unitary_wasm.wasm`, and runs these three files:

- `wasm/tests/check-types.mjs` compares JavaScript exports, value declarations and the `Functions`/`Unitary` members with the loaded wrapper, and checks the private dependency-free package metadata.
- `wasm/examples/fixture_results.rs` reads both fixture tables by column name. It compares every native dispatcher result with the corresponding C entry point: result bits on success, code and field on error. Oracle columns are checked by the core tests.
- `wasm/tests/replay.mjs` checks that the module has no imports and replays every native row through its raw exports, comparing result counts and bits or error codes and fields. It also checks named wrapper members against `call`, exceptions and the core version.

The native stream has tab-separated fields `R`, precision (`f64`/`f32`), function name, row id (`file:line`), comma-separated argument bits, status code, comma-separated result bits (`-` for errors), and detail field (`-` when empty). Bits are 16-digit f64 hex, including widened f32 results. The last line is `END 738`: 369 rows per table and all 26 function names are required.

Successful checks print `types check: 3 exports, 13 declarations, 59 members match` and `wasm replay: 738 fixture rows with equal bits (f64 369, f32 369), 25 wrapper checks`. If Node or the Wasm target is absent, the step prints its `SKIPPED:` reason. The gate still finishes with `GATE GREEN` when all available checks pass.

## Example

Source: [wasm/js/example.mjs](../wasm/js/example.mjs), an ES module using only the Node standard library
and the local wrapper. After the gate builds and copies the module, run:

```sh
node wasm/js/example.mjs target/wasm/ricemath_unitary_wasm.wasm
```

It prints f64 values with `toPrecision(17)` and f32 values with `toPrecision(9)`.
The final line shows the `UnitaryError` for dimension 17; the example exits successfully.
The gate step `WebAssembly: example of docs/wasm.md, output as in the document` compares
its output with the block below. It skips when Node or the Wasm target is absent.

<!-- expected output of wasm/js/example.mjs -->
```text
rx: 0.96891242171064473 0.0000000000000000 0.0000000000000000 -0.24740395925452294
weyl: 0.29999999999999993 0.20000000000000001 0.099999999999999950
kak: -2.5589592874528697e-20 0.29999999999999993 0.20000000000000001 0.099999999999999950
process fidelity: 0.88132906917870368
weyl f32: 0.299999982 0.200000003 0.0999999791
zyz: 0.29999999999999999 0.0000000000000000 0.0000000000000000 0.0000000000000000
error: 257 1 invalid_input d must be in 1 ..= MAX_DIM
```

## Extended function numbers
These numbers are accepted by `call` and `call_f32` with the same argument encoding as above. Scalars are single f64 values; `c`, `e`, `angles` are f64 lists of the length shown; matrices are Mat2 or Mat4 as above. They are not counted by `function_count` and have no `function_name`. A matrix result is re, im pairs in row-major order.

| Number | Function | Arguments |
|---|---|---|
| 256 | xyx_angles | u: Mat2 |
| 257 | xzx_angles | u: Mat2 |
| 258 | yzy_angles | u: Mat2 |
| 259 | zsx_angles | u: Mat2 |
| 260 | psx_angles | u: Mat2 |
| 261 | rxx | theta |
| 262 | ryy | theta |
| 263 | rzz | theta |
| 264 | cphase | phi |
| 265 | fsim | theta, phi |
| 266 | controlled | u: Mat2 |
| 267 | entangling_power_from_weyl | c[3] |
| 268 | entangling_power | u: Mat4 |
| 269 | locally_equivalent | u: Mat4, v: Mat4, tol |
| 270 | operator_schmidt_from_weyl | c[3] |
| 271 | operator_entanglement_from_weyl | c[3] |
| 272 | operator_entanglement | u: Mat4 |
| 273 | diamond_distance_from_phases | phases: slice |
| 274 | diamond_distance_one_qubit | u: Mat2, v: Mat2 |
| 275 | canonical_overlap | c[3], e[3] |
| 276 | canonical_process_fidelity | c[3], e[3] |
| 277 | canonical_average_gate_infidelity | c[3], e[3] |
| 278 | three_cnot_angles | c[3] |
| 279 | three_cnot_circuit | angles[3] |
| 280 | synthesize | u: Mat4 |
| 281 | mirror_weyl_coordinates | u: Mat4 |
| 282 | mirror_from_weyl | c[3] |
| 283 | cnot_count_from_weyl | c[3], tol |
| 284 | cnot_count | u: Mat4, tol |
| 285 | is_perfect_entangler | c[3] |
