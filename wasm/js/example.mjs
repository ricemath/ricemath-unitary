import { readFileSync } from 'node:fs';
import { load, UnitaryError } from './unitary.js';

const m = await load(readFileSync(process.argv[2]));
const f64 = values => values.map(x => x.toPrecision(17)).join(' ');
const f32 = values => values.map(x => x.toPrecision(9)).join(' ');
const rx = m.f64.rx(0.5);
console.log(`rx: ${f64([rx[0][0].re, rx[0][0].im, rx[0][1].re, rx[0][1].im])}`);
const gate = m.f64.canonicalGate(0.1, 0.2, 0.3);
console.log(`weyl: ${f64(m.f64.weylCoordinates(gate))}`);
const kak = m.f64.kakDecompose(gate);
console.log(`kak: ${f64([kak.phase, ...kak.c])}`);
const u = rx.flat(), v = m.f64.ry(0.5).flat();
console.log(`process fidelity: ${f64([m.f64.processFidelity(2, u, v)])}`);
console.log(`weyl f32: ${f32(m.f32.weylCoordinates(m.f32.canonicalGate(0.1, 0.2, 0.3)))}`);
const e = m.f64.zyzAngles(m.f64.ry(0.3));
console.log(`zyz: ${f64([e.theta, e.phi, e.lambda, e.phase])}`);
try {
  m.f64.processFidelity(17, u, v);
} catch (error) {
  if (!(error instanceof UnitaryError)) throw error;
  console.log(`error: ${error.code} ${error.kind} ${error.kindName} ${error.field} ${error.reason}`);
}
