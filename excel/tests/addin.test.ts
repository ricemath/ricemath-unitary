import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
import { engine, setErrorFactory } from "../src/engine.ts";

const root = new URL("../../", import.meta.url);
function sandbox(): string {
  const dir = mkdtempSync(join(tmpdir(), "unitary-addin-"));
  cpSync(new URL("excel", root), join(dir, "excel"), { recursive: true });
  return dir;
}
function run(dir: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [join(dir, "excel/tools/addin.mjs"), ...args], {
    cwd: dir,
    encoding: "utf8",
    timeout: 10000,
  });
}
await test("Given generated metadata, when checked, then all 56 functions match", (): void => {
  const dir = sandbox();
  assert.equal(run(dir, "functions-json", "--check").status, 0);
});
await test("Given changed parameter text, when checked, then the first drift names its function", (): void => {
  const dir = sandbox(),
    file = join(dir, "excel/src/functions.ts");
  writeFileSync(
    file,
    readFileSync(file, "utf8").replace("Four finite radians", "Four changed radians"),
  );
  const generated = readFileSync(join(dir, "excel/generated/functions.json"), "utf8");
  const result = run(dir, "functions-json", "--check");
  assert.equal(readFileSync(join(dir, "excel/generated/functions.json"), "utf8"), generated);
  assert.equal(result.status, 1);
  assert.match(String(result.stderr), /WEYL_CHAMBER.*line/);
});
await test("Given missing documentation, when generated, then its function is reported", (): void => {
  for (const text of [
    "Reduces four eigenvalue phases to the Weyl chamber.",
    "Four finite radians, row by row; half sum within 2^-10 of a multiple of pi.",
  ]) {
    const dir = sandbox(),
      file = join(dir, "excel/src/functions.ts");
    writeFileSync(file, readFileSync(file, "utf8").replace(text, ""));
    const result = run(dir, "functions-json");
    assert.equal(result.status, 1);
    assert.match(String(result.stderr), /weyl_chamber/i);
  }
});
await test("Given a manifest, when checked, then bad XML, namespace, version and resources fail", (): void => {
  const dir = sandbox(),
    file = join(dir, "excel/manifest.xml");
  const original = readFileSync(file, "utf8");
  assert.equal(run(dir, "check-manifest").status, 0);
  for (const [before, after] of [
    ["UNITARY", "WRONG"],
    ["functions.json", "missing.json"],
    ["0.1.0.0", "0.2.0.0"],
    ["</OfficeApp>", "</Wrong>"],
    ["https://localhost", "http://localhost"],
    ["e8b43a96", "invalid!"],
  ]) {
    assert.ok(before && after);
    writeFileSync(file, original.replace(before, after));
    assert.equal(run(dir, "check-manifest").status, 1, after);
    assert.equal(run(dir, "build", join(dir, "dist")).status, 1, after);
  }
});
await test("Given registration, when Office becomes ready, then exactly the metadata IDs associate", async (): Promise<void> => {
  const calls: string[] = [];
  const ready: (() => Promise<void>)[] = [];
  Object.assign(globalThis, {
    Office: {
      onReady: (fn: () => Promise<void>): void => {
        ready.push(fn);
      },
    },
    CustomFunctions: {
      associate: (id: string): void => {
        calls.push(id);
      },
    },
  });
  const { registrations } = await import("../src/register.ts");
  const metadata = JSON.parse(
    readFileSync(new URL("excel/generated/functions.json", root), "utf8"),
  ) as { functions: { id: string }[] };
  assert.equal(metadata.functions.length, 56);
  assert.deepEqual(
    Object.keys(registrations).sort(),
    metadata.functions.map((f): string => f.id).sort(),
  );
  assert.equal(ready.length, 1);
  const wasm = process.env.RICEMATH_UNITARY_WASM;
  if (!wasm) return;
  const originalFetch = globalThis.fetch;
  let requested = "";
  Object.assign(globalThis, {
    fetch: (url: URL): Promise<Response> => {
      requested = url.pathname;
      return Promise.resolve(new Response(new Uint8Array(readFileSync(wasm))));
    },
  });
  Object.assign(globalThis, {
    CustomFunctions: {
      associate: (id: string): void => {
        calls.push(id);
      },
      Error,
      ErrorCode: { invalidNumber: "#NUM!", notAvailable: "#N/A", invalidValue: "#VALUE!" },
    },
  });
  try {
    await ready[0]?.();
    assert.match(requested, /ricemath_unitary_wasm\.wasm$/);
    assert.deepEqual(calls.sort(), Object.keys(registrations).sort());
    assert.ok(engine().f64.rx(0).length);
    assert.throws((): unknown => registrations["rx".toUpperCase()]?.(NaN as never), /#NUM!/);
  } finally {
    globalThis.fetch = originalFetch;
    setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
  }
});
