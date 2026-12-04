import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import type { SpawnSyncReturns } from "node:child_process";
import { test } from "node:test";
import { KIND, load, UnitaryError } from "../../wasm/js/unitary.js";
import type { Matrix, EulerAngles } from "../../wasm/js/unitary.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { weyl_chamber, zxz_angles, xyx_angles, xzx_angles } from "../src/functions.ts";

await test("engine requires initialization", (): void => {
  assert.throws((): unknown => engine(), /engine/i);
});
const path = process.env.RICEMATH_UNITARY_WASM;
assert.ok(path, "RICEMATH_UNITARY_WASM must name the wasm module");
const module = await load(readFileSync(path));
setEngine(module);

const gate = readFileSync(new URL("../../tools/gate.sh", import.meta.url), "utf8");
await test("gate rejects malformed lint exceptions with file and line", (): void => {
  const checker = /  awk '(\n    \/eslint[\s\S]*?)\n  ' "\$f"/.exec(gate)?.[1];
  assert.ok(checker);
  const directive = ["eslint", "disable"].join("-");
  for (const suffix of ["", "-next-line", "-next-line -- reason", "-next-line rule"]) {
    const result: SpawnSyncReturns<string> = spawnSync("awk", [checker], {
      input: `// ${directive}${suffix}\n`,
      encoding: "utf8",
    });
    assert.equal(result.status, 1);
    assert.match(result.stdout, /:1:.*named rules/);
  }
  const valid = spawnSync("awk", [checker], {
    input: `// ${directive}-next-line @typescript-eslint/no-unsafe-call -- external API\n`,
  });
  assert.equal(valid.status, 0);
});

await test("gate rejects absent tools and leaves Excel sources unchanged", (): void => {
  const start = gate.indexOf('JS_TOOLS="');
  assert.ok(start > 0);
  const files = [
    "package.json",
    "tsconfig.json",
    "eslint.config.mjs",
    "src/engine.ts",
    "src/functions.ts",
    "tests/dispatch.test.ts",
  ];
  const contents = (): Buffer[] =>
    files.map((file): Buffer => readFileSync(new URL(`../${file}`, import.meta.url)));
  const before = contents();
  const result = spawnSync(
    "bash",
    [
      "-c",
      `
    set -euo pipefail
    step() { :; }
    have() { echo "SKIPPED: $1 is not installed"; return 1; }
    command() { if [ "$*" = "-v node" ]; then return 1; else builtin command "$@"; fi; }
    ${gate.slice(start)}
  `,
    ],
    { encoding: "utf8", env: { ...process.env, RICEMATH_JS_TOOLS: "/nonexistent-js-tools" } },
  );
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /gate: ERROR: required tool node is not installed/);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED/);
  assert.doesNotMatch(result.stdout, /GATE GREEN/);
  assert.deepEqual(contents(), before);
});

await test("Excel functions preserve wrapper bits and field order", (): void => {
  const bits = (values: number[]): BigUint64Array =>
    new BigUint64Array(Float64Array.from(values).buffer);
  for (const theta of [0, 0.3, Math.PI, -0.7]) {
    const u = module.f64.rx(theta);
    const range = u.map((row): number[] => row.flatMap((z): number[] => [z.re, z.im]));
    for (const [excel, wrapper] of [
      [zxz_angles, (u: Matrix): EulerAngles => module.f64.zxzAngles(u)],
      [xyx_angles, (u: Matrix): EulerAngles => module.f64.xyxAngles(u)],
      [xzx_angles, (u: Matrix): EulerAngles => module.f64.xzxAngles(u)],
    ] as const) {
      const e = wrapper(u);
      assert.deepEqual(bits(excel(range).flat()), bits([e.theta, e.phi, e.lambda, e.phase]));
    }
  }
  const phases = [0.1, 0.2, -0.1, -0.2];
  const r = module.f64.weylChamber(phases);
  assert.deepEqual(
    bits(weyl_chamber([phases]).flat()),
    bits([
      ...r.theta,
      ...r.raw,
      ...r.c,
      ...r.moves.flatMap((m): number[] => [m.kind, m.a, m.b]),
      r.count,
    ]),
  );
});

await test("invalid inputs name the input and error mapping preserves other exceptions", (): void => {
  assert.throws((): unknown => weyl_chamber([[NaN, 0, 0, 0]]), /#NUM!.*phases/);
  assert.throws(
    (): unknown =>
      zxz_angles([
        [0, 0, 0, 0],
        [0, 0, 0, 0],
      ]),
    /#NUM!.*u/,
  );
  assert.throws((): unknown => xyx_angles([[1]]), /#VALUE!.*u/);
  assert.throws(
    (): unknown =>
      call((): never => {
        throw new UnitaryError(KIND.NO_VALUE, "no_value", "u");
      }),
    /#NUM!.*u/,
  );
  const original = new Error("original");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
  const mapped = new Error("factory");
  setErrorFactory((code, message): Error => {
    assert.equal(code, "#VALUE!");
    assert.match(message, /bad_call/);
    return mapped;
  });
  assert.throws(
    (): unknown =>
      call((): never => {
        throw new UnitaryError(KIND.BAD_CALL, "bad_call");
      }),
    (error: unknown): boolean => error === mapped,
  );
});
