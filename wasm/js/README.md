# @ricemath/unitary, for JavaScript and TypeScript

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

This package runs the library as a WebAssembly module (a small program that Node and browsers run at near native speed). Every number comes from the packaged `.wasm` file. The JavaScript code only moves numbers into the module and out of it. TypeScript types are in `unitary.d.ts`.

## Install

```sh
npm install @ricemath/unitary
```

- Version 0.1.1 is on npm (released 2026-12-12).
- Use Node 22 or later, or a browser that runs WebAssembly.
- The package is an ES module only. Use `import`, not `require`.
- Import line: `import { load } from '@ricemath/unitary';`
- `load()` is an `async` function. It returns the library, so use `await`.

## Quick start

This program runs in Node. It makes a two-qubit gate, reads its Weyl coordinates, makes a one-qubit gate and counts the CNOT gates that the first gate needs.

```js
import { load } from '@ricemath/unitary';

const m = await load();
const gate = m.f64.canonicalGate(0.1, 0.2, 0.3);
console.log(m.f64.weylCoordinates(gate).map((x) => x.toFixed(6)).join(' '));
console.log(m.f64.rx(0.5)[0][0].re.toFixed(6));
console.log(m.f64.cnotCount(gate, 1e-9));
```

Printed result:

```text
0.300000 0.200000 0.100000
0.968912
3
```

This program shows an error. A bad input throws `UnitaryError`.

```js
import { load } from '@ricemath/unitary';

const m = await load();
try {
  m.f64.unitarityDefect(17, []);
} catch (e) {
  console.log(e.name, e.code, e.message);
}
```

Printed result:

```text
UnitaryError 257 invalid_input (code 257): d: must be in 1 ..= MAX_DIM
```

This program runs in a browser. Call `load()` with no argument and the function fetches `ricemath_unitary_wasm.wasm` from the same folder as `unitary.js`.
A bundler can move the `.wasm` file.
Then fetch the bytes yourself and pass them to `load`.
You can also pass a compiled `WebAssembly.Module`.
The test does not run this block, because it needs a browser.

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
`f64` uses 64-bit numbers in the module. `f32` uses 32-bit numbers.
The package also exports `KIND`, `UnitaryError`, `WASM_FILE` and `load`.

| Function | What it does |
|---|---|
| [`rx`](#rx) | Builds the gate that turns one qubit about the X axis by an angle that you give. |
| [`ry`](#ry) | Builds the gate that turns one qubit about the Y axis by an angle that you give. |
| [`rz`](#rz) | Builds the gate that turns one qubit about the Z axis by an angle that you give. |
| [`u3`](#u3) | Builds any one-qubit gate from three angles. |
| [`canonicalGate`](#canonicalgate) | Builds the core part of a two-qubit gate from three numbers. |
| [`kron`](#kron) | Puts two one-qubit gates side by side and gives one two-qubit gate. |
| [`specialUnitary`](#specialunitary) | Removes the global phase of a two-qubit gate, so that its determinant is 1. |
| [`magicBasis`](#magicbasis) | Writes a two-qubit gate in the magic basis. |
| [`fromMagicBasis`](#frommagicbasis) | Takes a gate that is written in the magic basis and gives it back in the usual basis. |
| [`symmetricUnitaryEigen`](#symmetricunitaryeigen) | Finds the hidden phases of a symmetric two-qubit matrix. |
| [`unitarityDefect`](#unitaritydefect) | Tells you how far a matrix is from a valid gate. |
| [`traceOverlap`](#traceoverlap) | Gives one complex number that tells how much two gates agree. |
| [`processFidelity`](#processfidelity) | Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1. |
| [`averageGateFidelity`](#averagegatefidelity) | Gives the average score of a real gate over all input states. |
| [`averageGateInfidelity`](#averagegateinfidelity) | Gives the size of the error of a real gate, as a number near 0 when the gate is good. |
| [`frobeniusDistance`](#frobeniusdistance) | Tells you how far apart two gates are, as a plain distance. A global phase counts as a difference. |
| [`phaseInvariantDistance`](#phaseinvariantdistance) | Tells you how far apart two gates are, and it ignores the global phase. |
| [`zyzAngles`](#zyzangles) | Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. |
| [`u3Angles`](#u3angles) | Gives the three angles that you need for the `u3` gate to make the same gate. |
| [`zxzAngles`](#zxzangles) | Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. |
| [`weylChamber`](#weylchamber) | Moves four phases into the Weyl chamber and gives the three coordinates of the gate. |
| [`weylCoordinates`](#weylcoordinates) | Tells where a two-qubit gate is in the Weyl chamber. |
| [`makhlinInvariants`](#makhlininvariants) | Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference. |
| [`makhlinFromWeyl`](#makhlinfromweyl) | Turns the three Weyl coordinates of a gate into its three Makhlin numbers. |
| [`kakDecompose`](#kakdecompose) | Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. |
| [`kronFactor`](#kronfactor) | Splits a two-qubit gate that does not entangle into its two one-qubit gates. |

#### Build gates

### `rx`

- **In plain words:** Builds the gate that turns one qubit about the X axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `m.f64.rx(theta)`. The same call exists as `m.f32.rx(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | `number` | radians | Turn angle. | Finite |

- **Result:** `Matrix` (2 x 2): a unitary gate.
- **Errors:**
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
- **Single precision:** `m.f32.rx` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const g = m.f64.rx(0.5);
console.log(g[0][0].re.toFixed(6), g[0][1].im.toFixed(6));
```

Printed result:

```text
0.968912 -0.247404
```

- **Method:** It forms cos(theta/2) and sin(theta/2) and puts them in the matrix of the X turn.

### `ry`

- **In plain words:** Builds the gate that turns one qubit about the Y axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `m.f64.ry(theta)`. The same call exists as `m.f32.ry(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | `number` | radians | Turn angle. | Finite |

- **Result:** `Matrix` (2 x 2): a unitary gate with real entries (`im` is 0).
- **Errors:**
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
- **Single precision:** `m.f32.ry` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const g = m.f64.ry(0.5);
console.log(g[0][0].re.toFixed(6), g[1][0].re.toFixed(6));
```

Printed result:

```text
0.968912 0.247404
```

- **Method:** It forms cos(theta/2) and sin(theta/2) and puts them in the matrix of the Y turn.

### `rz`

- **In plain words:** Builds the gate that turns one qubit about the Z axis by an angle that you give. You need it when you build a circuit from simple turns.

- **Call:** `m.f64.rz(theta)`. The same call exists as `m.f32.rz(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | `number` | radians | Turn angle. | Finite |

- **Result:** `Matrix` (2 x 2): a unitary gate. Only the diagonal has values.
- **Errors:**
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
- **Single precision:** `m.f32.rz` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const g = m.f64.rz(0.5);
console.log(g[0][0].re.toFixed(6), g[0][0].im.toFixed(6), g[0][1].re);
```

Printed result:

```text
0.968912 -0.247404 0
```

- **Method:** It forms cos(theta/2) and sin(theta/2) and puts them on the diagonal as a phase pair.

### `u3`

- **In plain words:** Builds any one-qubit gate from three angles. You need it when a machine takes gates in the form of three angles.

- **Call:** `m.f64.u3(theta, phi, lambda)`. The same call exists as `m.f32.u3(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `theta` | `number` | radians | How far the gate turns. | Finite |
  | `phi` | `number` | radians | Angle of the first phase. | Finite |
  | `lambda` | `number` | radians | Angle of the second phase. | Finite |

- **Result:** `Matrix` (2 x 2): a unitary gate.
- **Errors:**
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
- **Single precision:** `m.f32.u3` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const g = m.f64.u3(0.5, 0.2, 0.1);
console.log(g[0][0].re.toFixed(6), g[1][1].re.toFixed(6));
```

Printed result:

```text
0.968912 0.925637
```

- **Method:** It writes the standard three-angle matrix with cos(theta/2), sin(theta/2) and the two phases.

### `canonicalGate`

- **In plain words:** Builds the core part of a two-qubit gate from three numbers. You need it to make a test gate, or to put back the core part after a KAK decomposition.

- **Call:** `m.f64.canonicalGate(a, b, c)`. The same call exists as `m.f32.canonicalGate(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `number` | radians | Strength of the XX interaction. | Finite |
  | `b` | `number` | radians | Strength of the YY interaction. | Finite |
  | `c` | `number` | radians | Strength of the ZZ interaction. | Finite |

- **Result:** `Matrix` (4 x 4): a unitary gate.
- **Errors:**
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
- **Single precision:** `m.f32.canonicalGate` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const g = m.f64.canonicalGate(0.1, 0.2, 0.3);
console.log(g.length, g[0][0].re.toFixed(6), g[0][0].im.toFixed(6));
```

Printed result:

```text
4 0.950564 0.294044
```

- **Method:** It writes the matrix of exp(i (a XX + b YY + c ZZ)) in closed form.

### `kron`

- **In plain words:** Puts two one-qubit gates side by side and gives one two-qubit gate. You need it when two gates act at the same time on two different qubits.

- **Call:** `m.f64.kron(a, b)`. The same call exists as `m.f32.kron(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `Matrix` (2 x 2) | none | Acts on the first qubit. | Finite entries |
  | `b` | `Matrix` (2 x 2) | none | Acts on the second qubit. | Finite entries |

- **Result:** `Matrix` (4 x 4): the Kronecker product of `a` and `b`.
- **Errors:**
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
  - `UnitaryError`, code 100 (`bad_call`), reason `expected m2`. Cause: The argument is not a 2 x 2 array of `{ re, im }` objects. The error comes before the module runs. Correct it: Pass 2 rows with 2 `{ re, im }` objects each.
  - No error for a matrix that is not unitary. Cause: The function does not check that the matrices are unitary. Correct it: Nothing to correct.
- **Single precision:** `m.f32.kron` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const g = m.f64.kron(m.f64.rx(0.5), m.f64.rz(0.3));
console.log(g.length, g[0][0].re.toFixed(6));
```

Printed result:

```text
4 0.958033
```

- **Method:** It multiplies each entry of `a` by the whole matrix `b`.

#### Change the form of a gate

### `specialUnitary`

- **In plain words:** Removes the global phase of a two-qubit gate, so that its determinant is 1. You need it before work that needs this form. It also cleans a gate that has small rounding errors.

- **Call:** `m.f64.specialUnitary(u)`. The same call exists as `m.f32.specialUnitary(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `Matrix` (4 x 4) | none | The gate. | Finite; unitary within 2^-10 |

- **Result:** An object `{ x, g }`. `x` is a 4 x 4 `Matrix` with determinant 1. `g` is a `number`: the removed phase in radians, from -pi/4 to pi/4.
- **Errors:**
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
  - `UnitaryError`, kind `invalid_input`, field `u` (code 257 for the first argument), reason `must be unitary`. Cause: The matrix is not unitary within 2^-10 (about 0.001). Correct it: Pass a valid gate.
  - `UnitaryError`, code 100 (`bad_call`), reason `expected m4`. Cause: The argument is not a 4 x 4 array of `{ re, im }` objects. The error comes before the module runs. Correct it: Pass 4 rows with 4 `{ re, im }` objects each.
  - `UnitaryError` (read `kindName`). Cause: A step of the method does not converge. Correct it: Check that the input is a valid gate.
- **Single precision:** `m.f32.specialUnitary` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const gate = m.f64.canonicalGate(0.1, 0.2, 0.3);
const r = m.f64.specialUnitary(gate);
console.log(r.g.toFixed(6), r.x.length);
```

Printed result:

```text
-0.000000 4
```

- **Method:** It cleans the matrix with a repeated step and then divides by the fourth root of its determinant.

### `magicBasis`

- **In plain words:** Writes a two-qubit gate in the magic basis. You need it when you study how much a gate entangles the qubits.

- **Call:** `m.f64.magicBasis(u)`. The same call exists as `m.f32.magicBasis(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `Matrix` (4 x 4) | none | The gate. | Finite entries; it need not be unitary |

- **Result:** `Matrix` (4 x 4): the same gate in the magic basis.
- **Errors:**
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
  - `UnitaryError`, code 100 (`bad_call`), reason `expected m4`. Cause: The argument is not a 4 x 4 array of `{ re, im }` objects. The error comes before the module runs. Correct it: Pass 4 rows with 4 `{ re, im }` objects each.
- **Single precision:** `m.f32.magicBasis` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const f = (x) => x.toFixed(6);
const gate = m.f64.canonicalGate(0.1, 0.2, 0.3);
const y = m.f64.magicBasis(gate);
console.log(f(y[0][0].re), f(y[0][0].im), f(y[0][1].re));
```

Printed result:

```text
0.980067 0.198669 0.000000
```

- **Method:** It multiplies by the fixed change-of-basis matrix on the left and its inverse on the right.

### `fromMagicBasis`

- **In plain words:** Takes a gate that is written in the magic basis and gives it back in the usual basis. You need it to undo `magic_basis`.

- **Call:** `m.f64.fromMagicBasis(y)`. The same call exists as `m.f32.fromMagicBasis(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `y` | `Matrix` (4 x 4) | none | A gate in the magic basis. | Finite entries |

- **Result:** `Matrix` (4 x 4): the gate in the usual basis.
- **Errors:**
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
  - `UnitaryError`, code 100 (`bad_call`), reason `expected m4`. Cause: The argument is not a 4 x 4 array of `{ re, im }` objects. The error comes before the module runs. Correct it: Pass 4 rows with 4 `{ re, im }` objects each.
- **Single precision:** `m.f32.fromMagicBasis` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const gate = m.f64.canonicalGate(0.1, 0.2, 0.3);
const back = m.f64.fromMagicBasis(m.f64.magicBasis(gate));
console.log(Math.abs(back[0][0].re - gate[0][0].re) < 1e-12);
```

Printed result:

```text
true
```

- **Method:** It multiplies by the inverse of the change-of-basis matrix on the left and the matrix itself on the right.

### `symmetricUnitaryEigen`

- **In plain words:** Finds the hidden phases of a symmetric two-qubit matrix. You need it as a step to find the Weyl chamber point of a gate.

- **Call:** `m.f64.symmetricUnitaryEigen(m)`. The same call exists as `m.f32.symmetricUnitaryEigen(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `Matrix` (4 x 4) | none | A symmetric unitary matrix. | Unitary within 2^-10; mirror entries differ by at most 2^-10 |

- **Result:** A `SymmetricEigen` object: `phases` (4 numbers in radians, small to large, from -pi to pi) and `o` (a real 4 x 4 array: the matching directions are its columns).
- **Errors:**
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
  - `UnitaryError`, kind `invalid_input`, field `u` (code 257 for the first argument), reason `must be unitary`. Cause: The matrix is not unitary within 2^-10 (about 0.001). Correct it: Pass a valid gate.
  - `UnitaryError`, kind `invalid_input`. Cause: The matrix is not symmetric within 2^-10. Correct it: Pass a symmetric matrix.
  - `UnitaryError`, code 100 (`bad_call`), reason `expected m4`. Cause: The argument is not a 4 x 4 array of `{ re, im }` objects. The error comes before the module runs. Correct it: Pass 4 rows with 4 `{ re, im }` objects each.
- **Single precision:** `m.f32.symmetricUnitaryEigen` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const f = (x) => x.toFixed(6);
const r = m.f64.symmetricUnitaryEigen(m.f64.controlled(m.f64.rx(1)));
console.log(r.phases.map(f).join(' '));
```

Printed result:

```text
-0.500000 0.000000 0.000000 0.500000
```

- **Method:** It runs a joint Jacobi method on the real part and the imaginary part at the same time.

#### Check and compare gates

### `unitarityDefect`

- **In plain words:** Tells you how far a matrix is from a valid gate. You need it to see if a matrix is good enough before you use it.

- **Call:** `m.f64.unitarityDefect(d, u)`. The same call exists as `m.f32.unitarityDefect(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `number` | none | Side of the matrix. It is not the number of qubits. | 1 to 16 |
  | `u` | `Complex[]` | none | d times d complex numbers, row-major. | Finite |

- **Result:** A `number` with no unit. 0 means the matrix is exactly unitary. The other functions accept a matrix when the number is at most 2^-10.
- **Errors:**
  - `UnitaryError`, kind `invalid_input`, field `d` (code 257), reason `must be in 1 ..= MAX_DIM`. Cause: `d` is 0 or more than 16. Correct it: Give `d` from 1 to 16.
  - `UnitaryError`, kind `invalid_input`, reason `has the wrong length` (code 513 for the second argument). Cause: The length of a list is not d times d. Correct it: Give a list with d times d entries.
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
- **Single precision:** `m.f32.unitarityDefect` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const u = m.f64.rx(0.5).flat();
console.log(m.f64.unitarityDefect(2, u) < 1e-15);
```

Printed result:

```text
true
```

- **Method:** It finds the largest real or imaginary part of the matrix (U-dagger times U) minus the identity.

### `traceOverlap`

- **In plain words:** Gives one complex number that tells how much two gates agree. You need it as a base for the other scores.

- **Call:** `m.f64.traceOverlap(d, u, v)`. The same call exists as `m.f32.traceOverlap(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `number` | none | Side of the matrices. It is not the number of qubits. | 1 to 16 |
  | `u` | `Complex[]` | none | The wanted gate: d times d complex numbers, row-major (the rows one after the other). | Finite; unitary within 2^-10 |
  | `v` | `Complex[]` | none | The second gate, in the same form. | Finite; unitary within 2^-10 |

- **Result:** A `Complex`. Its size is from 0 to d. The size is d when the gates are the same up to a global phase.
- **Errors:**
  - `UnitaryError`, kind `invalid_input`, field `d` (code 257), reason `must be in 1 ..= MAX_DIM`. Cause: `d` is 0 or more than 16. Correct it: Give `d` from 1 to 16.
  - `UnitaryError`, kind `invalid_input`, reason `has the wrong length` (code 513 for the second argument). Cause: The length of a list is not d times d. Correct it: Give a list with d times d entries.
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
  - `UnitaryError`, kind `invalid_input`, field `u` (code 257 for the first argument), reason `must be unitary`. Cause: The matrix is not unitary within 2^-10 (about 0.001). Correct it: Pass a valid gate.
- **Single precision:** `m.f32.traceOverlap` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const f = (x) => x.toFixed(6);
const u = m.f64.rx(0.5).flat();
const v = m.f64.rx(0.6).flat();
const t = m.f64.traceOverlap(2, u, v);
console.log(f(t.re), f(t.im));
```

Printed result:

```text
1.997501 0.000000
```

- **Method:** It sums the diagonal of (U-dagger times V).

### `processFidelity`

- **In plain words:** Answers the question "how well does the real gate match the wanted gate?" with a score from 0 to 1. You need it to rate a gate that a machine did.

- **Call:** `m.f64.processFidelity(d, u, v)`. The same call exists as `m.f32.processFidelity(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `number` | none | Side of the matrices. It is not the number of qubits. | 1 to 16 |
  | `u` | `Complex[]` | none | The wanted gate: d times d complex numbers, row-major (the rows one after the other). | Finite; unitary within 2^-10 |
  | `v` | `Complex[]` | none | The second gate, in the same form. | Finite; unitary within 2^-10 |

- **Result:** A `number` from 0 to 1. 1 means the gates are the same up to a global phase.
- **Errors:**
  - `UnitaryError`, kind `invalid_input`, field `d` (code 257), reason `must be in 1 ..= MAX_DIM`. Cause: `d` is 0 or more than 16. Correct it: Give `d` from 1 to 16.
  - `UnitaryError`, kind `invalid_input`, reason `has the wrong length` (code 513 for the second argument). Cause: The length of a list is not d times d. Correct it: Give a list with d times d entries.
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
  - `UnitaryError`, kind `invalid_input`, field `u` (code 257 for the first argument), reason `must be unitary`. Cause: The matrix is not unitary within 2^-10 (about 0.001). Correct it: Pass a valid gate.
- **Single precision:** `m.f32.processFidelity` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const f = (x) => x.toFixed(6);
const u = m.f64.rx(0.5).flat();
const v = m.f64.rx(0.6).flat();
console.log(f(m.f64.processFidelity(2, u, v)));
```

Printed result:

```text
0.997502
```

- **Method:** It squares the size of the trace overlap and divides by d squared.

### `averageGateFidelity`

- **In plain words:** Gives the average score of a real gate over all input states. You need it when a paper or a machine report uses this score.

- **Call:** `m.f64.averageGateFidelity(d, u, v)`. The same call exists as `m.f32.averageGateFidelity(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `number` | none | Side of the matrices. It is not the number of qubits. | 1 to 16 |
  | `u` | `Complex[]` | none | The wanted gate: d times d complex numbers, row-major (the rows one after the other). | Finite; unitary within 2^-10 |
  | `v` | `Complex[]` | none | The second gate, in the same form. | Finite; unitary within 2^-10 |

- **Result:** A `number` from 0 to 1. 1 means the gates are the same up to a global phase.
- **Errors:**
  - `UnitaryError`, kind `invalid_input`, field `d` (code 257), reason `must be in 1 ..= MAX_DIM`. Cause: `d` is 0 or more than 16. Correct it: Give `d` from 1 to 16.
  - `UnitaryError`, kind `invalid_input`, reason `has the wrong length` (code 513 for the second argument). Cause: The length of a list is not d times d. Correct it: Give a list with d times d entries.
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
  - `UnitaryError`, kind `invalid_input`, field `u` (code 257 for the first argument), reason `must be unitary`. Cause: The matrix is not unitary within 2^-10 (about 0.001). Correct it: Pass a valid gate.
- **Single precision:** `m.f32.averageGateFidelity` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const f = (x) => x.toFixed(6);
const u = m.f64.rx(0.5).flat();
const v = m.f64.rx(0.6).flat();
console.log(f(m.f64.averageGateFidelity(2, u, v)));
```

Printed result:

```text
0.998335
```

- **Method:** It uses the formula (d times the process fidelity plus 1) divided by (d plus 1).

### `averageGateInfidelity`

- **In plain words:** Gives the size of the error of a real gate, as a number near 0 when the gate is good. You need it for small errors, where a fidelity near 1 loses digits.

- **Call:** `m.f64.averageGateInfidelity(d, u, v)`. The same call exists as `m.f32.averageGateInfidelity(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `number` | none | Side of the matrices. It is not the number of qubits. | 1 to 16 |
  | `u` | `Complex[]` | none | The wanted gate: d times d complex numbers, row-major (the rows one after the other). | Finite; unitary within 2^-10 |
  | `v` | `Complex[]` | none | The second gate, in the same form. | Finite; unitary within 2^-10 |

- **Result:** A `number` from 0 to 1. 0 means the gates are the same up to a global phase.
- **Errors:**
  - `UnitaryError`, kind `invalid_input`, field `d` (code 257), reason `must be in 1 ..= MAX_DIM`. Cause: `d` is 0 or more than 16. Correct it: Give `d` from 1 to 16.
  - `UnitaryError`, kind `invalid_input`, reason `has the wrong length` (code 513 for the second argument). Cause: The length of a list is not d times d. Correct it: Give a list with d times d entries.
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
  - `UnitaryError`, kind `invalid_input`, field `u` (code 257 for the first argument), reason `must be unitary`. Cause: The matrix is not unitary within 2^-10 (about 0.001). Correct it: Pass a valid gate.
- **Single precision:** `m.f32.averageGateInfidelity` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const f = (x) => x.toFixed(6);
const u = m.f64.rx(0.5).flat();
const v = m.f64.rx(0.6).flat();
console.log(m.f64.averageGateInfidelity(2, u, v).toExponential(4));
```

Printed result:

```text
1.6653e-3
```

- **Method:** It computes 1 minus the average gate fidelity in a way that keeps the digits when the error is small.

### `frobeniusDistance`

- **In plain words:** Tells you how far apart two gates are, as a plain distance. A global phase counts as a difference. You need it when the phase matters.

- **Call:** `m.f64.frobeniusDistance(d, u, v)`. The same call exists as `m.f32.frobeniusDistance(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `number` | none | Side of the matrices. It is not the number of qubits. | 1 to 16 |
  | `u` | `Complex[]` | none | The wanted gate: d times d complex numbers, row-major (the rows one after the other). | Finite; unitary within 2^-10 |
  | `v` | `Complex[]` | none | The second gate, in the same form. | Finite; unitary within 2^-10 |

- **Result:** A `number` with no unit, 0 or more. It is 0 only when the matrices are equal.
- **Errors:**
  - `UnitaryError`, kind `invalid_input`, field `d` (code 257), reason `must be in 1 ..= MAX_DIM`. Cause: `d` is 0 or more than 16. Correct it: Give `d` from 1 to 16.
  - `UnitaryError`, kind `invalid_input`, reason `has the wrong length` (code 513 for the second argument). Cause: The length of a list is not d times d. Correct it: Give a list with d times d entries.
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
  - `UnitaryError`, kind `invalid_input`, field `u` (code 257 for the first argument), reason `must be unitary`. Cause: The matrix is not unitary within 2^-10 (about 0.001). Correct it: Pass a valid gate.
- **Single precision:** `m.f32.frobeniusDistance` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const f = (x) => x.toFixed(6);
const u = m.f64.rx(0.5).flat();
const v = m.f64.rx(0.6).flat();
console.log(f(m.f64.frobeniusDistance(2, u, v)));
```

Printed result:

```text
0.070703
```

- **Method:** It takes the square root of the sum of the squared sizes of the entries of U minus V.

### `phaseInvariantDistance`

- **In plain words:** Tells you how far apart two gates are, and it ignores the global phase. You need it when two gates that differ only by a global phase are the same for you.

- **Call:** `m.f64.phaseInvariantDistance(d, u, v)`. The same call exists as `m.f32.phaseInvariantDistance(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `number` | none | Side of the matrices. It is not the number of qubits. | 1 to 16 |
  | `u` | `Complex[]` | none | The wanted gate: d times d complex numbers, row-major (the rows one after the other). | Finite; unitary within 2^-10 |
  | `v` | `Complex[]` | none | The second gate, in the same form. | Finite; unitary within 2^-10 |

- **Result:** A `number` with no unit, 0 or more. It is 0 when the gates are the same up to a global phase.
- **Errors:**
  - `UnitaryError`, kind `invalid_input`, field `d` (code 257), reason `must be in 1 ..= MAX_DIM`. Cause: `d` is 0 or more than 16. Correct it: Give `d` from 1 to 16.
  - `UnitaryError`, kind `invalid_input`, reason `has the wrong length` (code 513 for the second argument). Cause: The length of a list is not d times d. Correct it: Give a list with d times d entries.
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
  - `UnitaryError`, kind `invalid_input`, field `u` (code 257 for the first argument), reason `must be unitary`. Cause: The matrix is not unitary within 2^-10 (about 0.001). Correct it: Pass a valid gate.
- **Single precision:** `m.f32.phaseInvariantDistance` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const f = (x) => x.toFixed(6);
const u = m.f64.rx(0.5).flat();
const v = m.f64.rx(0.6).flat();
console.log(f(m.f64.phaseInvariantDistance(2, u, v)));
```

Printed result:

```text
0.070703
```

- **Method:** It computes the square root of 2 times (d minus the size of the trace overlap) in a way that keeps the digits near 0.

#### Euler angles of a one-qubit gate

### `zyzAngles`

- **In plain words:** Splits a one-qubit gate into a turn about Z, a turn about Y and a second turn about Z. You need it when a machine can do only these turns.

- **Call:** `m.f64.zyzAngles(u)`. The same call exists as `m.f32.zyzAngles(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `Matrix` (2 x 2) | none | The gate. | Finite; unitary within 2^-10 |

- **Result:** An `EulerAngles` object: `theta`, `phi`, `lambda` and `phase`, all `number`, in radians. `theta` is from 0 to pi. The others are from -pi (not included) to pi.
- **Errors:**
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
  - `UnitaryError`, kind `invalid_input`, field `u` (code 257 for the first argument), reason `must be unitary`. Cause: The matrix is not unitary within 2^-10 (about 0.001). Correct it: Pass a valid gate.
  - `UnitaryError`, code 100 (`bad_call`), reason `expected m2`. Cause: The argument is not a 2 x 2 array of `{ re, im }` objects. The error comes before the module runs. Correct it: Pass 2 rows with 2 `{ re, im }` objects each.
- **Single precision:** `m.f32.zyzAngles` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const show = (o) => Object.entries(o).map(([k, v]) => `${k}=${v.toFixed(6)}`).join(' ');
const a = m.f64.zyzAngles(m.f64.u3(0.5, 0.2, 0.1));
console.log(show(a));
```

Printed result:

```text
theta=0.500000 phi=0.200000 lambda=0.100000 phase=0.150000
```

- **Method:** It removes the global phase with the determinant and reads the angles from the entries.

### `u3Angles`

- **In plain words:** Gives the three angles that you need for the `u3` gate to make the same gate. You need it when a machine takes gates as `u3`.

- **Call:** `m.f64.u3Angles(u)`. The same call exists as `m.f32.u3Angles(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `Matrix` (2 x 2) | none | The gate. | Finite; unitary within 2^-10 |

- **Result:** An `EulerAngles` object: `theta`, `phi`, `lambda` and `phase`, all `number`, in radians. `theta`, `phi` and `lambda` go into `u3`. `phase` is the global phase that is left.
- **Errors:**
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
  - `UnitaryError`, kind `invalid_input`, field `u` (code 257 for the first argument), reason `must be unitary`. Cause: The matrix is not unitary within 2^-10 (about 0.001). Correct it: Pass a valid gate.
  - `UnitaryError`, code 100 (`bad_call`), reason `expected m2`. Cause: The argument is not a 2 x 2 array of `{ re, im }` objects. The error comes before the module runs. Correct it: Pass 2 rows with 2 `{ re, im }` objects each.
- **Single precision:** `m.f32.u3Angles` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const show = (o) => Object.entries(o).map(([k, v]) => `${k}=${v.toFixed(6)}`).join(' ');
const a = m.f64.u3Angles(m.f64.u3(0.5, 0.2, 0.1));
console.log(show(a));
```

Printed result:

```text
theta=0.500000 phi=0.200000 lambda=0.100000 phase=0.000000
```

- **Method:** It takes the Z-Y-Z angles and moves a part of the phase into the global phase.

### `zxzAngles`

- **In plain words:** Splits a one-qubit gate into a turn about Z, a turn about X and a second turn about Z. You need it when a machine can do only these turns.

- **Call:** `m.f64.zxzAngles(u)`. The same call exists as `m.f32.zxzAngles(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `Matrix` (2 x 2) | none | The gate. | Finite; unitary within 2^-10 |

- **Result:** An `EulerAngles` object: `theta`, `phi`, `lambda` and `phase`, all `number`, in radians.
- **Errors:**
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
  - `UnitaryError`, kind `invalid_input`, field `u` (code 257 for the first argument), reason `must be unitary`. Cause: The matrix is not unitary within 2^-10 (about 0.001). Correct it: Pass a valid gate.
  - `UnitaryError`, code 100 (`bad_call`), reason `expected m2`. Cause: The argument is not a 2 x 2 array of `{ re, im }` objects. The error comes before the module runs. Correct it: Pass 2 rows with 2 `{ re, im }` objects each.
- **Single precision:** `m.f32.zxzAngles` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const show = (o) => Object.entries(o).map(([k, v]) => `${k}=${v.toFixed(6)}`).join(' ');
const a = m.f64.zxzAngles(m.f64.u3(0.5, 0.2, 0.1));
console.log(show(a));
```

Printed result:

```text
theta=0.500000 phi=1.770796 lambda=-1.470796 phase=0.150000
```

- **Method:** It uses the Z-Y-Z split and moves the axis of the middle turn from Y to X.

#### Two-qubit gates

### `weylChamber`

- **In plain words:** Moves four phases into the Weyl chamber and gives the three coordinates of the gate. You need it when you already have the phases and want the coordinates.

- **Call:** `m.f64.weylChamber(phases)`. The same call exists as `m.f32.weylChamber(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `phases` | `number[]` (4 numbers) | radians | Four phases, in any order. | Finite; half of their sum within 2^-10 of a multiple of pi |

- **Result:** A `ChamberReduction` object: `c` (3 coordinates, largest first, radians), `moves` (the steps), and the middle values `theta`, `raw` and `count`.
- **Errors:**
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
  - `UnitaryError`, kind `invalid_input`, field `phases` (code 257), reason `must be the phases of a matrix of determinant 1`. Cause: Half of the sum is not within 2^-10 of a multiple of pi. Correct it: Pass phases that come from a matrix of determinant 1.
  - `UnitaryError`, code 100 (`bad_call`), reason `expected v4`. Cause: The argument is not a list of 4 numbers. Correct it: Pass 4 numbers.
- **Single precision:** `m.f32.weylChamber` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const f = (x) => x.toFixed(6);
const r = m.f64.weylChamber([-0.5, 0, 0, 0.5]);
console.log(r.c.map(f).join(' '), r.count);
```

Printed result:

```text
0.125000 0.125000 0.000000 1
```

- **Method:** It applies a short list of steps that fold the point into the chamber.

### `weylCoordinates`

- **In plain words:** Tells where a two-qubit gate is in the Weyl chamber. You need it to know how much the gate entangles the qubits, or to see if two gates are the same up to one-qubit gates.

- **Call:** `m.f64.weylCoordinates(u)`. The same call exists as `m.f32.weylCoordinates(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `Matrix` (4 x 4) | none | The gate. | Finite; unitary within 2^-10 |

- **Result:** `number[]`: 3 numbers `c0`, `c1`, `c2` in radians, with c0 at most pi/4, c0 at least c1, and c1 at least the size of c2. The identity gives 0, 0, 0.
- **Errors:**
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
  - `UnitaryError`, kind `invalid_input`, field `u` (code 257 for the first argument), reason `must be unitary`. Cause: The matrix is not unitary within 2^-10 (about 0.001). Correct it: Pass a valid gate.
  - `UnitaryError`, code 100 (`bad_call`), reason `expected m4`. Cause: The argument is not a 4 x 4 array of `{ re, im }` objects. The error comes before the module runs. Correct it: Pass 4 rows with 4 `{ re, im }` objects each.
  - `UnitaryError` (read `kindName`). Cause: A step of the method does not converge. Correct it: Check that the input is a valid gate.
- **Single precision:** `m.f32.weylCoordinates` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const f = (x) => x.toFixed(6);
const gate = m.f64.canonicalGate(0.1, 0.2, 0.3);
console.log(m.f64.weylCoordinates(gate).map(f).join(' '));
```

Printed result:

```text
0.300000 0.200000 0.100000
```

- **Method:** It removes the global phase, changes to the magic basis, finds the phases of the matrix and folds them into the chamber.

### `makhlinInvariants`

- **In plain words:** Gives three numbers that are the same for two gates when one-qubit gates around them are the only difference. You need it to test if two two-qubit gates are of the same kind.

- **Call:** `m.f64.makhlinInvariants(u)`. The same call exists as `m.f32.makhlinInvariants(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `Matrix` (4 x 4) | none | The gate. | Finite; unitary within 2^-10 |

- **Result:** `number[]`: 3 numbers with no unit: the real part of G1, the imaginary part of G1 and G2. The identity gives 1, 0, 3.
- **Errors:**
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
  - `UnitaryError`, kind `invalid_input`, field `u` (code 257 for the first argument), reason `must be unitary`. Cause: The matrix is not unitary within 2^-10 (about 0.001). Correct it: Pass a valid gate.
  - `UnitaryError`, code 100 (`bad_call`), reason `expected m4`. Cause: The argument is not a 4 x 4 array of `{ re, im }` objects. The error comes before the module runs. Correct it: Pass 4 rows with 4 `{ re, im }` objects each.
- **Single precision:** `m.f32.makhlinInvariants` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const f = (x) => x.toFixed(6);
const gate = m.f64.canonicalGate(0.1, 0.2, 0.3);
console.log(m.f64.makhlinInvariants(gate).map(f).join(' '));
```

Printed result:

```text
0.553163 0.065092 1.980125
```

- **Method:** It forms the matrix in the magic basis and takes two traces of its symmetric product.

### `makhlinFromWeyl`

- **In plain words:** Turns the three Weyl coordinates of a gate into its three Makhlin numbers. You need it when you have the coordinates and not the matrix.

- **Call:** `m.f64.makhlinFromWeyl(c)`. The same call exists as `m.f32.makhlinFromWeyl(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | `number[]` (3 numbers) | radians | The Weyl coordinates. | Finite |

- **Result:** `number[]`: 3 numbers with no unit: the real part of G1, the imaginary part of G1 and G2.
- **Errors:**
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
  - `UnitaryError`, code 100 (`bad_call`), reason `expected v3`. Cause: The argument is not a list of 3 numbers. The error comes before the module runs. Correct it: Pass 3 numbers.
- **Single precision:** `m.f32.makhlinFromWeyl` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const f = (x) => x.toFixed(6);
console.log(m.f64.makhlinFromWeyl([0.3, 0.2, 0.1]).map(f).join(' '));
```

Printed result:

```text
0.553163 0.065092 1.980125
```

- **Method:** It puts the coordinates in the closed formulas for G1 and G2.

### `kakDecompose`

- **In plain words:** Splits any two-qubit gate into four one-qubit gates, one core part and a global phase. You need it to build a two-qubit gate from the simple parts that a machine can do.

- **Call:** `m.f64.kakDecompose(u)`. The same call exists as `m.f32.kakDecompose(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `Matrix` (4 x 4) | none | The gate. | Finite; unitary within 2^-10 |

- **Result:** A `KakDecomposition` object: `phase` (`number`, radians, from -pi not included to pi), four 2 x 2 matrices `a0`, `a1`, `b0`, `b1`, and `c` (the 3 coordinates of the core part).
- **Errors:**
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
  - `UnitaryError`, kind `invalid_input`, field `u` (code 257 for the first argument), reason `must be unitary`. Cause: The matrix is not unitary within 2^-10 (about 0.001). Correct it: Pass a valid gate.
  - `UnitaryError`, code 100 (`bad_call`), reason `expected m4`. Cause: The argument is not a 4 x 4 array of `{ re, im }` objects. The error comes before the module runs. Correct it: Pass 4 rows with 4 `{ re, im }` objects each.
  - `UnitaryError` (read `kindName`). Cause: A step of the method does not converge. Correct it: Check that the input is a valid gate.
- **Single precision:** `m.f32.kakDecompose` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const f = (x) => x.toFixed(6);
const gate = m.f64.canonicalGate(0.1, 0.2, 0.3);
const k = m.f64.kakDecompose(gate);
console.log(k.c.map(f).join(' '), f(k.phase));
```

Printed result:

```text
0.300000 0.200000 0.100000 -0.000000
```

- **Method:** It removes the global phase, finds the Weyl coordinates and then solves for the one-qubit gates on each side.

### `kronFactor`

- **In plain words:** Splits a two-qubit gate that does not entangle into its two one-qubit gates. You need it to find what each qubit does alone.

- **Call:** `m.f64.kronFactor(u)`. The same call exists as `m.f32.kronFactor(...)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `Matrix` (4 x 4) | none | The gate. It must be a product of two one-qubit gates. | Finite; unitary within 2^-10 |

- **Result:** A `LocalFactors` object: `phase` (`number`, radians) and two 2 x 2 matrices, `a` for the first qubit and `b` for the second. The pair (-a, -b) is also correct.
- **Errors:**
  - `UnitaryError`, kind `invalid_input` (code 257 when the bad value is the first argument). Cause: A value is NaN or infinite. Correct it: Pass finite numbers.
  - `UnitaryError`, kind `invalid_input`, field `u` (code 257 for the first argument), reason `must be unitary`. Cause: The matrix is not unitary within 2^-10 (about 0.001). Correct it: Pass a valid gate.
  - `UnitaryError`, code 100 (`bad_call`), reason `expected m4`. Cause: The argument is not a 4 x 4 array of `{ re, im }` objects. The error comes before the module runs. Correct it: Pass 4 rows with 4 `{ re, im }` objects each.
  - `UnitaryError`, kind `no_value` (code 2), reason `not a product of one-qubit operators`. Cause: The gate is not a product of two one-qubit gates (for example the CNOT gate). Correct it: Pass a gate that does not entangle.
- **Single precision:** `m.f32.kronFactor` takes the same inputs and gives the same kind of result. It computes in 32-bit arithmetic and widens the result to a JavaScript number. Its error is larger (see [Accuracy](#accuracy)).
- **Example:**

```js
import { load } from '@ricemath/unitary';

const m = await load();
const f = (x) => x.toFixed(6);
const r = m.f64.kronFactor(m.f64.kron(m.f64.rx(0.5), m.f64.rz(0.3)));
console.log(f(r.phase), r.a.length, r.b.length);
```

Printed result:

```text
0.000000 2 2
```

- **Method:** It picks the largest block of the matrix, reads one factor from it and then finds the other factor.

#### Other functions of this package

These functions are in `f64` and `f32` too. The 26 functions of the library above have a full section. The functions below are extra helpers of this package. They have a short line each.

| Call | Result | What it does |
|---|---|---|
| `rxx(theta)`, `ryy(theta)`, `rzz(theta)` | `Matrix` (4 x 4) | Two-qubit turn gates. `theta` is in radians. |
| `cphase(phi)` | `Matrix` (4 x 4) | Controlled-phase gate. `phi` is in radians. |
| `fsim(theta, phi)` | `Matrix` (4 x 4) | The fSim gate. Both angles are in radians. |
| `controlled(u)` | `Matrix` (4 x 4) | Adds a control qubit to the one-qubit gate `u`. |
| `yzyAngles(u)`, `xyxAngles(u)`, `xzxAngles(u)` | `EulerAngles` | Euler angles of a one-qubit gate, for other turn orders. |
| `zsxAngles(u)`, `psxAngles(u)` | `number[]` | Angles for the ZSX and PSX gate sets. |
| `cnotCount(u, tol)`, `cnotCountFromWeyl(c, tol)` | `number` | How many CNOT gates a two-qubit gate needs. |
| `threeCnotAngles(c)` | `number[]` | Angles of a circuit with three CNOT gates. |
| `threeCnotCircuit(angles)` | `Matrix` (4 x 4) | The gate of that circuit. |
| `synthesize(u)` | `Matrix` (4 x 4) | Builds a two-qubit gate again from its parts. |
| `mirrorWeylCoordinates(u)`, `mirrorFromWeyl(c)` | `number[]` | Weyl coordinates of the mirror gate. |
| `isPerfectEntangler(c)` | `boolean` | Tells if a gate can make a fully entangled state. |
| `locallyEquivalent(u, v, tol)` | `boolean` | Tells if two gates differ only by one-qubit gates. |
| `entanglingPower(u)`, `entanglingPowerFromWeyl(c)` | `number` | Entangling power of a gate. |
| `operatorEntanglement(u)`, `operatorEntanglementFromWeyl(c)` | `number` | Operator entanglement of a gate. |
| `operatorSchmidtFromWeyl(c)` | `number[]` | Operator Schmidt numbers from the Weyl coordinates. |
| `canonicalOverlap(c, e)` | `Complex` | Overlap of two canonical gates. |
| `canonicalProcessFidelity(c, e)`, `canonicalAverageGateInfidelity(c, e)` | `number` | Scores for canonical gates. |
| `diamondDistanceFromPhases(phases)`, `diamondDistanceOneQubit(u, v)` | `number` | Diamond distance. |
| `call(name, args)` | `Float64Array` | Calls a function by name with a list of numbers. |

## Errors

A bad input throws `UnitaryError`. `UnitaryError` is a subclass of `Error`.
It has the fields `code`, `kind`, `kindName`, `position`, `field` and `reason`.

- `code` is a number. The `kind` is `code & 255`.
- `position` is the zero-based argument position, or -1 when none is known.
- `field` is the name of the bad argument. `reason` says what is wrong.
- `KIND` holds the kinds: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5 and `BAD_CALL` 100.
- An unknown function name or a wrong matrix shape throws code 100 (`BAD_CALL`) before the module runs.
- `INVALID_INPUT` means that a value is not finite, a matrix is not unitary, or a size is out of range.
- `NO_VALUE` means that the input is valid but the function has no answer for it. An example is `kronFactor` on a gate that entangles.

The quick start above shows the error for `unitarityDefect(17, [])`.
Each function section lists the errors of that function.

## Number types

- A number is a JavaScript number.
- A complex number is `{ re, im }`. Both fields are numbers. TypeScript name: `Complex`.
- A matrix is an array of rows of `{ re, im }` objects. TypeScript name: `Matrix`. A 2 x 2 matrix has one qubit. A 4 x 4 matrix has two qubits.
- The functions that take a dimension `d` take a flat list of d times d complex numbers (`Complex[]`), row by row. `matrix.flat()` makes this list.
- Angles are in radians.
- `m.f64` uses 64-bit floating-point arithmetic in the module. `m.f32` uses 32-bit arithmetic. Both give JavaScript numbers.
- Result types are in `unitary.d.ts`: `EulerAngles`, `SymmetricEigen`, `ChamberReduction`, `KakDecomposition` and `LocalFactors`.

## Accuracy

The tests compare every result of the module with the native Rust library, bit for bit.
They also compare it with values from mpmath (a Python library for high-precision numbers) at 60 digits.
The largest tested error bound of each function is 32 `eps * scale`. Here `eps` is the rounding step of the number type, and `scale` is the size of the result.
The exceptions are `specialUnitary` in `f64` (64) and `averageGateInfidelity` (512 in `f32`, 268435456 in `f64`).

## Release notes

Newest first. The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-unitary/blob/main/CHANGELOG.md).

- **0.1.1 (2026-12-12):** first release of `@ricemath/unitary` on npm. It runs the WebAssembly build and gives the same results as the Rust crate. It has the 26 functions of the library, in `f64` and in `f32`, and more gate functions.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-unitary/issues).

## Technical notes

- The module is built from the Rust crates of this repository. The JavaScript file `unitary.js` only moves numbers into the module and out of it.
- The full documentation of the binding is [docs/wasm.md](https://github.com/ricemath/ricemath-unitary/blob/main/docs/wasm.md).
- `wasm/tests/readme.mjs` runs each example of this page on the built module and compares its output with the block that follows it. It also checks the section order and the links.


Not in this language: batch_kernel, force_scalar_kernel, frobenius_distance_batch, kron_batch, trace_overlap_batch.
The batch functions are in the Rust library only.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-unitary/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
