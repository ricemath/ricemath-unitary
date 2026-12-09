# @ricemath/unitary

This package calculates with one-qubit and two-qubit unitary gates: Euler angles, Weyl coordinates, KAK decomposition, entangling measures and gate fidelities.
Every number comes from the packaged `.wasm` file.
The JavaScript wrapper only moves numbers into the module and out of it.

## Install

```sh
npm install @ricemath/unitary
```

Use Node 22 or later.
The package is an ES module only.

## Example (Node)

```js
import { load } from '@ricemath/unitary';

const m = await load(); // no argument: loads the packaged .wasm file
const gate = m.f64.canonicalGate(0.1, 0.2, 0.3);
console.log(m.f64.weylCoordinates(gate).map((x) => x.toFixed(6)).join(' ')); // prints: 0.300000 0.200000 0.100000
console.log(m.f64.rx(0.5)[0][0].re.toFixed(6)); // prints: 0.968912
console.log(m.f64.cnotCount(gate, 1e-9)); // prints: 3
```

## Example (browser)

Call `load()` with no argument.
The function fetches `ricemath_unitary_wasm.wasm` from the same folder as `unitary.js`.
A bundler can move the `.wasm` file.
Then fetch the bytes yourself and pass them to `load`.
You can also pass a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/unitary';

const response = await fetch('/assets/ricemath_unitary_wasm.wasm');
const m = await load(await response.arrayBuffer());
// or: const m = await load(await WebAssembly.compileStreaming(fetch('/assets/ricemath_unitary_wasm.wasm')));
console.log(m.version);
```

## Functions

`load()` returns `{ version, exports, functionNames, f64, f32 }`.
The objects `f64` and `f32` have the same functions.
A matrix is an array of rows of `{ re, im }` objects.
A 2 x 2 matrix has one qubit. A 4 x 4 matrix has two qubits.

| Function or group | What it does |
|---|---|
| `rx`, `ry`, `rz`, `u3` | One-qubit gates. |
| `rxx`, `ryy`, `rzz`, `cphase`, `fsim`, `controlled`, `canonicalGate`, `kron` | Two-qubit gates and products. |
| `zyzAngles`, `u3Angles`, `zxzAngles`, `xyxAngles`, `xzxAngles`, `yzyAngles` | Euler angles of a one-qubit gate. |
| `zsxAngles`, `psxAngles` | Angles for the ZSX and PSX gate sets. |
| `weylCoordinates`, `weylChamber`, `makhlinInvariants`, `makhlinFromWeyl` | Weyl coordinates and Makhlin invariants. |
| `kakDecompose`, `kronFactor`, `specialUnitary` | KAK decomposition and local factors. |
| `magicBasis`, `fromMagicBasis`, `symmetricUnitaryEigen` | Magic basis and eigen decomposition. |
| `cnotCount`, `cnotCountFromWeyl`, `threeCnotAngles`, `threeCnotCircuit`, `synthesize` | CNOT counts and circuits. |
| `mirrorWeylCoordinates`, `mirrorFromWeyl`, `isPerfectEntangler`, `locallyEquivalent` | Mirror gates and equivalence tests. |
| `entanglingPower`, `entanglingPowerFromWeyl`, `operatorEntanglement`, `operatorEntanglementFromWeyl`, `operatorSchmidtFromWeyl` | Entangling measures. |
| `canonicalOverlap`, `canonicalProcessFidelity`, `canonicalAverageGateInfidelity` | Measures for canonical gates. |
| `diamondDistanceFromPhases`, `diamondDistanceOneQubit` | Diamond distance. |
| `processFidelity`, `averageGateFidelity`, `averageGateInfidelity`, `traceOverlap`, `frobeniusDistance`, `phaseInvariantDistance`, `unitarityDefect` | Slice functions: give the dimension `d` and flat lists of complex numbers. |
| `call(name, args)` | Call a function by name with a list of numbers. |

The package also exports `KIND`, `UnitaryError`, `WASM_FILE` and `load`.

## Errors

A bad input throws `UnitaryError`.
It has the fields `code`, `kind`, `kindName`, `position`, `field` and `reason`.
The `kind` is `code & 255`.
The `position` is the zero-based argument position, or -1 when none is known.
`KIND` holds the kinds: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5 and `BAD_CALL` 100.
An unknown function name or a wrong matrix shape throws code 100 before the module runs.
This code prints `UnitaryError 257 invalid_input (code 257): d: must be in 1 ..= MAX_DIM`:

```js
try {
  m.f64.unitarityDefect(17, []);
} catch (e) {
  console.log(e.name, e.code, e.message);
}
```

## Numbers and accuracy

A number is a JavaScript number. A complex number is `{ re, im }`.
Angles are in radians.
`f64` uses 64-bit floating-point arithmetic in the module. `f32` uses 32-bit arithmetic, and the result is widened to a JavaScript number.
The largest tested error bound of each function is 32 `eps * scale`.
The exceptions are `specialUnitary` in `f64` (64) and `averageGateInfidelity` (512 in `f32`, 268435456 in `f64`).
The tests compare every result with the native library, bit for bit, and with values from mpmath at 60 digits.

## Documentation

The full documentation is at https://github.com/ricemath/ricemath-unitary/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`).
