# @ricemath/unitary

JavaScript wrapper of the ricemath-unitary WebAssembly module: one- and two-qubit gates, Euler angles,
Weyl coordinates, KAK decomposition and gate fidelities. The package ships the `.wasm` module; the
wrapper only moves numbers in and out of it and computes nothing itself.

## Install

```sh
npm install @ricemath/unitary
```

Node 22 or later. In a browser, `load()` fetches `ricemath_unitary_wasm.wasm` next to `unitary.js`.

## Example (Node)

```js
import { load } from '@ricemath/unitary';

const m = await load(); // no argument: loads the packaged .wasm file
const gate = m.f64.canonicalGate(0.1, 0.2, 0.3);
console.log(m.f64.weylCoordinates(gate));
const rx = m.f64.rx(0.5);
console.log(rx[0][0]); // { re, im }
// load(bytes) still accepts your own module bytes or a WebAssembly.Module.
```

The full API, the error codes and the f32 functions are in
[docs/wasm.md](https://github.com/ricemath/ricemath-unitary-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`).
