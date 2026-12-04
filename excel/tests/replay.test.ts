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
setEngine(await load(readFileSync(wasm)));
const results = readFileSync(path, "utf8") + extendedResults();
const bound = new Map<string, (...args: never[]) => unknown>(Object.entries(functions));
const requested =
  "yzy_angles zyz_angles u3_angles zsx_angles psx_angles rx ry rz u3 canonical_gate kron rxx ryy rzz cphase fsim controlled makhlin_invariants makhlin_from_weyl entangling_power_from_weyl entangling_power locally_equivalent kron_factor operator_schmidt_from_weyl operator_entanglement_from_weyl operator_entanglement".split(
    " ",
  );
function argumentsFor(name: string, a: number[]): (number | number[][])[] {
  const range = (start: number, d: number): number[][] =>
    Array.from({ length: d }, (_, i): number[] =>
      a.slice(start + i * 2 * d, start + (i + 1) * 2 * d),
    );
  if (name === "kron") return [range(0, 2), range(8, 2)];
  if (name === "locally_equivalent") return [range(0, 4), range(32, 4), a[64] ?? NaN];
  if (name.endsWith("angles") || name === "controlled") return [range(0, 2)];
  if (name.endsWith("from_weyl") || name === "weyl_chamber") return [[a]];
  if (
    ["kron_factor", "makhlin_invariants", "entangling_power", "operator_entanglement"].includes(
      name,
    )
  )
    return [range(0, 4)];
  return a;
}

await test("Given native results, bound Excel functions preserve bits and mapped errors", (): void => {
  for (const name of requested) assert.ok(bound.has(name), `missing custom function ${name}`);
  let replayed = 0,
    unbound = 0;
  for (const line of results.trimEnd().split("\n")) {
    if (!line.startsWith("R\tf64\t")) continue;
    const [, , name = "", row = "", input = "-", code, expected = "-", field] = line.split("\t");
    const fn = bound.get(name);
    if (!fn) {
      unbound++;
      continue;
    }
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
  assert.equal(replayed, 539);
  assert.equal(unbound, 193);
  console.log(
    `Excel replay: ${String(replayed)} f64 rows with equal bits or mapped errors; ${String(unbound)} unbound result rows`,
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
