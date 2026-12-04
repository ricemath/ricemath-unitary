import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/unitary.js";
import type { Complex, Matrix } from "../../wasm/js/unitary.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits } from "./lib/fixtures.ts";

const path = process.env.RICEMATH_UNITARY_WASM;
assert.ok(path);
const module = await load(readFileSync(path));
setEngine(module);
const bound = new Map<string, (...args: never[]) => unknown>(Object.entries(functions));
const members = new Map<string, unknown>(Object.entries(module.f64));
function flat(value: unknown): number[] {
  if (typeof value === "number") return [value];
  if (typeof value === "boolean") return [Number(value)];
  if (Array.isArray(value)) return value.flatMap(flat);
  assert.ok(value && typeof value === "object");
  return Object.values(value).flatMap(flat);
}
const range = (m: Matrix): number[][] => m.map((r): number[] => flat(r));
function check(name: string, args: unknown[], excel: unknown[]): void {
  const member = name.replace(/_([a-z])/g, (_, c: string): string => c.toUpperCase());
  const fn = bound.get(name),
    w = members.get(member);
  assert.equal(typeof w, "function", `missing wrapper ${member}`);
  assert.ok(fn, `missing custom function ${member}`);
  const actual = bits(flat(Reflect.apply(fn, undefined, excel)));
  const expected = bits(flat(Reflect.apply(w as (...a: never[]) => unknown, undefined, args)));
  assert.equal(actual, expected, name);
}
await test("Given two valid inputs per part 3 function, Excel preserves wrapper bits and field order", (): void => {
  for (const x of [0, 0.2]) {
    const f = module.f64,
      c = [x, x / 2, -x / 4],
      e = [0.3, 0.1, 0.05];
    const u = f.canonicalGate(...(c as [number, number, number])),
      v = f.rx(x);
    for (const name of "special_unitary magic_basis from_magic_basis symmetric_unitary_eigen kak_decompose synthesize weyl_coordinates mirror_weyl_coordinates".split(
      " ",
    ))
      check(name, [u], [range(u)]);
    for (const name of "canonical_overlap canonical_process_fidelity canonical_average_gate_infidelity".split(
      " ",
    ))
      check(name, [c, e], [[c], [e]]);
    for (const name of "three_cnot_angles three_cnot_circuit mirror_from_weyl is_perfect_entangler".split(
      " ",
    ))
      check(name, [c], [[c]]);
    check("cnot_count_from_weyl", [c, 1e-9], [[c], 1e-9]);
    check("cnot_count", [u, 1e-9], [range(u), 1e-9]);
    check("diamond_distance_from_phases", [[x, -x]], [[[x, -x]]]);
    check("diamond_distance_one_qubit", [v, f.ry(0.3)], [range(v), range(f.ry(0.3))]);
    const d = x === 0 ? 1 : 3;
    const a = Array.from({ length: d * d }, (_, i): Complex => ({
      re: Number(i % (d + 1) === 0),
      im: 0,
    }));
    check("unitarity_defect", [d, a], [d, [flat(a)]]);
    for (const name of "trace_overlap frobenius_distance phase_invariant_distance process_fidelity average_gate_fidelity average_gate_infidelity".split(
      " ",
    ))
      check(name, [d, a, a], [d, [flat(a)], [flat(a)]]);
  }
});
await test("Given invalid input per module, Excel reports the mapped error", (): void => {
  for (const d of [-1, 1.5, 17, NaN, Infinity])
    assert.throws((): unknown => functions.unitarity_defect(d, [[1, 0]]), /#NUM!.*d/);
  assert.throws((): unknown => functions.unitarity_defect(1, [[1]]), /#VALUE!/);
  const zero = range(module.f64.canonicalGate(0, 0, 0)).map((r): number[] =>
    r.map((): number => 0),
  );
  for (const [name, args, field] of [
    ["unitarity_defect", [0, [[1, 0]]], "d"],
    ["diamond_distance_from_phases", [[[NaN]]], "phases"],
    ["canonical_overlap", [[[NaN, 0, 0]], [[0, 0, 0]]], "c"],
    ["special_unitary", [zero], "u"],
    ["symmetric_unitary_eigen", [zero], "m"],
    ["three_cnot_angles", [[[NaN, 0, 0]]], "c"],
    ["mirror_from_weyl", [[[2, 0, 0]]], "c"],
  ] as const) {
    const fn = bound.get(name);
    assert.ok(fn, name);
    assert.throws((): unknown => Reflect.apply(fn, undefined, args), new RegExp(`#NUM!.*${field}`));
  }
});
