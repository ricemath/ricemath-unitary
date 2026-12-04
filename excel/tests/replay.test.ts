import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/unitary.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, extendedResults, table, values } from "./lib/fixtures.ts";

const path = process.env.RICEMATH_UNITARY_RESULTS;
assert.ok(path, "RICEMATH_UNITARY_RESULTS must name the native results file");
const wasm = process.env.RICEMATH_UNITARY_WASM;
assert.ok(wasm, "RICEMATH_UNITARY_WASM must name the wasm module");
const module = await load(readFileSync(wasm));
setEngine(module);
const results = readFileSync(path, "utf8") + extendedResults();
const bound = new Map<string, (...args: never[]) => unknown>(Object.entries(functions));
function coverage(functions: ReadonlyMap<string, unknown>): void {
  const source = readFileSync(new URL("../src/functions.ts", import.meta.url), "utf8");
  for (const member of Object.keys(module.f64).filter((n): boolean => n !== "call")) {
    const name = member.replace(/[A-Z]/g, (c): string => `_${c.toLowerCase()}`);
    assert.ok(functions.has(name), `missing custom function ${member}`);
    assert.equal(source.split(`@customfunction ${name.toUpperCase()}\n`).length - 1, 1, member);
  }
}
await test("Given a wrapper member without a custom function, coverage fails and names it", (): void => {
  const missing = new Map(bound);
  missing.delete("trace_overlap");
  assert.throws((): void => {
    coverage(missing);
  }, /missing custom function traceOverlap/);
});
function argumentsFor(name: string, a: number[]): (number | number[][])[] {
  const range = (start: number, d: number): number[][] =>
    Array.from({ length: d }, (_, i): number[] =>
      a.slice(start + i * 2 * d, start + (i + 1) * 2 * d),
    );
  if (
    [
      "unitarity_defect",
      "trace_overlap",
      "frobenius_distance",
      "phase_invariant_distance",
      "process_fidelity",
      "average_gate_fidelity",
      "average_gate_infidelity",
    ].includes(name)
  ) {
    const end = 2 + 2 * (a[1] ?? 0);
    const args: (number | number[][])[] = [a[0] ?? NaN, [a.slice(2, end)]];
    if (name !== "unitarity_defect") args.push([a.slice(end)]);
    return args;
  }
  if (
    [
      "canonical_overlap",
      "canonical_process_fidelity",
      "canonical_average_gate_infidelity",
    ].includes(name)
  )
    return [[a.slice(0, 3)], [a.slice(3)]];
  if (
    [
      "diamond_distance_from_phases",
      "three_cnot_angles",
      "three_cnot_circuit",
      "is_perfect_entangler",
    ].includes(name)
  )
    return [[a]];
  if (name === "diamond_distance_one_qubit") return [range(0, 2), range(8, 2)];
  if (name === "cnot_count_from_weyl") return [[a.slice(0, 3)], a[3] ?? NaN];
  if (name === "cnot_count") return [range(0, 4), a[32] ?? NaN];
  if (
    [
      "special_unitary",
      "magic_basis",
      "from_magic_basis",
      "symmetric_unitary_eigen",
      "kak_decompose",
      "synthesize",
      "weyl_coordinates",
      "mirror_weyl_coordinates",
    ].includes(name)
  )
    return [range(0, 4)];
  if (name === "kron") return [range(0, 2), range(8, 2)];
  if (name === "locally_equivalent") return [range(0, 4), range(32, 4), a[64] ?? NaN];
  if (name.endsWith("angles") || name === "controlled") return [range(0, 2)];
  if (
    [
      "makhlin_from_weyl",
      "mirror_from_weyl",
      "entangling_power_from_weyl",
      "operator_schmidt_from_weyl",
      "operator_entanglement_from_weyl",
      "weyl_chamber",
    ].includes(name)
  )
    return [[a]];
  if (
    ["kron_factor", "makhlin_invariants", "entangling_power", "operator_entanglement"].includes(
      name,
    )
  )
    return [range(0, 4)];
  return a;
}

await test("Given native results, bound Excel functions preserve bits and mapped errors", (): void => {
  coverage(bound);
  let replayed = 0;
  for (const line of results.trimEnd().split("\n")) {
    if (!line.startsWith("R\tf64\t")) continue;
    const [, , name = "", row = "", input = "-", code, expected = "-", field] = line.split("\t");
    const fn = bound.get(name);
    assert.ok(fn, `missing custom function ${name}`);
    const invoke = (): unknown => Reflect.apply(fn, undefined, argumentsFor(name, values(input)));
    if (Number(code) === 0) {
      const result = invoke();
      const flat =
        typeof result === "boolean"
          ? [Number(result)]
          : typeof result === "number"
            ? [result]
            : (result as number[][]).flat();
      // Chamber output omits unused move slots, as documented by the wrapper.
      const want = values(expected);
      if (name === "weyl_chamber")
        want.splice(10 + 3 * (want.at(-1) ?? 0), 30 - 3 * (want.at(-1) ?? 0));
      assert.equal(bits(flat), bits(want), `${name} ${row}`);
    } else {
      assert.throws(
        invoke,
        (error: unknown): boolean =>
          error instanceof Error &&
          error.message.startsWith((Number(code) & 255) <= 2 ? "#NUM!" : "#VALUE!") &&
          (field === "-" || error.message.includes(field ?? "")),
        `${name} ${row}`,
      );
    }
    replayed++;
  }
  assert.equal(replayed, 1062);
  console.log(
    `Excel replay: ${String(replayed)} f64 rows with equal bits or mapped errors; all wrapper members bound`,
  );
});

await test("Given all fixture tables, every bound row has a native result", (): void => {
  let unbound = 0;
  for (const folder of ["fixtures", "data"]) {
    const dir = new URL(`../../tests/${folder}/`, import.meta.url);
    for (const file of readdirSync(dir).filter(
      (f): boolean => f.endsWith(".tsv") && (folder === "data" || f.startsWith("values")),
    )) {
      for (const row of table(new URL(file, dir))) {
        if (!bound.has(row.function ?? "")) {
          unbound++;
          continue;
        }
        if (!file.includes("f32"))
          assert.ok(
            results.includes(`\t${row.function ?? ""}\t${file}:${row.line ?? ""}\t`),
            `${file}: ${row.function ?? ""}`,
          );
      }
    }
  }
  console.log(`Excel fixtures: ${String(unbound)} rows await later bindings`);
});
